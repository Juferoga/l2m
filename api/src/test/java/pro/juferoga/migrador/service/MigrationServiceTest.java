package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyInt;
import static org.mockito.ArgumentMatchers.anyList;
import static org.mockito.ArgumentMatchers.anyLong;
import static org.mockito.ArgumentMatchers.anyString;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.ArgumentMatchers.isNull;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.doThrow;
import static org.mockito.Mockito.lenient;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.verifyNoInteractions;
import static org.mockito.Mockito.verifyNoMoreInteractions;
import static org.mockito.Mockito.when;

import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.SerializationFeature;
import com.fasterxml.jackson.datatype.jsr310.JavaTimeModule;
import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.time.Clock;
import java.time.Instant;
import java.time.ZoneOffset;
import java.util.List;
import java.util.Optional;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.ArgumentCaptor;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.model.CachedBody;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.JobEvent;
import pro.juferoga.migrador.model.JobRequest;
import pro.juferoga.migrador.model.MigrationRequest;
import pro.juferoga.migrador.model.OutboxMessage;
import pro.juferoga.migrador.repository.IdempotencyRepository;
import pro.juferoga.migrador.repository.JobRepository;
import pro.juferoga.migrador.repository.ProjectRepository;

@ExtendWith(MockitoExtension.class)
class MigrationServiceTest {

    private static final String CODE = "IF A > 0\n   DISPLAY A.";
    private static final String ID_PATTERN = "^20261204-[0-9a-f]{16}$";
    private static final String OWNER = "ana.ficticia";

    @Mock
    JobRepository repository;
    @Mock
    ProjectRepository projectRepository;
    @Mock
    OutboxPublisher outbox;
    @Mock
    CacheService cache;
    @Mock
    MigradorConfig config;

    private final ObjectMapper mapper = new ObjectMapper().registerModule(new JavaTimeModule())
            .disable(SerializationFeature.WRITE_DATES_AS_TIMESTAMPS)
            .setSerializationInclusion(JsonInclude.Include.NON_NULL);
    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private MigrationService migrations;

    @BeforeEach
    void setUp() {
        Clock clock = Clock.fixed(Instant.parse("2026-12-04T15:00:00.123456Z"), ZoneOffset.UTC);
        migrations = new MigrationService(repository, outbox, cache, new MigrationRequestValidator(),
                new JobIdGenerator(), mapper, registry, config, clock,
                new IdempotencyService(mock(IdempotencyRepository.class)));
    }

    @Test
    void createPersistsQueuedJobEnqueuesAndCounts() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        Job job = migrations.create(new MigrationRequest("cobol", "java", CODE, "VALIDA.cbl"), OWNER);

        assertTrue(job.id().matches(ID_PATTERN), job.id());
        assertEquals("queued", job.status());
        assertEquals("2026-12-04T15:00:00.123Z", job.createdAt().toString());
        assertFalse(job.cacheHit());
        assertNull(job.sourceCode());
        assertNull(job.events());
        assertEquals(new JobRequest("cobol", "java", "VALIDA.cbl", Hashing.sha256Hex(CODE), 2), job.request());
        assertEquals(2, job.metrics().get("linesIn").asInt());
        assertEquals(0, job.metrics().at("/phasesMs/lex").asInt());

