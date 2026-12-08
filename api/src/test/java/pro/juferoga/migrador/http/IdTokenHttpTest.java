package pro.juferoga.migrador.http;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.sun.net.httpserver.HttpServer;
import io.quarkus.test.common.http.TestHTTPResource;
import io.quarkus.test.junit.QuarkusMock;
import io.quarkus.test.junit.QuarkusTest;
import io.quarkus.test.junit.QuarkusTestProfile;
import io.quarkus.test.junit.TestProfile;
import java.io.IOException;
import java.io.UncheckedIOException;
import java.net.InetSocketAddress;
import java.net.URI;
import java.net.URL;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.nio.charset.StandardCharsets;
import java.time.Instant;
import java.util.Map;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.JourneyRepository;
import pro.juferoga.migrador.repository.SurveyRepository;
import pro.juferoga.migrador.repository.UserRepository;
import pro.juferoga.migrador.service.IdTokens;
import pro.juferoga.migrador.service.TokenFixtures;

@QuarkusTest
@TestProfile(IdTokenHttpTest.Signed.class)
class IdTokenHttpTest {

    private static final TokenFixtures FIXTURES = TokenFixtures.seeded();
    private static final HttpServer JWKS = jwks();

    public static class Signed implements QuarkusTestProfile {
        @Override
        public Map<String, String> getConfigOverrides() {
            return Map.of(
                    "migrador.auth.required", "true",
                    "migrador.auth.id-token.enabled", "true",
                    "migrador.auth.id-token.audience", TokenFixtures.AUDIENCE,
                    "migrador.auth.id-token.jwks-url",
                    "http://127.0.0.1:" + JWKS.getAddress().getPort() + "/certs");
        }
    }

    @TestHTTPResource("/")
    URL base;

    private final HttpClient client = HttpClient.newHttpClient();

    @BeforeEach
    void setUp() throws Exception {
        QuarkusMock.installMockForType(new InMemoryUsers(), UserRepository.class);
        QuarkusMock.installMockForType(new JourneyRepository(H2Database.create().dataSource()),
                JourneyRepository.class);
        QuarkusMock.installMockForType(new SurveyRepository(H2Database.create().dataSource()),
                SurveyRepository.class);
        for (int i = 0; i < 50 && me(null, FIXTURES.token("ana@ejemplo.test")).statusCode() != 200; i++) {
            Thread.sleep(100);
        }
    }

    @Test
    void aValidTokenFromTheProxyIdentifiesTheUser() throws Exception {
        HttpResponse<String> response = me("ana@ejemplo.test", FIXTURES.token("ana@ejemplo.test"));
        assertEquals(200, response.statusCode(), response.body());
        assertTrue(response.body().contains("\"user\":\"ana@ejemplo.test\""), response.body());
        assertEquals(200, me(null, "Bearer " + FIXTURES.token("ana@ejemplo.test")).statusCode());
    }

    @Test
    void aRemoteUserWithoutTokenFromTheInternalNetworkIsAnonymous() throws Exception {
        assertEquals(401, me("raiz@ejemplo.test", null).statusCode());
    }

    @Test
    void aTokenForSomeoneElseDoesNotLetYouImpersonate() throws Exception {
        assertEquals(401, me("raiz@ejemplo.test", FIXTURES.token("ana@ejemplo.test")).statusCode());
    }

    @Test
    void aForgedOrExpiredTokenIsAnonymous() throws Exception {
        assertEquals(401, me("raiz@ejemplo.test", new TokenFixtures().token("raiz@ejemplo.test")).statusCode());
        long now = Instant.now().getEpochSecond();
        String expired = FIXTURES.token("RS256", TokenFixtures.KID, TokenFixtures.claims(TokenFixtures.ISSUER,
                "\"" + TokenFixtures.AUDIENCE + "\"", "raiz@ejemplo.test", true, now - 3600, now - 7200));
        assertEquals(401, me("raiz@ejemplo.test", expired).statusCode());
        String otherClient = FIXTURES.token("RS256", TokenFixtures.KID, TokenFixtures.claims(TokenFixtures.ISSUER,
                "\"otro-cliente\"", "raiz@ejemplo.test", true, now + 3600, now));
        assertEquals(401, me("raiz@ejemplo.test", otherClient).statusCode());
        assertEquals(401, me("raiz@ejemplo.test", "no.es.jwt").statusCode());
    }

    private HttpResponse<String> me(String remoteUser, String token) throws Exception {
        HttpRequest.Builder builder = HttpRequest.newBuilder(
                URI.create("http://" + base.getHost() + ":" + base.getPort() + "/api/me")).GET();
        if (remoteUser != null) {
            builder.header("Remote-User", remoteUser);
        }
        if (token != null) {
            builder.header(IdTokens.HEADER, token);
        }
        return client.send(builder.build(), HttpResponse.BodyHandlers.ofString());
    }

    private static HttpServer jwks() {
        try {
            HttpServer server = HttpServer.create(new InetSocketAddress("127.0.0.1", 0), 0);
            server.createContext("/certs", exchange -> {
                byte[] body = FIXTURES.jwks().getBytes(StandardCharsets.UTF_8);
                exchange.sendResponseHeaders(200, body.length);
                exchange.getResponseBody().write(body);
                exchange.close();
            });
            server.start();
            return server;
        } catch (IOException exception) {
            throw new UncheckedIOException(exception);
        }
    }
}
