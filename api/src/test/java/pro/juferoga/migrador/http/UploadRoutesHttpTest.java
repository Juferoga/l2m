package pro.juferoga.migrador.http;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyBoolean;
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
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.ProjectJob;
import pro.juferoga.migrador.model.ProjectRequest;
import pro.juferoga.migrador.model.RateLimitDecision;
import pro.juferoga.migrador.model.Submission;
import pro.juferoga.migrador.repository.UserRepository;
import pro.juferoga.migrador.service.MigrationService;
import pro.juferoga.migrador.service.ProjectService;
import pro.juferoga.migrador.service.RateLimiter;
import pro.juferoga.migrador.service.TelemetryLimiter;
import pro.juferoga.migrador.model.CachedBody;
import org.eclipse.microprofile.config.ConfigProvider;

@QuarkusTest
class UploadRoutesHttpTest {

    @TestHTTPResource("/")
    URL base;

    private final HttpClient client = HttpClient.newHttpClient();
    private ProjectService projects;
    private MigrationService migrations;

    @BeforeEach
    void setUp() {
        projects = mock(ProjectService.class);
        migrations = mock(MigrationService.class);
        RateLimiter limiter = mock(RateLimiter.class);
        when(limiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.reject(9));
        when(projects.list(any(), any(), any(), anyString())).thenReturn(new Page<>(List.of(), 0));
        when(migrations.list(any(), any(), any(), anyString())).thenReturn(new Page<>(List.of(), 0));
        QuarkusMock.installMockForType(projects, ProjectService.class);
        QuarkusMock.installMockForType(migrations, MigrationService.class);
        QuarkusMock.installMockForType(limiter, RateLimiter.class);
        telemetryLimiter = mock(TelemetryLimiter.class);
        when(telemetryLimiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.allow());
        QuarkusMock.installMockForType(telemetryLimiter, TelemetryLimiter.class);
        QuarkusMock.installMockForType(new InMemoryUsers(), UserRepository.class);
    }

    private TelemetryLimiter telemetryLimiter;

    @Test
    void telemetryHasItsOwnBucket() throws Exception {
        String body = "{\"events\":[{\"type\":\"event\",\"name\":\"page_view\",\"page\":\"migrar\"}]}";
        assertEquals(204, post("/api/telemetry", "application/json", body).statusCode());
        when(telemetryLimiter.tryAcquire(anyString())).thenReturn(RateLimitDecision.reject(4));
        for (String path : List.of("/api/telemetry", "/api/telemetry/", "/api/telemetry;x=1", "//api/telemetry")) {
            HttpResponse<String> response = post(path, "application/json", body);
            assertEquals(429, response.statusCode(), path);
            assertEquals("4", response.headers().firstValue("Retry-After").orElse(""), path);
        }
    }

    @Test
    void telemetryBatchesWithApiRoutesAreAccepted() throws Exception {
        String body = "{\"events\":[{\"type\":\"api\",\"route\":\"GET /api/migrations\",\"value\":12.5},"
                + "{\"type\":\"api\",\"route\":\"PUT /api/users/:email/role\",\"value\":8},"
                + "{\"type\":\"vital\",\"name\":\"page_ready\",\"page\":\"privacidad\",\"value\":340},"
                + "{\"type\":\"event\",\"name\":\"page_view\",\"page\":\"migrar\"}]}";
        assertEquals(204, post("/api/telemetry", "application/json", body).statusCode());
    }

    @Test
    void ownerDependentResponsesArePrivateAndVaryOnRemoteUser() throws Exception {
        String id = "20261204-1a2b3c4d5e6f7a8b";
        when(migrations.detail(eq(id), anyString())).thenReturn(new CachedBody("{\"id\":\"x\"}", "\"e1\"", true));
        HttpResponse<String> response = client.send(HttpRequest.newBuilder(uri("/api/migrations/" + id)).GET().build(),
                HttpResponse.BodyHandlers.ofString());
        assertEquals(200, response.statusCode());
        assertEquals("private, max-age=86400, immutable", response.headers().firstValue("Cache-Control").orElse(""));
        assertEquals("Remote-User, Cookie", response.headers().firstValue("Vary").orElse(""));
    }

    @Test
    void trustedProxiesDefaultToLoopbackOnly() {
        assertEquals(List.of("127.0.0.1", "::1"), ConfigProvider.getConfig()
                .getValues("quarkus.http.proxy.trusted-proxies", String.class));
    }

