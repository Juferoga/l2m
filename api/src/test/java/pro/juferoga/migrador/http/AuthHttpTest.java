package pro.juferoga.migrador.http;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyString;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.atLeastOnce;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import com.fasterxml.jackson.databind.ObjectMapper;
import io.quarkus.test.common.http.TestHTTPResource;
import io.quarkus.test.junit.QuarkusMock;
import io.quarkus.test.junit.QuarkusTest;
import java.net.URI;
import java.net.URL;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.time.Instant;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.CachedBody;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.ProjectDownload;
import pro.juferoga.migrador.model.ProjectJob;
import pro.juferoga.migrador.model.RateLimitDecision;
import pro.juferoga.migrador.model.Submission;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.JobRepository;
import pro.juferoga.migrador.repository.JourneyRepository;
import pro.juferoga.migrador.repository.ProjectRepository;
import pro.juferoga.migrador.repository.SurveyRepository;
import pro.juferoga.migrador.repository.UserRepository;
import pro.juferoga.migrador.service.CatalogService;
import pro.juferoga.migrador.service.JourneyLimiter;
import pro.juferoga.migrador.service.MigrationService;
import pro.juferoga.migrador.service.ProjectService;
import pro.juferoga.migrador.service.Owners;
import pro.juferoga.migrador.service.RateLimiter;
import pro.juferoga.migrador.service.RevealLimiter;
import pro.juferoga.migrador.service.SurveyLimiter;

@QuarkusTest
class AuthHttpTest {

    private static final String ADMIN = "raiz@ejemplo.test";
    private static final String JOB = "20261205-1a2b3c4d5e6f7a8b";
    private static final String PROJECT = "P20261205-1a2b3c4d5e6f7a8b";
    private static final String MIGRATION_BODY = "{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"java\",\"code\":\"X\"}";
    private static final String BOUNDARY = "frontera";
    private static final String PROJECT_BODY = "--" + BOUNDARY + "\r\nContent-Disposition: form-data; name=\"sampleId\""
            + "\r\n\r\nnomina\r\n--" + BOUNDARY + "--\r\n";
    private static final AtomicInteger SEQUENCE = new AtomicInteger();
    private static final InMemoryUsers users = new InMemoryUsers();
    private static final String TOUR_BODY = "{\"version\":1,\"events\":[{\"step\":0,\"action\":\"started\"},"
            + "{\"step\":2,\"action\":\"step\"},{\"step\":4,\"action\":\"completed\"}]}";
    private static final String CES_DUE = "\"surveys\":{\"ces\":{\"due\":true}}";

    @TestHTTPResource("/")
    URL base;

    private final HttpClient client = HttpClient.newHttpClient();
    private MigrationService migrations;
    private ProjectService projects;
    private JourneyLimiter journeyLimiter;
    private RevealLimiter revealLimiter;
    private SurveyLimiter surveyLimiter;
    private H2Database surveyStore;

