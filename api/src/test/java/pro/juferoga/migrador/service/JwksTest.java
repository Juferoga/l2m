package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.sun.net.httpserver.HttpServer;
import java.net.InetSocketAddress;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.time.Clock;
import java.time.Duration;
import java.util.Optional;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;

class JwksTest {

    private final TokenFixtures fixtures = new TokenFixtures();
    private final AtomicInteger status = new AtomicInteger(200);
    private final AtomicInteger hits = new AtomicInteger();
    private HttpServer server;

    @BeforeEach
    void start() throws Exception {
        server = HttpServer.create(new InetSocketAddress("127.0.0.1", 0), 0);
        server.createContext("/certs", exchange -> {
            hits.incrementAndGet();
            byte[] body = fixtures.jwks().getBytes(StandardCharsets.UTF_8);
            exchange.sendResponseHeaders(status.get(), body.length);
            exchange.getResponseBody().write(body);
            exchange.close();
        });
        server.start();
    }

    @AfterEach
    void stop() {
        server.stop(0);
    }

    private Jwks jwks() {
        return new Jwks(URI.create("http://127.0.0.1:" + server.getAddress().getPort() + "/certs"),
                Duration.ofHours(1), Clock.systemUTC());
    }

    @Test
    void loadsTheKeysAndLooksThemUpByKid() throws Exception {
        Jwks jwks = jwks();
        jwks.refresh().get(5, TimeUnit.SECONDS);
        assertEquals(Optional.of(fixtures.publicKey()), jwks.apply(TokenFixtures.KID));
        assertEquals(Optional.empty(), jwks.apply("otra"));
        assertTrue(hits.get() >= 1);
    }

    @Test
    void anUnknownKidDoesNotHammerTheServer() throws Exception {
        Jwks jwks = jwks();
        jwks.refresh().get(5, TimeUnit.SECONDS);
        int before = hits.get();
        for (int i = 0; i < 20; i++) {
            jwks.apply("otra");
        }
        assertEquals(before, hits.get());
    }

    @Test
    void anErrorResponseLeavesNoKeys() throws Exception {
        status.set(500);
        Jwks jwks = jwks();
        jwks.refresh().get(5, TimeUnit.SECONDS);
        assertEquals(Optional.empty(), jwks.apply(TokenFixtures.KID));
    }
}
