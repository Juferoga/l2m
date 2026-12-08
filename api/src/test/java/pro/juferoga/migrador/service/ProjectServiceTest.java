package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyBoolean;
import static org.mockito.ArgumentMatchers.anyList;
import static org.mockito.ArgumentMatchers.anyString;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.ArgumentMatchers.isNull;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.doThrow;
import static org.mockito.Mockito.lenient;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.verifyNoInteractions;
import static org.mockito.Mockito.when;
import static pro.juferoga.migrador.service.ZipFixtures.entries;
import static pro.juferoga.migrador.service.ZipFixtures.text;

import com.fasterxml.jackson.annotation.JsonInclude;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.SerializationFeature;
import com.fasterxml.jackson.databind.node.ObjectNode;
import com.fasterxml.jackson.datatype.jsr310.JavaTimeModule;
import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.io.ByteArrayInputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;
import java.time.Clock;
import java.time.Instant;
import java.time.ZoneOffset;
import java.util.LinkedHashMap;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.zip.ZipEntry;
import java.util.zip.ZipInputStream;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.extension.ExtendWith;
import org.mockito.ArgumentCaptor;
import org.mockito.Mock;
import org.mockito.junit.jupiter.MockitoExtension;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.CachedBody;
import pro.juferoga.migrador.model.JobEvent;
import pro.juferoga.migrador.model.OutboxMessage;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.ProjectDownload;
import pro.juferoga.migrador.model.ProjectJob;
import pro.juferoga.migrador.model.ProjectRequest;
import pro.juferoga.migrador.model.ProjectSource;
import pro.juferoga.migrador.model.ProjectUpload;
import pro.juferoga.migrador.model.Submission;
import pro.juferoga.migrador.repository.IdempotencyRepository;
import pro.juferoga.migrador.repository.JobRepository;
import pro.juferoga.migrador.repository.ProjectRepository;

@ExtendWith(MockitoExtension.class)
class ProjectServiceTest {

    private static final String ID_PATTERN = "^P20261205-[0-9a-f]{16}$";
    private static final String OWNER = "ana.ficticia";
    private static final String MAIN = "       PROGRAM-ID. COOPMAIN.\n           CALL 'CALCINT'.\n";
    private static final String CALC = "       PROGRAM-ID. CALCINT.\n";
    private static final String SAMPLES = "[{\"id\":\"facturacion-delphi\",\"sourceLanguage\":\"delphi\",\"title\":\"F\","
            + "\"files\":[{\"path\":\"facturacion.pas\",\"content\":\"program F; begin end.\"}]},"
            + "{\"id\":\"cooperativa-cobol\",\"sourceLanguage\":\"cobol\",\"title\":\"C\",\"files\":["
            + "{\"path\":\"COOPMAIN.cbl\",\"content\":\"       PROGRAM-ID. COOPMAIN.\\n\"},"
            + "{\"path\":\"copy/SOCIO.cpy\",\"content\":\"       01 SOCIO PIC X.\\n\"}]}]";

    @Mock
    ProjectRepository repository;
    @Mock
    JobRepository events;
    @Mock
    CatalogService catalog;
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
    private ProjectService projects;

    @BeforeEach
    void setUp() {
        Clock clock = Clock.fixed(Instant.parse("2026-12-05T10:00:00.987654Z"), ZoneOffset.UTC);
        projects = new ProjectService(repository, catalog, events, outbox, cache, new JobIdGenerator(), mapper, registry, config,
                clock, new IdempotencyService(mock(IdempotencyRepository.class)));
    }

    @Test
    void createPersistsQueuedProjectEnqueuesWithKindAndCounts() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        byte[] archive = archive();
        ProjectJob job = projects.create(new ProjectUpload("cobol", "java", null, "cooperativa-cobol.zip", archive), OWNER);