    @Test
    void everyRouteToAnUploadIsRateLimited() throws Exception {
        for (String path : List.of("/api/projects", "/api/projects/", "/api/projects;x=1", "//api/projects",
                "/api/./projects", "/api/migrations", "/api/migrations/", "/api/migrations;x=1",
                "//api/migrations")) {
            boolean project = path.contains("projects");
            HttpResponse<String> response = project ? post(path, "multipart/form-data; boundary=x", "--x--\r\n")
                    : post(path, "application/json", "{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"java\",\"code\":\"X\"}");
            assertEquals(429, response.statusCode(), path + " " + response.body());
            assertEquals("9", response.headers().firstValue("Retry-After").orElse(""), path);
        }
        HttpResponse<String> json = post("/api/migrations", "application/json",
                "{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"java\",\"code\":\"X\"}");
        assertEquals(429, json.statusCode());
        verify(projects, never()).submit(any(), anyString(), any());
        verify(migrations, never()).submit(any(), anyString(), any());
    }

    @Test
    void remigrateIsRateLimitedAndPassesTargetOwnerScopeAndKey() throws Exception {
        String id = "P20261205-1a2b3c4d5e6f7a8b";
        String body = "{\"targetLanguage\":\"node\"}";
        for (String path : List.of("/api/projects/" + id + "/remigrate", "//api/projects/" + id + "/remigrate")) {
            HttpResponse<String> limited = post(path, "application/json", body);
            assertEquals(429, limited.statusCode(), path + " " + limited.body());
        }
        verify(projects, never()).remigrate(any(), any(), anyString(), anyBoolean(), any());

        RateLimiter open = mock(RateLimiter.class);
        when(open.tryAcquire(anyString())).thenReturn(RateLimitDecision.allow());
        QuarkusMock.installMockForType(open, RateLimiter.class);
        ProjectJob job = new ProjectJob("P20261205-9c8b7a6d5e4f3a2b", null, null, null, null, "queued",
                new ProjectRequest("cobol", "node", "cooperativa", 2, 3), null, null, null, null, false, null);
        when(projects.remigrate(eq(id), eq("node"), eq("ana.ficticia"), eq(false), eq("otra-vez-1")))
                .thenReturn(new Submission<>(job, false));
        HttpResponse<String> accepted = client.send(HttpRequest.newBuilder(uri("/api/projects/" + id + "/remigrate"))
                .header("Content-Type", "application/json").header("Remote-User", "ana.ficticia")
                .header("Idempotency-Key", "otra-vez-1").POST(HttpRequest.BodyPublishers.ofString(body)).build(),
                HttpResponse.BodyHandlers.ofString());
        assertEquals(202, accepted.statusCode(), accepted.body());
        assertTrue(accepted.body().contains("\"targetLanguage\":\"node\""), accepted.body());
        assertEquals("no-store", accepted.headers().firstValue("Cache-Control").orElse(""));

        HttpResponse<String> everyone = client.send(HttpRequest.newBuilder(
                uri("/api/projects/" + id + "/remigrate?scope=all")).header("Content-Type", "application/json")
                .header("Remote-User", "ana.ficticia").POST(HttpRequest.BodyPublishers.ofString(body)).build(),
                HttpResponse.BodyHandlers.ofString());
        assertEquals(403, everyone.statusCode(), everyone.body());
        verify(projects).remigrate(any(), any(), anyString(), anyBoolean(), any());
        verify(projects, never()).submit(any(), anyString(), any());
    }

    @Test
    void readsAreNotRateLimitedAndOwnerComesFromTrustedProxyHeader() throws Exception {
        HttpRequest request = HttpRequest.newBuilder(uri("/api/projects"))
                .header("Remote-User", "ana.ficticia").GET().build();
        HttpResponse<String> response = client.send(request, HttpResponse.BodyHandlers.ofString());
        assertEquals(200, response.statusCode(), response.body());
        verify(projects).list(any(), any(), any(), eq("ana.ficticia"));

        HttpResponse<String> anonymous = client.send(HttpRequest.newBuilder(uri("/api/migrations")).GET().build(),
                HttpResponse.BodyHandlers.ofString());
        assertEquals(200, anonymous.statusCode());
        verify(migrations).list(any(), any(), any(), eq("anonymous"));
    }

