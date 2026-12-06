package pro.juferoga.migrador.http;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyString;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import io.quarkus.test.common.http.TestHTTPResource;
import io.quarkus.test.junit.QuarkusMock;
import io.quarkus.test.junit.QuarkusTest;
import java.net.URI;
import java.net.URL;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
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
import pro.juferoga.migrador.repository.UserRepository;
import pro.juferoga.migrador.service.MigrationService;
import pro.juferoga.migrador.service.ProjectService;
import pro.juferoga.migrador.service.RateLimiter;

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

    @TestHTTPResource("/")
    URL base;

    private final HttpClient client = HttpClient.newHttpClient();
    private MigrationService migrations;
    private ProjectService projects;

    @BeforeEach
    void setUp() {
        migrations = mock(MigrationService.class);
        projects = mock(ProjectService.class);
        RateLimiter limiter = mock(RateLimiter.class);
        when(limiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.allow());
        Job job = new Job(JOB, null, null, null, null, "queued", null, null, null, null, null, null, false, null);
        ProjectJob project = new ProjectJob(PROJECT, null, null, null, null, "queued", null, null, null, null, null,
                false, null);
        when(migrations.submit(any(), anyString(), any())).thenReturn(new Submission<>(job, false));
        when(projects.submit(any(), anyString(), any())).thenReturn(new Submission<>(project, false));
        when(migrations.list(any(), any(), any(), anyString())).thenReturn(new Page<>(List.of(), 0));
        when(projects.list(any(), any(), any(), anyString())).thenReturn(new Page<>(List.of(), 0));
        when(migrations.listAllOwners(any(), any(), any())).thenReturn(new Page<>(List.of(job.withOwner("x@y.test")), 9));
        when(projects.listAllOwners(any(), any(), any())).thenReturn(new Page<>(List.of(), 4));
        when(migrations.detail(eq(JOB), anyString())).thenReturn(new CachedBody("{\"id\":\"mine\"}", "\"e1\"", true));
        when(migrations.detailAnyOwner(JOB)).thenReturn(new CachedBody("{\"id\":\"all\"}", "\"e2\"", true));
        when(projects.detail(eq(PROJECT), anyString())).thenReturn(new CachedBody("{\"id\":\"mine\"}", "\"e3\"", true));
        when(projects.detailAnyOwner(PROJECT)).thenReturn(new CachedBody("{\"id\":\"all\"}", "\"e4\"", true));
        when(projects.downloadAnyOwner(PROJECT)).thenReturn(new ProjectDownload("p.zip", new byte[] {1}));
        when(projects.download(eq(PROJECT), anyString())).thenReturn(new ProjectDownload("p.zip", new byte[] {2}));
        QuarkusMock.installMockForType(migrations, MigrationService.class);
        QuarkusMock.installMockForType(projects, ProjectService.class);
        QuarkusMock.installMockForType(limiter, RateLimiter.class);
        QuarkusMock.installMockForType(users, UserRepository.class);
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
        assertTrue(me.body().contains("\"authenticated\":true"), me.body());
        assertTrue(users.find(email.toLowerCase()).isPresent());

        HttpResponse<String> anonymous = get(null, "/api/me");
        assertEquals("{\"user\":\"anonymous\",\"role\":\"migrador\",\"authenticated\":false}", anonymous.body());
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
        assertTrue(list.body().contains("\"owner\":\"x@y.test\""), list.body());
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
        assertTrue(list.body().contains("\"email\":\"" + migrador + "\""), list.body());
        assertTrue(list.body().contains("\"pinned\":false"), list.body());
        assertTrue(list.body().contains("\"createdAt\""), list.body());
        HttpResponse<String> admins = get(ADMIN, "/api/users?q=raiz");
        assertTrue(admins.body().contains("\"pinned\":true"), admins.body());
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