    @BeforeEach
    void setUp() {
        migrations = mock(MigrationService.class);
        projects = mock(ProjectService.class);
        RateLimiter limiter = mock(RateLimiter.class);
        when(limiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.allow());
        journeyLimiter = mock(JourneyLimiter.class);
        when(journeyLimiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.allow());
        revealLimiter = mock(RevealLimiter.class);
        when(revealLimiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.allow());
        Job job = new Job(JOB, null, null, null, null, "queued", null, null, null, null, null, null, false, null);
        ProjectJob project = new ProjectJob(PROJECT, null, null, null, null, "queued", null, null, null, null, null,
                false, null);
        when(migrations.submit(any(), anyString(), any())).thenReturn(new Submission<>(job, false));
        when(projects.submit(any(), anyString(), any())).thenReturn(new Submission<>(project, false));
        when(migrations.list(any(), any(), any(), anyString())).thenReturn(new Page<>(List.of(), 0));
        when(projects.list(any(), any(), any(), anyString())).thenReturn(new Page<>(List.of(), 0));
        when(migrations.listAllOwners(any(), any(), any(), anyString())).thenReturn(new Page<>(
                List.of(job.withOwner("equis@ye.test").withOwnerName("Equis").seenBy("otra@ye.test")), 9));
        when(projects.listAllOwners(any(), any(), any(), anyString())).thenReturn(new Page<>(List.of(), 4));
        when(migrations.detail(eq(JOB), anyString())).thenReturn(new CachedBody("{\"id\":\"mine\"}", "\"e1\"", true));
        when(migrations.detailAnyOwner(eq(JOB), anyString())).thenReturn(new CachedBody("{\"id\":\"all\"}", "\"e2\"", true));
        when(projects.detail(eq(PROJECT), anyString())).thenReturn(new CachedBody("{\"id\":\"mine\"}", "\"e3\"", true));
        when(projects.detailAnyOwner(eq(PROJECT), anyString())).thenReturn(new CachedBody("{\"id\":\"all\"}", "\"e4\"", true));
        when(projects.downloadAnyOwner(PROJECT)).thenReturn(new ProjectDownload("p.zip", new byte[] {1}));
        when(projects.download(eq(PROJECT), anyString())).thenReturn(new ProjectDownload("p.zip", new byte[] {2}));
        QuarkusMock.installMockForType(migrations, MigrationService.class);
        QuarkusMock.installMockForType(projects, ProjectService.class);
        QuarkusMock.installMockForType(limiter, RateLimiter.class);
        QuarkusMock.installMockForType(users, UserRepository.class);
        QuarkusMock.installMockForType(journeyLimiter, JourneyLimiter.class);
        QuarkusMock.installMockForType(revealLimiter, RevealLimiter.class);
        QuarkusMock.installMockForType(new JourneyRepository(H2Database.create().dataSource()),
                JourneyRepository.class);
        surveyLimiter = mock(SurveyLimiter.class);
        when(surveyLimiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.allow());
        QuarkusMock.installMockForType(surveyLimiter, SurveyLimiter.class);
        surveyStore = H2Database.create();
        ObjectMapper mapper = new ObjectMapper();
        QuarkusMock.installMockForType(new SurveyRepository(surveyStore.dataSource()), SurveyRepository.class);
        QuarkusMock.installMockForType(new JobRepository(surveyStore.dataSource(), mapper), JobRepository.class);
        QuarkusMock.installMockForType(new ProjectRepository(surveyStore.dataSource(), mapper),
                ProjectRepository.class);
    }

    private static String fresh(String name) {
        return name + "-" + SEQUENCE.incrementAndGet() + "@ejemplo.test";
    }

    private String auditor() throws Exception {
        String email = fresh("auditora");
        get(email, "/api/me");
        assertEquals(200, setRole(ADMIN, email, "auditor").statusCode());
        return email;
    }

    @Test
    void meReportsTheRoleAndRegistersOnFirstLogin() throws Exception {
        String email = fresh("Ana");
        HttpResponse<String> me = get(email, "/api/me");
        assertEquals(200, me.statusCode());
        assertEquals("private, no-store", me.headers().firstValue("Cache-Control").orElse(""));
        assertTrue(me.body().contains("\"user\":\"" + email.toLowerCase() + "\""), me.body());
        assertTrue(me.body().contains("\"role\":\"migrador\""), me.body());
        assertTrue(me.body().contains("\"authenticated\":true,\"loginRequired\":false"), me.body());
        assertTrue(users.find(email.toLowerCase()).isPresent());

        HttpResponse<String> anonymous = get(null, "/api/me");
        assertEquals("{\"user\":\"anonymous\",\"role\":\"migrador\",\"authenticated\":false,"
                + "\"loginRequired\":false,\"revealEmails\":false,\"journeys\":{\"tour\":null},"
                + "\"surveys\":{\"ces\":{\"due\":false}}}",
                anonymous.body());
        assertTrue(me.body().endsWith(CES_DUE + "}"), me.body());
        assertTrue(me.body().contains("\"revealEmails\":false,\"journeys\":{\"tour\":null}"), me.body());
        assertTrue(get(ADMIN, "/api/me").body().contains("\"revealEmails\":true"));
        assertTrue(get(ADMIN, "/api/me").body().contains("\"role\":\"admin\""));
    }

