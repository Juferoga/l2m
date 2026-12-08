package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.SerializationFeature;
import com.fasterxml.jackson.datatype.jsr310.JavaTimeModule;
import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.nio.charset.StandardCharsets;
import java.sql.SQLException;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.util.ArrayList;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.atomic.AtomicReference;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.exception.IdempotencyConflictException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.IdempotencyRecord;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.MigrationRequest;
import pro.juferoga.migrador.model.ProjectJob;
import pro.juferoga.migrador.model.ProjectUpload;
import pro.juferoga.migrador.model.Submission;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.IdempotencyRepository;
import pro.juferoga.migrador.repository.JobRepository;
import pro.juferoga.migrador.repository.ProjectRepository;

class IdempotencyTest {

    private static final String CODE = "IDENTIFICATION DIVISION.\nPROGRAM-ID. VALIDA.\n";
    private static final Instant START = Instant.parse("2026-12-05T10:00:00.000Z");

    private final AtomicReference<Instant> now = new AtomicReference<>(START);
    private H2Database database;
    private IdempotencyRepository keys;
    private MigrationService migrations;
    private ProjectService projects;

    @BeforeEach
    void setUp() {
        database = H2Database.create();
        ObjectMapper mapper = new ObjectMapper().registerModule(new JavaTimeModule())
                .disable(SerializationFeature.WRITE_DATES_AS_TIMESTAMPS);
        Clock clock = new Clock() {
            @Override
            public ZoneId getZone() {
                return ZoneOffset.UTC;
            }

            @Override
            public Clock withZone(ZoneId zone) {
                return this;
            }

            @Override
            public Instant instant() {
                return now.get();
            }
        };
        keys = new IdempotencyRepository(database.dataSource());
        IdempotencyService idempotency = new IdempotencyService(keys);
        CacheService cache = mock(CacheService.class);
        when(cache.peek(any())).thenReturn(Optional.empty());
        OutboxPublisher outbox = mock(OutboxPublisher.class);
        MigradorConfig config = mock(MigradorConfig.class);
        SimpleMeterRegistry registry = new SimpleMeterRegistry();
        JobRepository jobs = new JobRepository(database.dataSource(), mapper);
        migrations = new MigrationService(jobs, outbox, cache, new MigrationRequestValidator(), new JobIdGenerator(),
                mapper, registry, config, clock, idempotency);
        projects = new ProjectService(new ProjectRepository(database.dataSource(), mapper), mock(CatalogService.class),
                jobs, outbox, cache, new JobIdGenerator(), mapper, registry, config, clock, idempotency);
    }

    @Test
    void replayReturnsTheOriginalJobWithoutCreatingAnother() {
        Submission<Job> first = migrations.submit(request(CODE), "ana", "pedido-1");
        now.set(START.plusSeconds(30));
        Submission<Job> again = migrations.submit(request(CODE), "ana", "pedido-1");

        assertFalse(first.replayed());
        assertTrue(again.replayed());
        assertEquals(first.job().id(), again.job().id());
        assertEquals(first.job().createdAt(), again.job().createdAt());
        assertEquals(1, database.count("SELECT COUNT(*) FROM migration_job"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM job_outbox"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM idempotency_key WHERE job_id = '" + first.job().id()
                + "' AND kind = 'file'"));
    }

    @Test
    void sameKeyWithAnotherBodyIsRejected() {
        migrations.submit(request(CODE), "ana", "pedido-1");

        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> migrations.submit(request(CODE + "      DISPLAY 1.\n"), "ana", "pedido-1"));

