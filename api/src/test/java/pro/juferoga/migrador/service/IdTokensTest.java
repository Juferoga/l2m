package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.time.Clock;
import java.time.Instant;
import java.time.ZoneOffset;
import java.util.Base64;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import org.junit.jupiter.api.Test;

class IdTokensTest {

    private static final String EMAIL = "ana@ejemplo.test";

    private final TokenFixtures fixtures = new TokenFixtures();
    private final long now = Instant.now().getEpochSecond();
    private final IdTokens tokens = tokens(Clock.systemUTC());

    private IdTokens tokens(Clock clock) {
        return new IdTokens(true, List.of(TokenFixtures.ISSUER, "accounts.google.com"), TokenFixtures.AUDIENCE,
                kid -> TokenFixtures.KID.equals(kid) ? Optional.of(fixtures.publicKey()) : Optional.empty(), clock);
    }

    private String signed(String claims) {
        return fixtures.token("RS256", TokenFixtures.KID, claims);
    }

    private String claims(String issuer, String audience, boolean verified, long exp) {
        return TokenFixtures.claims(issuer, audience, EMAIL, verified, exp, now);
    }

    @Test
    void acceptsAValidGoogleIdToken() {
        assertEquals(Optional.of(EMAIL), tokens.email(fixtures.token(EMAIL)));
        assertEquals(Optional.of(EMAIL), tokens.email("Bearer " + fixtures.token(EMAIL)));
        assertEquals(Optional.of(EMAIL), tokens.email(signed(claims("accounts.google.com",
                "\"" + TokenFixtures.AUDIENCE + "\"", true, now + 60))));
    }

    @Test
    void rejectsTokensSignedWithAnotherKey() {
        TokenFixtures other = new TokenFixtures();
        assertEquals(Optional.empty(), tokens.email(other.token(EMAIL)));
        String[] parts = fixtures.token(EMAIL).split("\\.");
        String forged = Base64.getUrlEncoder().withoutPadding().encodeToString(
                TokenFixtures.claims(TokenFixtures.ISSUER, "\"" + TokenFixtures.AUDIENCE + "\"", "raiz@ejemplo.test",
                        true, now + 3600, now).getBytes());
        assertEquals(Optional.empty(), tokens.email(parts[0] + "." + forged + "." + parts[2]));
    }

    @Test
    void rejectsOtherAlgorithmsAndUnknownKeys() {
        String claims = claims(TokenFixtures.ISSUER, "\"" + TokenFixtures.AUDIENCE + "\"", true, now + 3600);
        assertEquals(Optional.empty(), tokens.email(fixtures.token("none", TokenFixtures.KID, claims)));
        assertEquals(Optional.empty(), tokens.email(fixtures.token("HS256", TokenFixtures.KID, claims)));
        assertEquals(Optional.empty(), tokens.email(fixtures.token("RS256", "otra", claims)));
        String unsigned = fixtures.token("RS256", TokenFixtures.KID, claims);
        assertEquals(Optional.empty(), tokens.email(unsigned.substring(0, unsigned.lastIndexOf('.') + 1)));
    }

    @Test
    void checksIssuerAudienceAndVerifiedEmail() {
        String audience = "\"" + TokenFixtures.AUDIENCE + "\"";
        assertEquals(Optional.empty(), tokens.email(signed(claims("https://evil.test", audience, true, now + 3600))));
        assertEquals(Optional.empty(), tokens.email(signed(claims(TokenFixtures.ISSUER, "\"otro-cliente\"", true,
                now + 3600))));
        assertEquals(Optional.empty(), tokens.email(signed(claims(TokenFixtures.ISSUER, audience, false, now + 3600))));
        assertEquals(Optional.empty(), tokens.email(signed(claims(TokenFixtures.ISSUER,
                "[\"otro-cliente\"," + audience + "]", true, now + 3600))));
        assertEquals(Optional.of(EMAIL), tokens.email(signed(claims(TokenFixtures.ISSUER, "[" + audience + "]", true,
                now + 3600))));
    }

    @Test
    void checksExpirationWithASmallLeeway() {
        String audience = "\"" + TokenFixtures.AUDIENCE + "\"";
        assertEquals(Optional.empty(), tokens.email(signed(claims(TokenFixtures.ISSUER, audience, true,
                now - IdTokens.LEEWAY_SECONDS - 5))));
        assertEquals(Optional.of(EMAIL), tokens.email(signed(claims(TokenFixtures.ISSUER, audience, true, now - 5))));
        IdTokens past = tokens(Clock.fixed(Instant.ofEpochSecond(now - 600), ZoneOffset.UTC));
        assertEquals(Optional.empty(), past.email(fixtures.token(EMAIL)));
    }

    @Test
    void ignoresGarbageAndStaysOffWhenDisabled() {
        assertEquals(Optional.empty(), tokens.email(null));
        assertEquals(Optional.empty(), tokens.email(""));
        assertEquals(Optional.empty(), tokens.email("a.b"));
        assertEquals(Optional.empty(), tokens.email("a.b.c"));
        assertEquals(Optional.empty(), tokens.email("x".repeat(9000)));
        assertFalse(IdTokens.disabled().enabled());
        assertEquals(Optional.empty(), IdTokens.disabled().email(fixtures.token(EMAIL)));
        assertTrue(tokens.enabled());
    }

    @Test
    void parsesOnlyStrongRsaSigningKeys() {
        assertEquals(Map.of(TokenFixtures.KID, fixtures.publicKey()), Jwks.parse(fixtures.jwks()));
        assertEquals(Map.of(), Jwks.parse(fixtures.jwks().replace("\"sig\"", "\"enc\"")));
        assertEquals(Map.of(), Jwks.parse(fixtures.jwks().replace("\"RSA\"", "\"EC\"")));
        assertEquals(Map.of(), Jwks.parse("no es json"));
    }
}