    @Test
    void writesAreForAdminsAndMigradoresOnly() throws Exception {
        String migrador = fresh("migra");
        String auditor = auditor();
        for (String who : List.of(ADMIN, migrador)) {
            assertEquals(202, postMigration(who).statusCode(), who);
            assertEquals(202, postProject(who).statusCode(), who);
        }
        HttpResponse<String> denied = postMigration(auditor);
        assertEquals(403, denied.statusCode());
        assertTrue(denied.body().contains("\"error\":\"forbidden\""), denied.body());
        assertEquals(403, postProject(auditor).statusCode());
        verify(migrations, never()).submit(any(), eq(auditor), any());
        verify(projects, never()).submit(any(), eq(auditor), any());
    }

    @Test
    void scopeAllIsReadOnlyForAuditorsAndAdmins() throws Exception {
        String migrador = fresh("migra");
        String auditor = auditor();
        for (String path : List.of("/api/migrations?scope=all", "/api/projects?scope=all",
                "/api/migrations/" + JOB + "?scope=all", "/api/projects/" + PROJECT + "?scope=all",
                "/api/projects/" + PROJECT + "/download?scope=all")) {
            assertEquals(403, get(migrador, path).statusCode(), path);
            assertEquals(200, get(auditor, path).statusCode(), path);
            assertEquals(200, get(ADMIN, path).statusCode(), path);
        }
        HttpResponse<String> list = get(auditor, "/api/migrations?scope=all");
        assertEquals("9", list.headers().firstValue("X-Total-Count").orElse(""));
        assertTrue(list.body().contains("\"owner\":\"eq•••@y•••.test\",\"ownerName\":\"Equis\",\"ownerSelf\":false"),
                list.body());
        verify(migrations, atLeastOnce()).listAllOwners(any(), any(), any(), eq(auditor));
        HttpResponse<String> detail = get(auditor, "/api/migrations/" + JOB + "?scope=all");
        assertEquals("{\"id\":\"all\"}", detail.body());
        assertEquals("private, no-cache", detail.headers().firstValue("Cache-Control").orElse(""));
        assertEquals("Remote-User, Cookie", detail.headers().firstValue("Vary").orElse(""));

        HttpResponse<String> own = get(auditor, "/api/migrations/" + JOB);
        assertEquals("{\"id\":\"mine\"}", own.body());
        assertEquals("private, max-age=86400, immutable", own.headers().firstValue("Cache-Control").orElse(""));
        get(auditor, "/api/migrations");
        verify(migrations).list(any(), any(), any(), eq(auditor));
        assertEquals(400, get(ADMIN, "/api/migrations?scope=todo").statusCode());
    }

    @Test
    void usersAreForAdminsOnly() throws Exception {
        String migrador = fresh("migra");
        String auditor = auditor();
        get(migrador, "/api/me");
        assertEquals(403, get(migrador, "/api/users").statusCode());
        assertEquals(403, get(auditor, "/api/users").statusCode());
        assertEquals(403, setRole(migrador, migrador, "admin").statusCode());
        assertEquals(403, setRole(auditor, migrador, "auditor").statusCode());

        HttpResponse<String> list = get(ADMIN, "/api/users?limit=200&q=" + migrador);
        assertEquals(200, list.statusCode(), list.body());
        assertEquals("1", list.headers().firstValue("X-Total-Count").orElse(""));
        assertEquals("private, no-store", list.headers().firstValue("Cache-Control").orElse(""));
        assertTrue(list.body().contains("\"id\":\"" + idOf(migrador) + "\",\"email\":\"mi•••@ej•••.test\""),
                list.body());
        assertTrue(list.body().contains("\"self\":false"), list.body());
        assertTrue(list.body().contains("\"tour\":null"), list.body());
        assertTrue(list.body().contains("\"activity\":{\"migrations\":0"), list.body());
        assertFalse(list.body().contains(migrador), list.body());
        assertTrue(list.body().contains("\"pinned\":false"), list.body());
        assertTrue(list.body().contains("\"createdAt\""), list.body());
        HttpResponse<String> admins = get(ADMIN, "/api/users?q=raiz");
        assertTrue(admins.body().contains("\"pinned\":true"), admins.body());
        assertTrue(admins.body().contains("\"self\":true"), admins.body());
    }