        ArgumentCaptor<Job> stored = ArgumentCaptor.forClass(Job.class);
        ArgumentCaptor<OutboxMessage> message = ArgumentCaptor.forClass(OutboxMessage.class);
        verify(repository).insert(stored.capture(), eq(OWNER), eq(true), anyList(), message.capture(), isNull());
        assertEquals(CODE, stored.getValue().sourceCode());
        assertEquals(OutboxMessage.file(job.id(), null), message.getValue());
        verify(outbox).wake();
        assertEquals(1.0, registry.counter(MigrationService.SUBMITTED_METRIC, "source", "cobol", "target", "java")
                .count());
    }

    @Test
    void cacheHitCreatesDoneJobWithoutEnqueueing() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.of("2.0.0\n"));
        String key = CacheKeys.result("2.0.0", "delphi", "node", CODE, "logger");
        when(cache.get("result", key)).thenReturn(Optional.of(
                "{\"result\":{\"engineVersion\":\"2.0.0\",\"code\":\"x\"},\"metrics\":{\"totalMs\":3,\"linesIn\":2}}"));

        Job job = migrations.create(new MigrationRequest("delphi", "node", CODE, null), OWNER);

        assertEquals("done", job.status());
        assertTrue(job.cacheHit());
        assertEquals("2.0.0", job.result().get("engineVersion").asText());
        assertEquals(3, job.metrics().get("totalMs").asInt());
        assertEquals(job.createdAt(), job.finishedAt());
        assertNull(job.sourceCode());
        verify(repository).insert(any(Job.class), eq(OWNER), eq(true), anyList(), isNull(), isNull());
        verify(cache).delete(CacheKeys.SUMMARY);
        verify(cache).delete(CacheKeys.summary(OWNER));
        verifyNoInteractions(outbox);
    }

    @Test
    void stdoutIsStoredAndLooksUpItsOwnCachedResult() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.of("2.0.0"));
        when(cache.get("result", CacheKeys.result("2.0.0", "cobol", "go", CODE, "stdout")))
                .thenReturn(Optional.empty());

        Job job = migrations.create(new MigrationRequest("cobol", "go", CODE, null, null, "stdout"), OWNER);

        assertEquals("stdout", job.request().display());
        verify(cache, never()).get("result", CacheKeys.result("2.0.0", "cobol", "go", CODE, "logger"));
        verify(repository).insert(any(Job.class), eq(OWNER), eq(true), anyList(),
                eq(OutboxMessage.file(job.id(), null)), isNull());
    }

    @Test
    void unknownDisplayIsRejectedWithItsOwnCode() {
        InvalidRequestException error = assertThrows(InvalidRequestException.class,
                () -> migrations.create(new MigrationRequest("cobol", "go", CODE, null, null, "printf"), OWNER));

        assertEquals("invalid_display", error.code());
        assertEquals(List.of("display: debe ser logger | stdout"), error.details());
        verifyNoInteractions(repository, outbox);
    }

    @Test
    void malformedCachedResultFallsBackToQueue() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.of("2.0.0"));
        when(cache.get(eq("result"), anyString())).thenReturn(Optional.of("{\"result\":"));
        Job job = migrations.create(new MigrationRequest("cobol", "python", CODE, null), OWNER);
        assertEquals("queued", job.status());
        verify(repository).insert(any(Job.class), eq(OWNER), eq(true), anyList(), eq(OutboxMessage.file(job.id(), null)), isNull());
        verify(outbox).wake();
    }

    @Test
    void invalidRequestTouchesNothing() {
        assertThrows(InvalidRequestException.class,
                () -> migrations.create(new MigrationRequest("cobol", "swift", CODE, null), OWNER));
        verifyNoInteractions(repository, outbox, cache);
        assertEquals(0, registry.find(MigrationService.SUBMITTED_METRIC).counters().size());
    }

    @Test
    void createNeverTalksToTheQueueSoAValkeyOutageCannotRejectIt() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        Job job = migrations.create(new MigrationRequest("cobol", "java", CODE, null), OWNER);
        assertEquals("queued", job.status());
        verify(repository).insert(any(Job.class), eq(OWNER), eq(true), anyList(), eq(OutboxMessage.file(job.id(), null)), isNull());
        verify(outbox).wake();
        verifyNoMoreInteractions(outbox);
    }

    @Test
    void retainFalseIsStoredWithTheJob() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        Job job = migrations.create(new MigrationRequest("cobol", "java", CODE, null, false), OWNER);
        verify(repository).insert(any(Job.class), eq(OWNER), eq(false), anyList(),
                eq(OutboxMessage.file(job.id(), null)), isNull());
    }

    @Test
    void failedInsertDoesNotWakeThePublisher() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        doThrow(new DataAccessException("x", new java.sql.SQLException("outbox"))).when(repository)
                .insert(any(Job.class), anyString(), eq(true), anyList(), any(OutboxMessage.class), isNull());
        assertThrows(DataAccessException.class,
                () -> migrations.create(new MigrationRequest("cobol", "java", CODE, null), OWNER));
        verifyNoInteractions(outbox);
        assertEquals(0, registry.find(MigrationService.SUBMITTED_METRIC).counters().size());
    }

    @Test
    void listParsesAndClampsLimitAndValidatesStatus() {
        migrations.list("9999", null, null, OWNER);
        verify(repository).list(200, 0, null, OWNER);
        migrations.list(null, "40", "done", OWNER);
        verify(repository).list(50, 40, "done", OWNER);
        verify(repository).count("done", OWNER);
        migrations.list("10", " ", "", OWNER);
        verify(repository).list(10, 0, null, OWNER);
        assertThrows(InvalidRequestException.class, () -> migrations.list("10", null, "deleted", OWNER));
        assertThrows(InvalidRequestException.class, () -> migrations.list("abc", null, null, OWNER));
        assertThrows(InvalidRequestException.class, () -> migrations.list("0", null, null, OWNER));
        verify(repository, never()).list(anyInt(), anyInt(), eq("deleted"), anyString());
    }

    @Test
    void offsetMustBeANonNegativeIntegerUnderTheCap() {
        assertThrows(InvalidRequestException.class, () -> migrations.list(null, "-1", null, OWNER));
        assertThrows(InvalidRequestException.class, () -> migrations.list(null, "dos", null, OWNER));
        assertThrows(InvalidRequestException.class, () -> migrations.list(null, "100001", null, OWNER));
        assertThrows(InvalidRequestException.class, () -> migrations.list(null, "99999999999", null, OWNER));
        migrations.list(null, "100000", null, OWNER);
        verify(repository).list(50, 100_000, null, OWNER);
        verify(repository, never()).list(anyInt(), eq(-1), any(), anyString());
    }

    @Test
    void listReturnsTheFilteredTotal() {
        when(repository.count("failed", OWNER)).thenReturn(7L);
        assertEquals(7L, migrations.list("5", "5", "failed", OWNER).total());
    }

    @Test
    void terminalJobIsCachedAndCarriesEtag() {
        String id = "20261204-1a2b3c4d";
        when(cache.get("job", CacheKeys.job(id, OWNER))).thenReturn(Optional.empty());
        when(repository.findById(id, OWNER)).thenReturn(Optional.of(job(id, "done")));
        when(repository.events(id)).thenReturn(List.of(new JobEvent(id, Instant.EPOCH, "parse", "info", "ok", 1)));
        when(config.immutableTtl()).thenReturn(86400L);
        CachedBody body = migrations.detail(id, OWNER);
        assertTrue(body.immutable());
        assertEquals(ETags.of(body.body()), body.etag());
        assertTrue(body.body().contains("\"sourceCode\""));
        assertTrue(body.body().contains("\"events\""));
        verify(cache).put(CacheKeys.job(id, OWNER), body.body(), 86400L);
    }

    @Test
    void cachedTerminalJobSkipsDatabase() {
        String id = "20261204-1a2b3c4d";
        when(cache.get("job", CacheKeys.job(id, OWNER))).thenReturn(Optional.of("{\"id\":\"x\"}"));
        CachedBody body = migrations.detail(id, OWNER);
        assertEquals(ETags.of("{\"id\":\"x\"}"), body.etag());
        verifyNoInteractions(repository);
    }

    @Test
    void runningJobIsNeverCached() {
        String id = "20261204-00000000";
        when(cache.get("job", CacheKeys.job(id, OWNER))).thenReturn(Optional.empty());
        when(repository.findById(id, OWNER)).thenReturn(Optional.of(job(id, "running")));
        when(repository.events(id)).thenReturn(List.of());
        CachedBody body = migrations.detail(id, OWNER);
        assertFalse(body.immutable());
        assertNull(body.etag());
        verify(cache, never()).put(anyString(), anyString(), any(Long.class));
    }

    @Test
    void malformedIdIsNotFoundWithoutLookups() {
        assertThrows(NotFoundException.class, () -> migrations.detail("../../etc", OWNER));
        assertThrows(NotFoundException.class, () -> migrations.detail("migrador:catalog", OWNER));
        verifyNoInteractions(repository, cache);
    }

    @Test
    void missingJobIsNotFound() {
        String id = "20261204-ffffffff";
        when(cache.get("job", CacheKeys.job(id, OWNER))).thenReturn(Optional.empty());
        when(repository.findById(id, OWNER)).thenReturn(Optional.empty());
        assertThrows(NotFoundException.class, () -> migrations.detail(id, OWNER));
    }

    @Test
    void anotherOwnersJobIsNotFoundAndNeverServedFromTheirCache() {
        String id = "20261204-1a2b3c4d5e6f7a8b";
        when(cache.get("job", CacheKeys.job(id, "luis"))).thenReturn(Optional.empty());
        when(repository.findById(id, "luis")).thenReturn(Optional.empty());
        assertThrows(NotFoundException.class, () -> migrations.detail(id, "luis"));
        verify(cache, never()).get("job", CacheKeys.job(id, OWNER));
        verify(repository, never()).findById(id, OWNER);
        verify(repository, never()).events(anyString());
    }

    @Test
    void listAndSummaryAreScopedToTheOwner() {
        migrations.list(null, null, null, "luis");
        verify(repository).list(50, 0, null, "luis");
        when(cache.get("summary", CacheKeys.summary("luis"))).thenReturn(Optional.empty());
        when(config.summaryWindow()).thenReturn(10);
        when(config.summaryTtl()).thenReturn(15L);
        when(repository.recentForSummary(10, "luis")).thenReturn(List.of());
        new SummaryService(repository, projectRepository, cache, mapper, config).summary("luis");
        verify(repository, never()).recentForSummary(anyInt(), eq(OWNER));
        verify(cache).put(eq(CacheKeys.summary("luis")), anyString(), eq(15L));
    }

    @Test
    void summaryIsServedFromCacheWithoutTouchingDatabase() {
        when(cache.get("summary", CacheKeys.summary(OWNER))).thenReturn(Optional.of("{\"cached\":true}"));
        SummaryService summary = new SummaryService(repository, projectRepository, cache, mapper, config);
        assertEquals("{\"cached\":true}", summary.summary(OWNER));
        verifyNoInteractions(repository);
    }

    @Test
    void summaryMissComputesAndStoresWithShortTtl() {
        when(cache.get("summary", CacheKeys.summary(OWNER))).thenReturn(Optional.empty());
        when(config.summaryWindow()).thenReturn(1000);
        when(config.summaryTtl()).thenReturn(15L);
        when(repository.recentForSummary(1000, OWNER)).thenReturn(List.of());
        String body = new SummaryService(repository, projectRepository, cache, mapper, config).summary(OWNER);
        assertTrue(body.contains("\"jobs\":0"));
        verify(cache).put(CacheKeys.summary(OWNER), body, 15L);
    }

    @Test
    void catalogFallsBackToEmptyShapes() {
        when(cache.get("catalog", CacheKeys.CATALOG)).thenReturn(Optional.empty());
        when(cache.get("samples", CacheKeys.SAMPLES)).thenReturn(Optional.of("[{\"id\":\"s1\"}]"));
        CatalogService catalog = new CatalogService(cache);
        assertEquals(CatalogService.EMPTY_CATALOG, catalog.rules());
        assertEquals("[{\"id\":\"s1\"}]", catalog.samples());
    }

    @Test
    void etagMatchesStrongWeakAndWildcard() {
        String etag = ETags.of("body");
        assertTrue(ETags.matches(etag, etag));
        assertTrue(ETags.matches("W/" + etag, etag));
        assertTrue(ETags.matches("\"x\", " + etag, etag));
        assertTrue(ETags.matches("*", etag));
        assertFalse(ETags.matches("\"x\"", etag));
        assertFalse(ETags.matches(null, etag));
    }

    private Job job(String id, String status) {
        return new Job(id, Instant.EPOCH, Instant.EPOCH, null, null, status,
                new JobRequest("cobol", "java", null, Hashing.sha256Hex(CODE), 2), CODE, mapper.createObjectNode(),
                null, null, null, false, null);
    }

    @Test
    void readsAcrossOwnersShowTheOwnerMaskedAndAreNeverCachedPerViewer() {
        String id = "20261204-1a2b3c4d5e6f7a8b";
        Job job = new Job(id, Instant.EPOCH, Instant.EPOCH, null, Instant.EPOCH, "done", null, null, null, null, null,
                null, false, null, "luis@ejemplo.test").withOwnerName("Luis");
        when(repository.findByIdAnyOwner(id)).thenReturn(Optional.of(job));
        when(repository.events(id)).thenReturn(List.of());
        CachedBody body = migrations.detailAnyOwner(id, "luis@ejemplo.test");
        assertTrue(body.immutable());
        assertTrue(body.body().contains("\"owner\":\"lu•••@ej•••.test\",\"ownerName\":\"Luis\",\"ownerSelf\":true"),
                body.body());
        verify(cache, never()).put(anyString(), anyString(), anyLong());
        assertThrows(NotFoundException.class, () -> migrations.detailAnyOwner("x", "luis@ejemplo.test"));

        when(repository.listAllOwners(50, 0, null)).thenReturn(List.of(job));
        lenient().when(repository.countAllOwners(null)).thenReturn(1L);
        Job listed = migrations.listAllOwners(null, null, null, "ana@ejemplo.test").items().get(0);
        assertEquals("lu•••@ej•••.test", listed.owner());
        assertFalse(listed.ownerSelf());
    }
}