        assertEquals(422, error.status());
        assertEquals("idempotency_key_reused", error.error());
        assertEquals(1, database.count("SELECT COUNT(*) FROM migration_job"));
    }

    @Test
    void sameKeyWithAnotherDisplayIsRejectedAndTheModeIsStored() {
        migrations.submit(request(CODE), "ana", "pedido-1");

        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> migrations.submit(new MigrationRequest("cobol", "java", CODE, "VALIDA.cbl", null, "stdout"),
                        "ana", "pedido-1"));
        Submission<Job> stdout = migrations.submit(
                new MigrationRequest("cobol", "java", CODE, "VALIDA.cbl", null, "stdout"), "ana", "pedido-2");

        assertEquals("idempotency_key_reused", error.error());
        assertEquals("stdout", stdout.job().request().display());
        assertEquals("stdout", database.text("SELECT display_mode FROM migration_job WHERE id = '"
                + stdout.job().id() + "'"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM migration_job WHERE display_mode = 'logger'"));
    }

    @Test
    void keysAreScopedPerOwner() {
        Submission<Job> ana = migrations.submit(request(CODE), "ana", "pedido-1");
        Submission<Job> luis = migrations.submit(request(CODE), "luis", "pedido-1");

        assertFalse(luis.replayed());
        assertNotEquals(ana.job().id(), luis.job().id());
        assertEquals(2, database.count("SELECT COUNT(*) FROM migration_job"));
        assertEquals(2, database.count("SELECT COUNT(*) FROM idempotency_key"));
    }

    @Test
    void expiredKeysCreateANewJobAndAreCleanedUp() throws SQLException {
        Submission<Job> first = migrations.submit(request(CODE), "ana", "pedido-1");
        migrations.submit(request(CODE), "ana", "pedido-2");
        now.set(START.plus(IdempotencyService.TTL).plusMillis(1));

        Submission<Job> later = migrations.submit(request(CODE + "      STOP RUN.\n"), "ana", "pedido-1");

        assertFalse(later.replayed());
        assertNotEquals(first.job().id(), later.job().id());
        assertEquals(3, database.count("SELECT COUNT(*) FROM migration_job"));
        assertEquals(1, keys.cleanup(now.get(), 100));
        assertEquals(later.job().id(), database.text("SELECT job_id FROM idempotency_key"));
    }

    @Test
    void concurrentRequestsWithTheSameKeyCreateOneJob() throws Exception {
        int callers = 8;
        ExecutorService pool = Executors.newFixedThreadPool(callers);
        CountDownLatch go = new CountDownLatch(1);
        List<Future<Submission<Job>>> results = new ArrayList<>();
        try {
            for (int i = 0; i < callers; i++) {
                results.add(pool.submit(() -> {
                    go.await();
                    return migrations.submit(request(CODE), "ana", "carrera");
                }));
            }
            go.countDown();
            String id = null;
            int created = 0;
            for (Future<Submission<Job>> result : results) {
                Submission<Job> submission = result.get();
                id = id == null ? submission.job().id() : id;
                assertEquals(id, submission.job().id());
                created += submission.replayed() ? 0 : 1;
            }
            assertEquals(1, created);
        } finally {
            pool.shutdownNow();
        }
        assertEquals(1, database.count("SELECT COUNT(*) FROM migration_job"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM job_outbox"));
    }

    @Test
    void losingTheRaceReplaysTheWinnerOrAnswersInProgress() {
        IdempotencyRepository repository = mock(IdempotencyRepository.class);
        IdempotencyService service = new IdempotencyService(repository);
        IdempotencyRecord winner = new IdempotencyRecord("ana", "k", "h", "J1", "file", START,
                START.plus(Duration.ofHours(24)));
        when(repository.find("ana", "k", START)).thenReturn(Optional.empty(), Optional.of(winner));

        Submission<String> replayed = service.create("ana", "k", "h", START, Optional::of, () -> {
            throw new IdempotencyConflictException(new SQLException("duplicado", "23000"));
        });
        assertTrue(replayed.replayed());
        assertEquals("J1", replayed.job());

        when(repository.find("ana", "k", START)).thenReturn(Optional.empty());
        UploadRejectedException busy = assertThrows(UploadRejectedException.class,
                () -> service.create("ana", "k", "h", START, Optional::of, () -> {
                    throw new IdempotencyConflictException(new SQLException("duplicado", "23000"));
                }));
        assertEquals(409, busy.status());
        assertEquals("idempotency_in_progress", busy.error());
    }

    @Test
    void projectsReplayByArchiveHashAndRejectAnotherArchive() {
        byte[] archive = archive("      DISPLAY 'A'.");
        Submission<ProjectJob> first = projects.submit(upload(archive), "ana", "zip-1");
        Submission<ProjectJob> again = projects.submit(upload(archive.clone()), "ana", "zip-1");

        assertTrue(again.replayed());
        assertEquals(first.job().id(), again.job().id());
        assertEquals(1, database.count("SELECT COUNT(*) FROM project_job"));
        assertEquals("project", database.text("SELECT kind FROM idempotency_key"));

        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> projects.submit(upload(archive("      DISPLAY 'B'.")), "ana", "zip-1"));
        assertEquals(422, error.status());
        UploadRejectedException renamed = assertThrows(UploadRejectedException.class,
                () -> projects.submit(new ProjectUpload("cobol", "java", "otro", "demo.zip", archive), "ana", "zip-1"));
        assertEquals(422, renamed.status());
    }

    @Test
    void projectsRejectTheSameKeyWithAnotherDisplay() {
        byte[] archive = archive("      DISPLAY 'A'.");
        projects.submit(upload(archive), "ana", "zip-1");

        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> projects.submit(new ProjectUpload("cobol", "java", null, "demo.zip", archive, null, null,
                        "stdout"), "ana", "zip-1"));
        Submission<ProjectJob> stdout = projects.submit(new ProjectUpload("cobol", "java", null, "demo.zip", archive,
                null, null, "stdout"), "ana", "zip-2");

        assertEquals(422, error.status());
        assertEquals("stdout", stdout.job().request().display());
        assertEquals("stdout", database.text("SELECT display_mode FROM project_job WHERE id = '"
                + stdout.job().id() + "'"));
    }

    @Test
    void invalidKeysAreRejectedBeforeAnyWork() {
        for (String key : List.of("", "con espacio", "a".repeat(129), "ñandu", "x/y")) {
            assertThrows(InvalidRequestException.class, () -> migrations.submit(request(CODE), "ana", key), key);
        }
        assertEquals("a:b.c_d-E9", IdempotencyService.validate("a:b.c_d-E9"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM migration_job"));
    }

    private static MigrationRequest request(String code) {
        return new MigrationRequest("cobol", "java", code, "VALIDA.cbl");
    }

    private static ProjectUpload upload(byte[] archive) {
        return new ProjectUpload("cobol", "java", null, "demo.zip", archive);
    }

    private static byte[] archive(String line) {
        Map<String, byte[]> items = new LinkedHashMap<>();
        items.put("demo/MAIN.cbl", ("       IDENTIFICATION DIVISION.\n       PROGRAM-ID. MAIN.\n" + line + "\n")
                .getBytes(StandardCharsets.UTF_8));
        return ZipFixtures.zip(items);
    }
}