    @Test
    void roleChangesApplyOnTheNextRequest() throws Exception {
        String email = fresh("luis");
        assertEquals(202, postMigration(email).statusCode());
        HttpResponse<String> changed = setRole(ADMIN, email.toUpperCase(), "auditor");
        assertEquals(200, changed.statusCode(), changed.body());
        assertTrue(changed.body().contains("\"role\":\"auditor\""), changed.body());
        assertEquals(403, postMigration(email).statusCode());
        assertEquals(200, get(email, "/api/migrations?scope=all").statusCode());
        assertEquals(200, setRole(ADMIN, email, "migrador").statusCode());
        assertEquals(202, postMigration(email).statusCode());
        assertEquals(403, get(email, "/api/migrations?scope=all").statusCode());
    }

    @Test
    void roleChangeErrors() throws Exception {
        HttpResponse<String> missing = setRole(ADMIN, "nadie@ejemplo.test", "auditor");
        assertEquals(404, missing.statusCode());
        HttpResponse<String> pinned = setRole(ADMIN, ADMIN, "migrador");
        assertEquals(409, pinned.statusCode());
        assertTrue(pinned.body().contains("\"error\":\"admin_pinned\""), pinned.body());
        String email = fresh("eva");
        get(email, "/api/me");
        assertEquals(400, setRole(ADMIN, email, "root").statusCode());
        assertEquals(400, send(ADMIN, HttpRequest.newBuilder(uri("/api/users/" + email + "/role"))
                .header("Content-Type", "application/json")
                .PUT(HttpRequest.BodyPublishers.ofString("{\"role\":\"auditor\",\"extra\":1}"))).statusCode());
    }

    @Test
    void rolesChangeByPublicIdAndStillByEmail() throws Exception {
        String email = fresh("rita");
        get(email, "/api/me");
        HttpResponse<String> byId = setRole(ADMIN, idOf(email), "auditor");
        assertEquals(200, byId.statusCode(), byId.body());
        assertTrue(byId.body().contains("\"id\":\"" + idOf(email) + "\""), byId.body());
        assertTrue(byId.body().contains("\"role\":\"auditor\""), byId.body());
        assertEquals(200, setRole(ADMIN, email, "migrador").statusCode());
        assertEquals(404, setRole(ADMIN, "00000000-0000-0000-0000-000000000000", "auditor").statusCode());
    }

