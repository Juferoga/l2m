package pro.juferoga.migrador.service;

import java.nio.charset.StandardCharsets;
import java.security.KeyPair;
import java.security.KeyPairGenerator;
import java.security.PrivateKey;
import java.security.SecureRandom;
import java.security.Signature;
import java.security.interfaces.RSAPublicKey;
import java.time.Instant;
import java.util.Base64;

public final class TokenFixtures {

    public static final String AUDIENCE = "cliente.apps.googleusercontent.com";
    public static final String ISSUER = "https://accounts.google.com";
    public static final String KID = "llave-1";

    private static final Base64.Encoder URL = Base64.getUrlEncoder().withoutPadding();

    private final KeyPair pair;

    public TokenFixtures() {
        this(null);
    }

    private TokenFixtures(byte[] seed) {
        try {
            KeyPairGenerator generator = KeyPairGenerator.getInstance("RSA");
            if (seed == null) {
                generator.initialize(2048);
            } else {
                SecureRandom random = SecureRandom.getInstance("SHA1PRNG");
                random.setSeed(seed);
                generator.initialize(2048, random);
            }
            pair = generator.generateKeyPair();
        } catch (Exception exception) {
            throw new IllegalStateException(exception);
        }
    }

    public static TokenFixtures seeded() {
        return new TokenFixtures("l2m-id-token-http-test".getBytes(StandardCharsets.UTF_8));
    }

    public RSAPublicKey publicKey() {
        return (RSAPublicKey) pair.getPublic();
    }

    public String jwks() {
        return "{\"keys\":[{\"kty\":\"RSA\",\"use\":\"sig\",\"alg\":\"RS256\",\"kid\":\"" + KID + "\",\"n\":\""
                + URL.encodeToString(unsigned(publicKey().getModulus().toByteArray())) + "\",\"e\":\""
                + URL.encodeToString(unsigned(publicKey().getPublicExponent().toByteArray())) + "\"}]}";
    }

    public String token(String email) {
        long now = Instant.now().getEpochSecond();
        return token("RS256", KID, claims(ISSUER, "\"" + AUDIENCE + "\"", email, true, now + 3600, now));
    }

    public static String claims(String issuer, String audience, String email, boolean verified, long exp, long iat) {
        return "{\"iss\":\"" + issuer + "\",\"aud\":" + audience + ",\"sub\":\"1234\",\"email\":\"" + email
                + "\",\"email_verified\":" + verified + ",\"exp\":" + exp + ",\"iat\":" + iat + "}";
    }

    public String token(String alg, String kid, String claims) {
        return token(pair.getPrivate(), alg, kid, claims);
    }

    public static String token(PrivateKey key, String alg, String kid, String claims) {
        String content = encode("{\"alg\":\"" + alg + "\",\"kid\":\"" + kid + "\",\"typ\":\"JWT\"}") + "."
                + encode(claims);
        try {
            Signature signer = Signature.getInstance("SHA256withRSA");
            signer.initSign(key);
            signer.update(content.getBytes(StandardCharsets.US_ASCII));
            return content + "." + URL.encodeToString(signer.sign());
        } catch (Exception exception) {
            throw new IllegalStateException(exception);
        }
    }

    public PrivateKey privateKey() {
        return pair.getPrivate();
    }

    private static String encode(String json) {
        return URL.encodeToString(json.getBytes(StandardCharsets.UTF_8));
    }

    private static byte[] unsigned(byte[] bytes) {
        if (bytes.length > 1 && bytes[0] == 0) {
            byte[] trimmed = new byte[bytes.length - 1];
            System.arraycopy(bytes, 1, trimmed, 0, trimmed.length);
            return trimmed;
        }
        return bytes;
    }
}
