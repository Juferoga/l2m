package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

import io.vertx.core.http.HttpConnection;
import io.vertx.core.http.HttpServerRequest;
import io.vertx.core.net.SocketAddress;
import java.time.Clock;
import java.util.List;
import java.util.Optional;
import org.junit.jupiter.api.Test;

class OwnersTest {

    private final TrustedProxies proxies = new TrustedProxies(
            List.of("127.0.0.1", "::1", "10.0.0.0/8", "172.16.0.0/12", "192.168.0.0/16", "fd00::/8", "proxy.local",
                    "basura/99"));
    private final Owners owners = new Owners(proxies);

    @Test
    void trustedProxyRangesMatchByCidr() {
        assertTrue(proxies.trusts("127.0.0.1"));
        assertTrue(proxies.trusts("10.200.3.4"));
        assertTrue(proxies.trusts("172.31.255.255"));
        assertFalse(proxies.trusts("172.32.0.1"));
        assertTrue(proxies.trusts("192.168.1.10"));
        assertFalse(proxies.trusts("192.169.0.1"));
        assertTrue(proxies.trusts("::1"));
        assertTrue(proxies.trusts("fd12:3456::1"));
        assertFalse(proxies.trusts("2001:db8::1"));
        assertFalse(proxies.trusts("203.0.113.7"));
        assertFalse(proxies.trusts("proxy.local"));
        assertFalse(proxies.trusts(null));
        assertFalse(new TrustedProxies(List.of()).trusts("127.0.0.1"));
    }

    @Test
    void remoteUserIsHonouredOnlyFromTrustedProxies() {
        assertEquals("ana.ficticia", owners.resolve("10.0.0.5", "ana.ficticia"));
        assertEquals("ana.ficticia", owners.resolve("10.0.0.5", "  ana.ficticia "));
        assertEquals(Owners.ANONYMOUS, owners.resolve("203.0.113.7", "ana.ficticia"));
        assertEquals(Owners.ANONYMOUS, owners.resolve("10.0.0.5", null));
        assertEquals(Owners.ANONYMOUS, owners.resolve(null, "ana.ficticia"));
    }

    @Test
    void malformedRemoteUserFallsBackToAnonymous() {
        assertEquals(Owners.ANONYMOUS, owners.resolve("10.0.0.5", ""));
        assertEquals(Owners.ANONYMOUS, owners.resolve("10.0.0.5", "ana ficticia"));
        assertEquals(Owners.ANONYMOUS, owners.resolve("10.0.0.5", "ana\nX-Admin: 1"));
        assertEquals(Owners.ANONYMOUS, owners.resolve("10.0.0.5", "a".repeat(101)));
        assertEquals("a".repeat(100), owners.resolve("10.0.0.5", "a".repeat(100)));
        assertEquals("luis+qa@ejemplo.test", owners.resolve("10.0.0.5", "luis+qa@ejemplo.test"));
    }

    @Test
    void peerIsTheSocketNotTheForwardedAddress() {
        HttpServerRequest request = mock(HttpServerRequest.class);
        HttpConnection connection = mock(HttpConnection.class);
        when(request.connection()).thenReturn(connection);
        when(connection.remoteAddress()).thenReturn(SocketAddress.inetSocketAddress(41000, "203.0.113.7"));
        when(request.getHeader(Owners.HEADER)).thenReturn("ana.ficticia");
        assertEquals(Owners.ANONYMOUS, owners.of(request));

        when(connection.remoteAddress()).thenReturn(SocketAddress.inetSocketAddress(41000, "172.18.0.4"));
        assertEquals("ana.ficticia", owners.of(request));
        assertEquals(Owners.ANONYMOUS, owners.of(null));
    }

    @Test
    void ownerTagIsStableAndDistinct() {
        assertEquals(16, Owners.tag("ana").length());
        assertEquals(Owners.tag("ana"), Owners.tag("ana"));
        assertNotEquals(Owners.tag("ana"), Owners.tag("luis"));
        assertEquals(Owners.tag(Owners.ANONYMOUS), Owners.tag(null));
    }

    @Test
    void withIdTokensOnlyASignedTokenFromTheProxyCounts() {
        TokenFixtures fixtures = new TokenFixtures();
        IdTokens tokens = new IdTokens(true, List.of(TokenFixtures.ISSUER), TokenFixtures.AUDIENCE,
                kid -> Optional.of(fixtures.publicKey()), Clock.systemUTC());
        Owners strict = new Owners(proxies, tokens);
        String token = fixtures.token("ana@ejemplo.test");
        assertEquals("ana@ejemplo.test", strict.resolve("10.0.0.5", null, token));
        assertEquals("ana@ejemplo.test", strict.resolve("10.0.0.5", "Ana@Ejemplo.test", token));
        assertEquals(Owners.ANONYMOUS, strict.resolve("10.0.0.5", "raiz@ejemplo.test", null));
        assertEquals(Owners.ANONYMOUS, strict.resolve("10.0.0.5", "raiz@ejemplo.test", token));
        assertEquals(Owners.ANONYMOUS, strict.resolve("10.0.0.5", "raiz@ejemplo.test", new TokenFixtures().token(
                "raiz@ejemplo.test")));
        assertEquals(Owners.ANONYMOUS, strict.resolve("203.0.113.7", null, token));
    }
}