    @Test
    void onlyThePinnedAdminRevealsEmailsAndWithinItsQuota() throws Exception {
        String email = fresh("vera");
        String admin = fresh("jefa");
        get(email, "/api/me");
        get(admin, "/api/me");
        assertEquals(200, setRole(ADMIN, admin, "admin").statusCode());
        assertTrue(get(admin, "/api/me").body().contains("\"revealEmails\":false"));

        assertEquals(403, reveal(email, idOf(email)).statusCode());
        HttpResponse<String> notPinned = reveal(admin, idOf(email));
        assertEquals(403, notPinned.statusCode());
        assertTrue(notPinned.body().contains("\"error\":\"reveal_forbidden\""), notPinned.body());
        assertEquals(0, get(admin, "/api/users?q=" + email).headers().firstValue("X-Total-Count").map(Integer::parseInt)
                .orElse(-1));

        HttpResponse<String> revealed = reveal(ADMIN, idOf(email));
        assertEquals(200, revealed.statusCode(), revealed.body());
        assertEquals("{\"id\":\"" + idOf(email) + "\",\"email\":\"" + email + "\"}", revealed.body());
        assertEquals("private, no-store", revealed.headers().firstValue("Cache-Control").orElse(""));
        assertTrue(users.reveals().contains(ADMIN + ">" + idOf(email)));
        assertEquals(404, reveal(ADMIN, "00000000-0000-0000-0000-000000000000").statusCode());

        when(revealLimiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.reject(60));
        HttpResponse<String> limited = reveal(ADMIN, idOf(email));
        assertEquals(429, limited.statusCode());
        assertEquals("60", limited.headers().firstValue("Retry-After").orElse(""));
        verify(revealLimiter, atLeastOnce()).tryAcquire("owner:" + Owners.tag(ADMIN));
    }

    @Test
    void theTourIsRecordedPerUserAndSummarizedForAdmins() throws Exception {
        String email = fresh("teo");
        assertEquals(401, postEvents(null, "principal", TOUR_BODY).statusCode());
        assertEquals(404, postEvents(email, "otro", TOUR_BODY).statusCode());
        HttpResponse<String> invalid = postEvents(email, "principal",
                "{\"version\":1,\"events\":[{\"step\":51,\"action\":\"step\"}]}");
        assertEquals(400, invalid.statusCode());
        assertTrue(invalid.body().contains("\"error\":\"validation_error\""), invalid.body());
        assertTrue(invalid.body().contains("events[0].step: debe ser menor que o igual a 50"), invalid.body());
        for (String body : List.of("{\"version\":1,\"events\":[]}", "{\"version\":0,\"events\":[{\"step\":0,"
                + "\"action\":\"started\"}]}", "{\"version\":1,\"events\":[{\"step\":0,\"action\":\"visto\"}]}")) {
            assertEquals(400, postEvents(email, "principal", body).statusCode(), body);
        }

        assertEquals(204, postEvents(email, "principal", TOUR_BODY).statusCode());
        assertTrue(get(email, "/api/me").body().contains("\"journeys\":{\"tour\":{\"key\":\"principal\","
                + "\"version\":1,\"status\":\"completed\",\"step\":4}}"));
        verify(journeyLimiter, atLeastOnce()).tryAcquire("owner:" + Owners.tag(email.toLowerCase()));

        assertEquals(403, get(email, "/api/journeys/tour/principal/summary").statusCode());
        HttpResponse<String> summary = get(ADMIN, "/api/journeys/tour/principal/summary");
        assertEquals(200, summary.statusCode(), summary.body());
        assertEquals("private, no-store", summary.headers().firstValue("Cache-Control").orElse(""));
        assertTrue(summary.body().startsWith("{\"key\":\"principal\",\"version\":1,"), summary.body());
        assertTrue(summary.body().contains("\"completed\":1"), summary.body());
        assertEquals(404, get(ADMIN, "/api/journeys/tour/otro/summary").statusCode());

        when(journeyLimiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.reject(3));
        assertEquals(429, postEvents(email, "principal", TOUR_BODY).statusCode());
    }