    @Test
    void listsSendTheTotalAndExposeItThroughCors() throws Exception {
        when(migrations.list(eq("2"), eq("4"), eq("done"), anyString())).thenReturn(new Page<>(List.of(), 37));
        String origin = ConfigProvider.getConfig().getValue("quarkus.http.cors.origins", String.class).split(",")[0];
        HttpResponse<String> response = client.send(HttpRequest.newBuilder(uri("/api/migrations?limit=2&offset=4&status=done"))
                .header("Origin", origin).GET().build(), HttpResponse.BodyHandlers.ofString());
        assertEquals(200, response.statusCode(), response.body());
        assertEquals("[]", response.body());
        assertEquals("37", response.headers().firstValue("X-Total-Count").orElse(null));
        String exposed = response.headers().firstValue("Access-Control-Expose-Headers").orElse("");
        assertTrue(exposed.contains("X-Total-Count"), exposed);

        HttpResponse<String> projectsResponse = client.send(HttpRequest.newBuilder(uri("/api/projects"))
                .header("Origin", origin).GET().build(), HttpResponse.BodyHandlers.ofString());
        assertEquals("0", projectsResponse.headers().firstValue("X-Total-Count").orElse(null));
    }

    @Test
    void idempotentReplaysAreMarkedAndTheHeadersCrossCors() throws Exception {
        RateLimiter open = mock(RateLimiter.class);
        when(open.tryAcquire(anyString())).thenReturn(RateLimitDecision.allow());
        QuarkusMock.installMockForType(open, RateLimiter.class);
        Job job = new Job("20261205-1a2b3c4d5e6f7a8b", null, null, null, null, "queued", null, null, null, null,
                null, null, false, null);
        when(migrations.submit(any(), anyString(), eq("pedido-1"))).thenReturn(new Submission<>(job, true));
        when(migrations.submit(any(), anyString(), eq("pedido-2"))).thenReturn(new Submission<>(job, false));
        String origin = ConfigProvider.getConfig().getValue("quarkus.http.cors.origins", String.class).split(",")[0];
        String body = "{\"sourceLanguage\":\"cobol\",\"targetLanguage\":\"java\",\"code\":\"X\"}";

        HttpResponse<String> replay = client.send(HttpRequest.newBuilder(uri("/api/migrations"))
                .header("Content-Type", "application/json").header("Origin", origin)
                .header("Idempotency-Key", "pedido-1").POST(HttpRequest.BodyPublishers.ofString(body)).build(),
                HttpResponse.BodyHandlers.ofString());
        assertEquals(202, replay.statusCode(), replay.body());
        assertEquals("true", replay.headers().firstValue("Idempotent-Replayed").orElse(null));
        String exposed = replay.headers().firstValue("Access-Control-Expose-Headers").orElse("");
        assertTrue(exposed.contains("Idempotent-Replayed"), exposed);

        HttpResponse<String> first = client.send(HttpRequest.newBuilder(uri("/api/migrations"))
                .header("Content-Type", "application/json").header("Idempotency-Key", "pedido-2")
                .POST(HttpRequest.BodyPublishers.ofString(body)).build(), HttpResponse.BodyHandlers.ofString());
        assertEquals(202, first.statusCode());
        assertTrue(first.headers().firstValue("Idempotent-Replayed").isEmpty());

        for (String path : List.of("/api/migrations", "/api/projects")) {
            HttpResponse<String> invalid = client.send(HttpRequest.newBuilder(uri(path))
                    .header("Content-Type", path.contains("projects") ? "multipart/form-data; boundary=x"
                            : "application/json")
                    .header("Idempotency-Key", "con espacio").POST(HttpRequest.BodyPublishers.ofString(body)).build(),
                    HttpResponse.BodyHandlers.ofString());
            assertEquals(400, invalid.statusCode(), path);
            assertTrue(invalid.body().contains("validation_error"), invalid.body());
        }

        HttpResponse<String> preflight = client.send(HttpRequest.newBuilder(uri("/api/projects"))
                .header("Origin", origin).header("Access-Control-Request-Method", "POST")
                .header("Access-Control-Request-Headers", "idempotency-key")
                .method("OPTIONS", HttpRequest.BodyPublishers.noBody()).build(), HttpResponse.BodyHandlers.ofString());
        String allowed = preflight.headers().firstValue("Access-Control-Allow-Headers").orElse("");
        assertTrue(allowed.toLowerCase().contains("idempotency-key"), allowed);
    }

    private HttpResponse<String> post(String path, String type, String body) throws Exception {
        HttpRequest request = HttpRequest.newBuilder(uri(path))
                .header("Content-Type", type)
                .POST(HttpRequest.BodyPublishers.ofString(body))
                .build();
        return client.send(request, HttpResponse.BodyHandlers.ofString());
    }

    private URI uri(String path) {
        return URI.create("http://" + base.getHost() + ":" + base.getPort() + path);
    }
}
