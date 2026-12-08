package pro.juferoga.migrador.http;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import io.quarkus.test.common.http.TestHTTPResource;
import io.quarkus.test.junit.QuarkusMock;
import io.quarkus.test.junit.QuarkusTest;
import io.quarkus.test.junit.QuarkusTestProfile;
import io.quarkus.test.junit.TestProfile;
import java.net.URI;
import java.net.URL;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.repository.UserRepository;

@QuarkusTest
@TestProfile(AuthRequiredHttpTest.Required.class)
class AuthRequiredHttpTest {

    public static class Required implements QuarkusTestProfile {
        @Override
        public Map<String, String> getConfigOverrides() {
            return Map.of("migrador.auth.required", "true", "quarkus.http.proxy.trusted-proxies", "10.9.9.9");
        }
    }

    @TestHTTPResource("/")
    URL base;

    private final HttpClient client = HttpClient.newHttpClient();
    private InMemoryUsers users;

    @BeforeEach
    void setUp() {
        users = new InMemoryUsers();
        QuarkusMock.installMockForType(users, UserRepository.class);
    }

    @Test
    void withoutATrustedIdentityEveryApiRouteIs401() throws Exception {
        for (String path : List.of("/api/me", "/api/migrations", "/api/projects", "/api/rules", "/api/samples",
                "/api/samples/projects", "/api/samples/projects/cooperativa-cobol/zip",
                "/api/users", "/api/metrics/summary", "/api/journeys/tour/principal/summary",
                "/api/surveys/ces/summary")) {
            HttpResponse<String> response = get(path, null);
            assertEquals(401, response.statusCode(), path);
            assertTrue(response.body().contains("\"error\":\"unauthenticated\""), response.body());
        }
        HttpResponse<String> post = client.send(HttpRequest.newBuilder(uri("/api/migrations"))
                .header("Content-Type", "application/json")
                .POST(HttpRequest.BodyPublishers.ofString("{}")).build(), HttpResponse.BodyHandlers.ofString());
        assertEquals(401, post.statusCode());
    }

    @Test
    void aForgedRemoteUserFromAnUntrustedPeerIsIgnored() throws Exception {
        HttpResponse<String> forged = get("/api/me", "raiz@ejemplo.test");
        assertEquals(401, forged.statusCode());
        assertEquals(0, users.count(null, true));
        assertEquals(401, get("/api/users", "raiz@ejemplo.test").statusCode());
    }

    @Test
    void healthStaysOpen() throws Exception {
        assertTrue(get("/health", null).statusCode() != 401);
    }

    private HttpResponse<String> get(String path, String who) throws Exception {
        HttpRequest.Builder builder = HttpRequest.newBuilder(uri(path)).GET();
        if (who != null) {
            builder.header("Remote-User", who);
        }
        return client.send(builder.build(), HttpResponse.BodyHandlers.ofString());
    }

    private URI uri(String path) {
        return URI.create("http://" + base.getHost() + ":" + base.getPort() + path);
    }
}