    @Test
    void theCesSurveyIsOfferedOnceToWritersAndSummarizedForAdmins() throws Exception {
        String email = fresh("eva");
        String other = fresh("otro");
        String auditor = auditor();
        surveyStore.job("migration_job", "s-eva", email, "done", Instant.now());
        surveyStore.job("migration_job", "s-otro", other, "done", Instant.now());
        surveyStore.job("project_job", "p-eva", email, "running", Instant.now());
        String answer = "{\"version\":1,\"outcome\":\"answered\",\"score\":6,\"jobId\":\"s-eva\"}";

        assertTrue(get(email, "/api/me").body().contains(CES_DUE));
        assertTrue(get(ADMIN, "/api/me").body().contains(CES_DUE));
        assertTrue(get(auditor, "/api/me").body().contains("\"surveys\":{\"ces\":{\"due\":false}}"));
        assertEquals(401, postSurvey(null, "ces", answer).statusCode());
        assertEquals(403, postSurvey(auditor, "ces", answer).statusCode());
        assertEquals(404, postSurvey(email, "nps", answer).statusCode());
        for (String body : List.of("{\"version\":1,\"outcome\":\"answered\",\"jobId\":\"s-eva\"}",
                "{\"version\":1,\"outcome\":\"answered\",\"score\":8,\"jobId\":\"s-eva\"}",
                "{\"version\":1,\"outcome\":\"later\",\"jobId\":\"s-eva\"}",
                "{\"version\":1,\"outcome\":\"answered\",\"score\":6,\"comment\":\"" + "x".repeat(501)
                        + "\",\"jobId\":\"s-eva\"}")) {
            HttpResponse<String> invalid = postSurvey(email, "ces", body);
            assertEquals(400, invalid.statusCode(), body);
            assertTrue(invalid.body().contains("\"error\":\"validation_error\""), invalid.body());
        }
        HttpResponse<String> foreign = postSurvey(email, "ces", answer.replace("s-eva", "s-otro"));
        assertEquals(404, foreign.statusCode());
        assertTrue(foreign.body().contains("\"error\":\"survey_target_not_found\""), foreign.body());
        HttpResponse<String> running = postSurvey(email, "ces",
                "{\"version\":1,\"outcome\":\"dismissed\",\"projectId\":\"p-eva\"}");
        assertEquals(409, running.statusCode());
        assertTrue(running.body().contains("\"error\":\"survey_target_not_done\""), running.body());

        assertEquals(204, postSurvey(email, "ces", answer).statusCode());
        assertTrue(get(email, "/api/me").body().contains("\"surveys\":{\"ces\":{\"due\":false}}"));
        HttpResponse<String> again = postSurvey(email, "ces", answer);
        assertEquals(409, again.statusCode());
        assertTrue(again.body().contains("\"error\":\"survey_not_due\""), again.body());
        verify(surveyLimiter, atLeastOnce()).tryAcquire("owner:" + Owners.tag(email));

        assertEquals(403, get(email, "/api/surveys/ces/summary").statusCode());
        assertEquals(403, get(auditor, "/api/surveys/ces/summary").statusCode());
        assertEquals(404, get(ADMIN, "/api/surveys/nps/summary").statusCode());
        HttpResponse<String> summary = get(ADMIN, "/api/surveys/ces/summary");
        assertEquals(200, summary.statusCode(), summary.body());
        assertEquals("private, no-store", summary.headers().firstValue("Cache-Control").orElse(""));
        assertEquals("{\"version\":1,\"responses\":1,\"dismissed\":0,\"score\":null,\"easy\":null,"
                + "\"distribution\":null,\"pairs\":[],\"comments\":[]}", summary.body());

        when(surveyLimiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.reject(60));
        HttpResponse<String> limited = postSurvey(other, "ces", answer.replace("s-eva", "s-otro"));
        assertEquals(429, limited.statusCode());
        assertTrue(limited.body().contains("\"error\":\"rate_limited\""), limited.body());
    }

    private String idOf(String email) {
        return users.find(email.toLowerCase()).orElseThrow().publicId();
    }

