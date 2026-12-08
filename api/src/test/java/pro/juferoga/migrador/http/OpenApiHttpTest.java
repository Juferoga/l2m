package pro.juferoga.migrador.http;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import io.quarkus.test.common.http.TestHTTPResource;
import io.quarkus.test.junit.QuarkusTest;
import java.net.URI;
import java.net.URL;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import org.junit.jupiter.api.Test;

@QuarkusTest
class OpenApiHttpTest {

    @TestHTTPResource("/")
    URL base;

    private final HttpClient client = HttpClient.newBuilder().followRedirects(HttpClient.Redirect.NORMAL).build();

    @Test
    void theSpecIsServedUnderApiWithTheMainRoutesAndExamples() throws Exception {
        HttpResponse<String> response = get("/api/openapi");
        assertEquals(200, response.statusCode());
        String spec = response.body();
        for (String fragment : new String[] {"/api/migrations:", "/api/projects:", "/api/projects/{id}/remigrate:", "/api/me:", "/api/rules:",
                "/api/journeys/tour/{key}/events:", "/api/journeys/tour/{key}/summary:", "/api/users/{id}/reveal:",
                "/api/users/{id}/role:", "reveal_forbidden",
                "/api/surveys/{key}/responses:", "/api/surveys/{key}/summary:", "survey_not_due",
                "Encolar una migración", "20261204-1a2b3c4d5e6f7a8b", "Idempotency-Key"}) {
            assertTrue(spec.contains(fragment), fragment);
        }
    }

    @Test
    void swaggerUiIsServedUnderApiDocsWithItsOwnPolicy() throws Exception {
        HttpResponse<String> response = get("/api/docs/");
        assertEquals(200, response.statusCode());
        assertTrue(response.body().contains("swagger-ui"), response.body());
        String policy = response.headers().firstValue("Content-Security-Policy").orElse("");
        assertTrue(policy.contains("script-src 'self'"), policy);
        assertTrue(policy.contains("frame-ancestors 'none'"), policy);
    }

    @Test
    void theRestOfTheApiKeepsTheStrictPolicy() throws Exception {
        String policy = get("/api/me").headers().firstValue("Content-Security-Policy").orElse("");
        assertTrue(policy.startsWith("default-src 'none'"), policy);
        String spec = get("/api/openapi").headers().firstValue("Content-Security-Policy").orElse("");
        assertTrue(spec.startsWith("default-src 'none'"), spec);
    }

    private HttpResponse<String> get(String path) throws Exception {
        return client.send(HttpRequest.newBuilder(URI.create(base.toString().replaceAll("/$", "") + path)).GET()
                .build(), HttpResponse.BodyHandlers.ofString());
    }
}