        assertTrue(job.id().matches(ID_PATTERN), job.id());
        assertEquals("queued", job.status());
        assertEquals("2026-12-05T10:00:00.987Z", job.createdAt().toString());
        assertEquals(new ProjectRequest("cobol", "java", "cooperativa-cobol", 2, 3), job.request());
        assertEquals(2, job.metrics().get("files").asInt());
        assertEquals(3, job.metrics().get("linesIn").asInt());
        assertEquals(0.0, job.metrics().get("coverage").asDouble());
        assertNull(job.result());
        assertNull(job.events());
        assertFalse(job.cacheHit());

        ArgumentCaptor<String> filesJson = ArgumentCaptor.forClass(String.class);
        ArgumentCaptor<String> sha = ArgumentCaptor.forClass(String.class);
        ArgumentCaptor<List<JobEvent>> initial = listCaptor();
        verify(repository).insert(any(ProjectJob.class), eq(OWNER), sha.capture(), filesJson.capture(), eq(true),
                initial.capture(),
                eq(OutboxMessage.project(job.id(), null)), isNull());
        assertEquals(Hashing.sha256Hex(archive), sha.getValue());
        assertEquals("[{\"path\":\"CALCINT.cbl\",\"content\":\"" + CALC.replace("\n", "\\n") + "\"},"
                + "{\"path\":\"COOPMAIN.cbl\",\"content\":\"" + MAIN.replace("\n", "\\n") + "\"},"
                + "{\"path\":\"README.txt\",\"ignored\":true,\"content\":\"Ejemplo ficticio\"}]", filesJson.getValue());
        assertEquals(job.id(), initial.getValue().get(0).jobId());
        verify(outbox).wake();
        assertEquals(1.0, registry.counter(ProjectService.SUBMITTED_METRIC, "source", "cobol", "target", "java")
                .count());
    }

    @Test
    void cacheHitCreatesDoneProjectWithoutEnqueueingAndHidesContents() throws IOException {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.of("3.0.0\n"));
        byte[] archive = archive();
        String filesJson = ProjectFilesJson.write(ProjectArchiveReader.read(archive, "cobol").files());
        String key = CacheKeys.projectResult("3.0.0", "cobol", "go", "demo", filesJson, "logger");
        when(cache.get("project_result", key)).thenReturn(Optional.of("{\"result\":{\"engineVersion\":\"3.0.0\","
                + "\"files\":[{\"path\":\"go.mod\",\"content\":\"module demo\"}],\"entrypoint\":\"main.go\","
                + "\"report\":{\"ignored\":[\"README.txt\"]}},\"metrics\":{\"totalMs\":40,\"files\":2,\"linesIn\":3}}"));

        ProjectJob job = projects.create(new ProjectUpload("cobol", "go", "demo", "otro.zip", archive), OWNER);

        assertEquals("done", job.status());
        assertTrue(job.cacheHit());
        assertEquals(job.createdAt(), job.finishedAt());
        assertEquals(40, job.metrics().get("totalMs").asInt());
        assertEquals("go.mod", job.result().at("/files/0/path").asText());
        assertTrue(job.result().at("/files/0/content").isMissingNode());
        assertEquals("README.txt", job.result().at("/report/ignored/0").asText());

        ArgumentCaptor<ProjectJob> stored = ArgumentCaptor.forClass(ProjectJob.class);
        verify(repository).insert(stored.capture(), eq(OWNER), anyString(), eq(filesJson), eq(true), anyList(), isNull(), isNull());
        assertEquals("module demo", stored.getValue().result().at("/files/0/content").asText());
        verifyNoInteractions(outbox);
    }

    @Test
    void invalidRequestTouchesNothing() {
        byte[] archive = archive();
        InvalidRequestException error = assertThrows(InvalidRequestException.class,
                () -> projects.create(new ProjectUpload("fortran", "cobol", "../x", "a.zip", archive), OWNER));
        assertEquals(3, error.details().size());
        assertThrows(InvalidRequestException.class,
                () -> projects.create(new ProjectUpload("cobol", "java", "x".repeat(61), "a.zip", archive), OWNER));
        assertThrows(InvalidRequestException.class,
                () -> projects.create(new ProjectUpload("cobol", "java", "con espacio", "a.zip", archive), OWNER));
        assertThrows(InvalidRequestException.class,
                () -> projects.create(new ProjectUpload("cobol", "java", null, null, null), OWNER));
        verifyNoInteractions(repository, outbox, cache);
        assertEquals(0, registry.find(ProjectService.SUBMITTED_METRIC).counters().size());
    }

    @Test
    void maliciousArchiveTouchesNothing() {
        assertThrows(UploadRejectedException.class, () -> projects.create(new ProjectUpload("cobol", "java", null, "x.zip", text("no es zip")), OWNER));
        verifyNoInteractions(repository, outbox, cache);
    }

    @Test
    void projectNameIsValidatedOrDerived() {
        assertEquals("demo_1.v2-x", ProjectService.validate(new ProjectUpload("cobol", "java", " demo_1.v2-x ", null,
                new byte[1])));
        assertNull(ProjectService.validate(new ProjectUpload("cobol", "java", "  ", null, new byte[1])));
        assertEquals("cooperativa-cobol", ProjectService.deriveName("cooperativa-cobol.zip"));
        assertEquals("mi-proyecto-final", ProjectService.deriveName("C:\\Users\\x\\mi proyecto (final).zip"));
        assertEquals("proyecto", ProjectService.deriveName(null));
        assertEquals("proyecto", ProjectService.deriveName("...zip"));
        assertEquals("proyecto", ProjectService.deriveName("ñññ.zip"));
        assertEquals(60, ProjectService.deriveName("a".repeat(80) + ".zip").length());
        assertTrue(ProjectService.deriveName("../../etc/passwd").matches("^[A-Za-z0-9._-]{1,60}$"));
    }

    @Test
    void projectIsAcceptedWithoutTouchingTheQueue() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        ProjectJob job = projects.create(new ProjectUpload("cobol", "java", null, "a.zip", archive()), OWNER);
        assertEquals("queued", job.status());
        verify(repository).insert(any(ProjectJob.class), eq(OWNER), anyString(), anyString(), eq(true), anyList(),
                eq(OutboxMessage.project(job.id(), null)), isNull());
        verify(outbox).wake();
    }

    @Test
    void retainFalseIsStoredAndOtherValuesAreRejected() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        ProjectJob job = projects.create(new ProjectUpload("cobol", "java", null, "a.zip", archive(), null, "false"),
                OWNER);
        verify(repository).insert(any(ProjectJob.class), eq(OWNER), anyString(), anyString(), eq(false), anyList(),
                eq(OutboxMessage.project(job.id(), null)), isNull());
        InvalidRequestException error = assertThrows(InvalidRequestException.class, () -> projects.create(
                new ProjectUpload("cobol", "java", null, "a.zip", archive(), null, "quizas"), OWNER));
        assertEquals(List.of("retain: debe ser true | false"), error.details());
    }

    @Test
    void displayDefaultsToLoggerAcceptsStdoutAndRejectsOtherValues() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.of("3.0.0"));
        byte[] archive = archive();
        String filesJson = ProjectFilesJson.write(ProjectArchiveReader.read(archive, "cobol").files());
        when(cache.get(eq("project_result"), anyString())).thenReturn(Optional.empty());

        ProjectJob logger = projects.create(new ProjectUpload("cobol", "go", "demo", "a.zip", archive), OWNER);
        ProjectJob stdout = projects.create(new ProjectUpload("cobol", "go", "demo", "a.zip", archive, null, null,
                " stdout "), OWNER);

        assertEquals("logger", logger.request().display());
        assertEquals("stdout", stdout.request().display());
        verify(cache).get("project_result", CacheKeys.projectResult("3.0.0", "cobol", "go", "demo", filesJson,
                "logger"));
        verify(cache).get("project_result", CacheKeys.projectResult("3.0.0", "cobol", "go", "demo", filesJson,
                "stdout"));
        InvalidRequestException error = assertThrows(InvalidRequestException.class, () -> projects.create(
                new ProjectUpload("cobol", "go", "demo", "a.zip", archive, null, null, "stderr"), OWNER));
        assertEquals("invalid_display", error.code());
        assertEquals(List.of("display: debe ser logger | stdout"), error.details());
    }

    @Test
    void remigrateKeepsTheOriginalDisplay() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        String original = "P20261205-1a2b3c4d5e6f7a8b";
        when(repository.findSource(original, OWNER)).thenReturn(Optional.of(
                new ProjectSource(original, "cobol", "java", "demo", "a".repeat(64), "[]", true, "stdout")));

        ProjectJob job = projects.remigrate(original, "python", OWNER, false, null).job();

        assertEquals("stdout", job.request().display());
    }

    @Test
    void listClampsLimitValidatesStatusAndDropsResult() {
        ProjectJob withResult = job("P20261205-1a2b3c4d", "done", resultWithFiles());
        when(repository.list(200, 20, "done", OWNER)).thenReturn(List.of(withResult));
        Page<ProjectJob> page = projects.list("9999", "20", "done", OWNER);
        assertNull(page.items().get(0).result());
        assertEquals(21L, page.total());
        verify(repository, never()).count("done", OWNER);
        assertThrows(InvalidRequestException.class, () -> projects.list("10", null, "deleted", OWNER));
        assertThrows(InvalidRequestException.class, () -> projects.list("0", null, null, OWNER));
        assertThrows(InvalidRequestException.class, () -> projects.list("10", "-3", null, OWNER));
    }

    @Test
    void terminalProjectIsCachedWithEtagAndEvents() {
        String id = "P20261205-1a2b3c4d";
        when(cache.get("project", CacheKeys.project(id, OWNER))).thenReturn(Optional.empty());
        when(repository.findById(id, OWNER)).thenReturn(Optional.of(job(id, "done", resultWithFiles())));
        when(events.events(id)).thenReturn(List.of(new JobEvent(id, Instant.EPOCH, "parse", "info", "ok", 1)));
        when(config.immutableTtl()).thenReturn(86400L);
        CachedBody body = projects.detail(id, OWNER);
        assertTrue(body.immutable());
        assertEquals(ETags.of(body.body()), body.etag());
        assertTrue(body.body().contains("\"events\""));
        assertTrue(body.body().contains("\"content\":\"public class Coopmain {}\""));
        verify(cache).put(CacheKeys.project(id, OWNER), body.body(), 86400L);
    }

    @Test
    void runningProjectIsNotCached() {
        String id = "P20261205-00000000";
        when(cache.get("project", CacheKeys.project(id, OWNER))).thenReturn(Optional.empty());
        when(repository.findById(id, OWNER)).thenReturn(Optional.of(job(id, "running", null)));
        when(events.events(id)).thenReturn(List.of());
        CachedBody body = projects.detail(id, OWNER);
        assertFalse(body.immutable());
        assertNull(body.etag());
    }

    @Test
    void malformedIdsAreNotFoundWithoutLookups() {
        assertThrows(NotFoundException.class, () -> projects.detail("20261205-1a2b3c4d", OWNER));
        assertThrows(NotFoundException.class, () -> projects.detail("P20261205-1A2B3C4D", OWNER));
        assertThrows(NotFoundException.class, () -> projects.detail("../../etc", OWNER));
        assertThrows(NotFoundException.class, () -> projects.download("migrador:catalog", OWNER));
        verifyNoInteractions(repository, cache, events);
    }

    @Test
    void downloadBuildsZipFromResultFilesAndSkipsUnsafePaths() throws IOException {
        String id = "P20261205-1a2b3c4d";
        ObjectNode result = resultWithFiles();
        ObjectNode evil = result.withArray("files").addObject();
        evil.put("path", "../../evil.sh");
        evil.put("content", "echo");
        when(repository.findById(id, OWNER)).thenReturn(Optional.of(job(id, "done", result)));

        ProjectDownload download = projects.download(id, OWNER);

        assertEquals("cooperativa-java.zip", download.fileName());
        Map<String, String> unzipped = unzip(download.zip());
        assertEquals(List.of("pom.xml", "src/main/java/app/migrated/Coopmain.java"), List.copyOf(unzipped.keySet()));
        assertEquals("public class Coopmain {}", unzipped.get("src/main/java/app/migrated/Coopmain.java"));
    }

    @Test
    void downloadAddsLegacySourcesAndDataFilesWithoutOverwritingGeneratedCode() throws IOException {
        String id = "P20261205-1a2b3c4d";
        ObjectNode result = resultWithFiles();
        when(repository.findById(id, OWNER)).thenReturn(Optional.of(job(id, "done", result)));
        when(repository.uploadedFiles(id)).thenReturn(Optional.of(mapper.readTree("["
                + "{\"path\":\"copy/SOCIO.cpy\",\"content\":\"01 SOCIO.\"},"
                + "{\"path\":\"data/movimientos.csv\",\"ignored\":true,\"content\":\"E;A1;5\\n\"},"
                + "{\"path\":\"pom.xml\",\"ignored\":true,\"content\":\"<datos/>\"},"
                + "{\"path\":\"logo.png\",\"ignored\":true},"
                + "{\"path\":\"src/COOPMAIN.cbl\",\"content\":\"STOP RUN.\"}]")));

        Map<String, String> unzipped = unzip(projects.download(id, OWNER).zip());

        assertEquals(List.of("pom.xml", "src/main/java/app/migrated/Coopmain.java", "legacy/copy/SOCIO.cpy",
                "legacy/src/COOPMAIN.cbl", "data/movimientos.csv"), List.copyOf(unzipped.keySet()));
        assertEquals("<project/>", unzipped.get("pom.xml"));
        assertEquals("STOP RUN.", unzipped.get("legacy/src/COOPMAIN.cbl"));
        assertEquals("E;A1;5\n", unzipped.get("data/movimientos.csv"));
    }

    @Test
    void downloadOfAnOlderProjectWithoutStoredDataStillWorks() throws IOException {
        String id = "P20261205-1a2b3c4d";
        when(repository.findById(id, OWNER)).thenReturn(Optional.of(job(id, "done", resultWithFiles())));
        when(repository.uploadedFiles(id)).thenReturn(Optional.of(mapper.readTree(
                "[{\"path\":\"A.cbl\",\"content\":\"X\"},{\"path\":\"datos.csv\",\"ignored\":true}]")));

        Map<String, String> unzipped = unzip(projects.download(id, OWNER).zip());

        assertEquals(List.of("pom.xml", "src/main/java/app/migrated/Coopmain.java", "legacy/A.cbl"),
                List.copyOf(unzipped.keySet()));
    }

    @Test
    void downloadRequiresDoneProject() {
        String id = "P20261205-1a2b3c4d";
        when(repository.findById(id, OWNER)).thenReturn(Optional.of(job(id, "running", null)));
        assertThrows(ConflictException.class, () -> projects.download(id, OWNER));
        when(repository.findById(id, OWNER)).thenReturn(Optional.empty());
        assertThrows(NotFoundException.class, () -> projects.download(id, OWNER));
    }

    @Test
    void anotherOwnersProjectIsNotFoundForDetailAndDownload() {
        String id = "P20261205-1a2b3c4d5e6f7a8b";
        when(cache.get("project", CacheKeys.project(id, "luis"))).thenReturn(Optional.empty());
        when(repository.findById(id, "luis")).thenReturn(Optional.empty());
        assertThrows(NotFoundException.class, () -> projects.detail(id, "luis"));
        assertThrows(NotFoundException.class, () -> projects.download(id, "luis"));
        verify(repository, never()).findById(id, OWNER);
        verifyNoInteractions(events);
    }

    @Test
    void legacyEightHexIdsAreStillAccepted() {
        String id = "P20261205-1a2b3c4d";
        when(repository.findById(id, OWNER)).thenReturn(Optional.empty());
        assertThrows(NotFoundException.class, () -> projects.download(id, OWNER));
        verify(repository).findById(id, OWNER);
        assertThrows(NotFoundException.class, () -> projects.download("P20261205-1a2b3c4d5", OWNER));
    }

    @Test
    void controlCharactersInArchiveTouchNothing() {
        Map<String, byte[]> items = entries();
        items.put("MAIN.cbl", text("       DISPLAY 'A'.\u0007\n"));
        UploadRejectedException error = assertThrows(UploadRejectedException.class,
                () -> projects.create(new ProjectUpload("cobol", "java", null, "x.zip", ZipFixtures.zip(items)),
                        OWNER));
        assertEquals("zip_control_chars", error.reason());
        verifyNoInteractions(repository, outbox, cache);
    }

    @Test
    void sampleIdBuildsTheProjectFromPublishedSamples() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        when(catalog.projectSamples()).thenReturn(SAMPLES);
        ProjectJob job = projects.create(new ProjectUpload("cobol", "java", null, null, null, "cooperativa-cobol"),
                OWNER);
        assertEquals("cooperativa-cobol", job.request().projectName());
        assertEquals(2, job.request().files());
        ArgumentCaptor<String> filesJson = ArgumentCaptor.forClass(String.class);
        verify(repository).insert(any(ProjectJob.class), eq(OWNER), anyString(), filesJson.capture(), eq(true), anyList(),
                eq(OutboxMessage.project(job.id(), null)), isNull());
        assertTrue(filesJson.getValue().contains("\"path\":\"copy/SOCIO.cpy\""));
        verify(outbox).wake();

        ProjectJob named = projects.create(new ProjectUpload("cobol", "go", "mio", null, null, "cooperativa-cobol"),
                OWNER);
        assertEquals("mio", named.request().projectName());
    }

    @Test
    void sampleIdAndFileAreMutuallyExclusive() {
        InvalidRequestException both = assertThrows(InvalidRequestException.class, () -> projects.create(
                new ProjectUpload("cobol", "java", null, "a.zip", archive(), "cooperativa-cobol"), OWNER));
        assertTrue(both.details().get(0).startsWith("file y sampleId"));
        assertThrows(InvalidRequestException.class, () -> projects.create(
                new ProjectUpload("cobol", "java", null, null, null, "  "), OWNER));
        assertThrows(InvalidRequestException.class, () -> projects.create(
                new ProjectUpload("cobol", "java", null, null, null, "../../x"), OWNER));
        verifyNoInteractions(repository, outbox, cache, catalog);
    }

    @Test
    void unknownSampleOrWrongLanguageIsRejected() {
        when(catalog.projectSamples()).thenReturn(SAMPLES);
        UploadRejectedException missing = assertThrows(UploadRejectedException.class, () -> projects.create(
                new ProjectUpload("cobol", "java", null, null, null, "no-existe"), OWNER));
        assertEquals("sample_not_found", missing.reason());
        assertEquals(400, missing.status());
        assertThrows(InvalidRequestException.class, () -> projects.create(
                new ProjectUpload("delphi", "java", null, null, null, "cooperativa-cobol"), OWNER));
        when(catalog.projectSamples()).thenReturn("no es json");
        assertEquals("sample_not_found", assertThrows(UploadRejectedException.class, () -> projects.create(
                new ProjectUpload("cobol", "java", null, null, null, "cooperativa-cobol"), OWNER)).reason());
        verifyNoInteractions(repository, outbox);
    }

    @Test
    void sampleFilesGoThroughTheSameArchiveValidation() {
        when(catalog.projectSamples()).thenReturn("[{\"id\":\"malo\",\"sourceLanguage\":\"cobol\",\"files\":["
                + "{\"path\":\"../fuera.cbl\",\"content\":\"X\"}]},{\"id\":\"control\",\"sourceLanguage\":"
                + "\"cobol\",\"files\":[{\"path\":\"A.cbl\",\"content\":\"\\u0007\"}]}]");
        assertEquals("zip_path", assertThrows(UploadRejectedException.class, () -> projects.create(
                new ProjectUpload("cobol", "java", null, null, null, "malo"), OWNER)).reason());
        assertEquals("zip_control_chars", assertThrows(UploadRejectedException.class, () -> projects.create(
                new ProjectUpload("cobol", "java", null, null, null, "control"), OWNER)).reason());
        verifyNoInteractions(repository, outbox);
    }

    @Test
    void remigrateReusesTheStoredFilesWithTheNewTarget() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        String original = "P20261205-1a2b3c4d5e6f7a8b";
        String filesJson = ProjectFilesJson.write(ProjectArchiveReader.read(archive(), "cobol").files());
        when(repository.findSource(original, OWNER)).thenReturn(Optional.of(
                new ProjectSource(original, "cobol", "java", "cooperativa-cobol", "a".repeat(64), filesJson, false, "logger")));

        Submission<ProjectJob> submission = projects.remigrate(original, " node ", OWNER, false, null);
        ProjectJob job = submission.job();

        assertFalse(submission.replayed());
        assertTrue(job.id().matches(ID_PATTERN), job.id());
        assertFalse(original.equals(job.id()));
        assertEquals("queued", job.status());
        assertEquals(new ProjectRequest("cobol", "node", "cooperativa-cobol", 2, 3), job.request());
        assertEquals(2, job.metrics().get("files").asInt());
        assertEquals(3, job.metrics().get("linesIn").asInt());
        ArgumentCaptor<List<JobEvent>> initial = listCaptor();
        verify(repository).insert(any(ProjectJob.class), eq(OWNER), eq("a".repeat(64)), eq(filesJson), eq(false),
                initial.capture(), eq(OutboxMessage.project(job.id(), null)), isNull());
        assertTrue(initial.getValue().get(0).message().contains("desde " + original), initial.getValue().get(0).message());
        verify(repository, never()).findSourceAnyOwner(anyString());
        verify(outbox).wake();
        assertEquals(1.0, registry.counter(ProjectService.SUBMITTED_METRIC, "source", "cobol", "target", "node")
                .count());
    }

    @Test
    void remigrateFromAnotherOwnerNeedsTheAllScopeAndBelongsToTheCaller() {
        when(cache.peek(CacheKeys.ENGINE_VERSION)).thenReturn(Optional.empty());
        String original = "P20261205-1a2b3c4d5e6f7a8b";
        String filesJson = "[{\"path\":\"A.cbl\",\"content\":\"       PROGRAM-ID. A.\\n\"}]";
        when(repository.findSourceAnyOwner(original)).thenReturn(Optional.of(
                new ProjectSource(original, "cobol", "java", "cooperativa-cobol", "b".repeat(64), filesJson, true, "logger")));

        ProjectJob job = projects.remigrate(original, "python", "admin@ejemplo.test", true, null).job();

        assertEquals(new ProjectRequest("cobol", "python", "cooperativa-cobol", 1, 1), job.request());
        verify(repository).insert(any(ProjectJob.class), eq("admin@ejemplo.test"), eq("b".repeat(64)), eq(filesJson),
                eq(true), anyList(), any(OutboxMessage.class), isNull());
        verify(repository, never()).findSource(anyString(), anyString());
    }

    @Test
    void remigrateRejectsTheSameOrAnInvalidTargetAndUnknownProjects() {
        String original = "P20261205-1a2b3c4d5e6f7a8b";
        when(repository.findSource(original, OWNER)).thenReturn(Optional.of(
                new ProjectSource(original, "cobol", "java", "cooperativa", "a".repeat(64), "[]", true, "logger")));
        InvalidRequestException same = assertThrows(InvalidRequestException.class,
                () -> projects.remigrate(original, "java", OWNER, false, null));
        assertTrue(same.details().get(0).contains("ya esta en java"), same.details().toString());
        assertThrows(InvalidRequestException.class, () -> projects.remigrate(original, "cobol", OWNER, false, null));
        assertThrows(InvalidRequestException.class, () -> projects.remigrate(original, null, OWNER, false, null));
        assertThrows(NotFoundException.class, () -> projects.remigrate("../x", "node", OWNER, false, null));
        assertThrows(NotFoundException.class,
                () -> projects.remigrate("P20261205-ffffffffffffffff", "node", OWNER, false, null));
        verify(repository, never()).insert(any(), any(), any(), any(), anyBoolean(), any(), any(), any());
        verifyNoInteractions(outbox);
    }

    @Test
    void projectIdsArePrefixedWithP() {
        String id = new JobIdGenerator().nextProject(Instant.parse("2026-12-05T23:59:59Z"));
        assertTrue(id.matches(ID_PATTERN), id);
    }

    private ObjectNode resultWithFiles() {
        ObjectNode result = mapper.createObjectNode();
        result.put("engineVersion", "3.0.0");
        ObjectNode pom = result.putArray("files").addObject();
        pom.put("path", "pom.xml");
        pom.put("content", "<project/>");
        ObjectNode main = result.withArray("files").addObject();
        main.put("path", "src/main/java/app/migrated/Coopmain.java");
        main.put("content", "public class Coopmain {}");
        return result;
    }

    private ProjectJob job(String id, String status, JsonNode result) {
        ObjectNode metrics = mapper.createObjectNode();
        metrics.put("files", 2);
        return new ProjectJob(id, Instant.EPOCH, Instant.EPOCH, null, Instant.EPOCH, status,
                new ProjectRequest("cobol", "java", "cooperativa", 2, 3), metrics, result, null, null, false, null);
    }

    private static byte[] archive() {
        Map<String, byte[]> items = entries();
        items.put("cooperativa-cobol/COOPMAIN.cbl", text(MAIN));
        items.put("cooperativa-cobol/CALCINT.cbl", text(CALC));
        items.put("cooperativa-cobol/README.txt", text("Ejemplo ficticio"));
        return ZipFixtures.zip(items);
    }

    private static Map<String, String> unzip(byte[] zip) throws IOException {
        Map<String, String> files = new LinkedHashMap<>();
        try (ZipInputStream input = new ZipInputStream(new ByteArrayInputStream(zip), StandardCharsets.UTF_8)) {
            ZipEntry entry;
            while ((entry = input.getNextEntry()) != null) {
                files.put(entry.getName(), new String(input.readAllBytes(), StandardCharsets.UTF_8));
            }
        }
        return files;
    }

    @SuppressWarnings("unchecked")
    private static ArgumentCaptor<List<JobEvent>> listCaptor() {
        return ArgumentCaptor.forClass((Class<List<JobEvent>>) (Class<?>) List.class);
    }

    @Test
    void readsAcrossOwnersShowTheOwnerMasked() {
        String id = "P20261205-1a2b3c4d5e6f7a8b";
        ProjectJob job = new ProjectJob(id, Instant.EPOCH, Instant.EPOCH, null, null, "running", null, null, null,
                null, null, false, null, "luis@ejemplo.test");
        when(repository.findByIdAnyOwner(id)).thenReturn(Optional.of(job));
        when(events.events(id)).thenReturn(List.of());
        CachedBody body = projects.detailAnyOwner(id, "ana@ejemplo.test");
        assertFalse(body.immutable());
        assertTrue(body.body().contains("\"owner\":\"lu•••@ej•••.test\",\"ownerSelf\":false"), body.body());

        when(repository.listAllOwners(50, 0, null)).thenReturn(List.of(job));
        lenient().when(repository.countAllOwners(null)).thenReturn(1L);
        assertTrue(projects.listAllOwners(null, null, null, "luis@ejemplo.test").items().get(0).ownerSelf());
    }
}