    @Test
    void houseSamplesDownloadAsZipWithASessionAndCorpusSamplesDoNot() throws Exception {
        CatalogService catalog = mock(CatalogService.class);
        when(catalog.projectSamples()).thenReturn("[{\"id\":\"cooperativa-cobol\",\"sourceLanguage\":\"cobol\","
                + "\"title\":\"Cooperativa\",\"files\":[{\"path\":\"MAIN.cbl\",\"content\":\"x\"}]},"
                + "{\"id\":\"ompf-cobol-curso4\",\"sourceLanguage\":\"cobol\",\"title\":\"Curso\",\"files\":[],"
                + "\"origen\":{\"repo\":\"o/r\",\"commit\":\"abc\",\"url\":\"u\",\"licencia\":\"MIT\",\"ruta\":\".\"}}]");
        QuarkusMock.installMockForType(catalog, CatalogService.class);
        String email = fresh("zip");

        HttpResponse<String> list = get(email, "/api/samples/projects");
        assertEquals(200, list.statusCode());
        assertTrue(list.body().contains("\"nivel\":\"medio\""), list.body());
        assertTrue(list.body().contains("\"descargable\":true"), list.body());
        assertTrue(list.body().contains("\"descargable\":false"), list.body());

        HttpResponse<String> zip = get(email, "/api/samples/projects/cooperativa-cobol/zip");
        assertEquals(200, zip.statusCode());
        assertEquals("application/zip", zip.headers().firstValue("Content-Type").orElse(""));
        assertEquals("attachment; filename=\"cooperativa-cobol.zip\"",
                zip.headers().firstValue("Content-Disposition").orElse(""));
        assertEquals("private, max-age=3600", zip.headers().firstValue("Cache-Control").orElse(""));
        assertTrue(zip.body().startsWith("PK"));

        for (String id : List.of("ompf-cobol-curso4", "no-existe")) {
            HttpResponse<String> missing = get(email, "/api/samples/projects/" + id + "/zip");
            assertEquals(404, missing.statusCode(), id);
            assertTrue(missing.body().contains("\"error\":\"sample_not_downloadable\""), missing.body());
        }
    }

    private HttpResponse<String> reveal(String who, String id) throws Exception {
        return send(who, HttpRequest.newBuilder(uri("/api/users/" + id + "/reveal"))
                .POST(HttpRequest.BodyPublishers.noBody()));
    }

    private HttpResponse<String> postEvents(String who, String key, String body) throws Exception {
        return send(who, HttpRequest.newBuilder(uri("/api/journeys/tour/" + key + "/events"))
                .header("Content-Type", "application/json").POST(HttpRequest.BodyPublishers.ofString(body)));
    }

    private HttpResponse<String> postSurvey(String who, String key, String body) throws Exception {
        return send(who, HttpRequest.newBuilder(uri("/api/surveys/" + key + "/responses"))
                .header("Content-Type", "application/json").POST(HttpRequest.BodyPublishers.ofString(body)));
    }

    private HttpResponse<String> postMigration(String who) throws Exception {
        return send(who, HttpRequest.newBuilder(uri("/api/migrations")).header("Content-Type", "application/json")
                .POST(HttpRequest.BodyPublishers.ofString(MIGRATION_BODY)));
    }

    private HttpResponse<String> postProject(String who) throws Exception {
        return send(who, HttpRequest.newBuilder(uri("/api/projects"))
                .header("Content-Type", "multipart/form-data; boundary=" + BOUNDARY)
                .POST(HttpRequest.BodyPublishers.ofString(PROJECT_BODY)));
    }

    private HttpResponse<String> setRole(String who, String target, String role) throws Exception {
        return send(who, HttpRequest.newBuilder(uri("/api/users/" + target + "/role"))
                .header("Content-Type", "application/json")
                .PUT(HttpRequest.BodyPublishers.ofString("{\"role\":\"" + role + "\"}")));
    }

    private HttpResponse<String> get(String who, String path) throws Exception {
        return send(who, HttpRequest.newBuilder(uri(path)).GET());
    }

    private HttpResponse<String> send(String who, HttpRequest.Builder builder) throws Exception {
        if (who != null) {
            builder.header("Remote-User", who);
        }
        return client.send(builder.build(), HttpResponse.BodyHandlers.ofString());
    }

    private URI uri(String path) {
        return URI.create("http://" + base.getHost() + ":" + base.getPort() + path);
    }
}
