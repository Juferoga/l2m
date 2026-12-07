package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import java.math.BigInteger;
import java.net.URI;
import java.net.http.HttpClient;
import java.net.http.HttpRequest;
import java.net.http.HttpResponse;
import java.security.GeneralSecurityException;
import java.security.KeyFactory;
import java.security.PublicKey;
import java.security.spec.RSAPublicKeySpec;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.util.Base64;
import java.util.HashMap;
import java.util.Map;
import java.util.Optional;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.atomic.AtomicBoolean;
import java.util.function.Function;
import org.jboss.logging.Logger;

final class Jwks implements Function<String, Optional<PublicKey>> {

    static final Duration MIN_INTERVAL = Duration.ofSeconds(30);

    private static final Logger LOG = Logger.getLogger(Jwks.class);
    private static final ObjectMapper MAPPER = new ObjectMapper();
    private static final int MAX_BODY = 64 * 1024;
    private static final int MIN_BITS = 2048;

    private final HttpClient client = HttpClient.newBuilder()
            .connectTimeout(Duration.ofSeconds(5))
            .followRedirects(HttpClient.Redirect.NEVER)
            .build();
    private final URI uri;
    private final Duration ttl;
    private final Clock clock;
    private final AtomicBoolean loading = new AtomicBoolean();
    private volatile Map<String, PublicKey> keys = Map.of();
    private volatile Instant loaded = Instant.EPOCH;
    private volatile Instant attempted = Instant.EPOCH;

    Jwks(URI uri, Duration ttl, Clock clock) {
        this.uri = uri;
        this.ttl = ttl;
        this.clock = clock;
    }

    @Override
    public Optional<PublicKey> apply(String kid) {
        Instant now = clock.instant();
        PublicKey key = keys.get(kid);
        boolean stale = now.isAfter(loaded.plus(ttl));
        if ((key == null || stale) && now.isAfter(attempted.plus(MIN_INTERVAL))) {
            refresh();
        }
        return Optional.ofNullable(key);
    }

    CompletableFuture<Void> refresh() {
        if (!loading.compareAndSet(false, true)) {
            return CompletableFuture.completedFuture(null);
        }
        attempted = clock.instant();
        HttpRequest request = HttpRequest.newBuilder(uri).timeout(Duration.ofSeconds(10)).GET().build();
        return client.sendAsync(request, HttpResponse.BodyHandlers.ofString())
                .thenAccept(this::accept)
                .exceptionally(error -> {
                    LOG.warnf("No se pudieron leer las llaves de %s: %s", uri, error.getClass().getSimpleName());
                    return null;
                })
                .whenComplete((ignored, error) -> loading.set(false));
    }

    private void accept(HttpResponse<String> response) {
        if (response.statusCode() != 200 || response.body().length() > MAX_BODY) {
            LOG.warnf("Las llaves de %s respondieron %d", uri, response.statusCode());
            return;
        }
        Map<String, PublicKey> parsed = parse(response.body());
        if (parsed.isEmpty()) {
            LOG.warnf("Las llaves de %s no traen ninguna RSA valida", uri);
            return;
        }
        keys = parsed;
        loaded = clock.instant();
    }

    static Map<String, PublicKey> parse(String json) {
        Map<String, PublicKey> parsed = new HashMap<>();
        try {
            for (JsonNode key : MAPPER.readTree(json).path("keys")) {
                String kid = key.path("kid").asText("");
                boolean rsa = "RSA".equals(key.path("kty").asText());
                boolean signing = key.path("use").asText("sig").equals("sig");
                boolean rs256 = key.path("alg").asText("RS256").equals("RS256");
                BigInteger modulus = unsigned(key.path("n").asText());
                if (!kid.isEmpty() && rsa && signing && rs256 && modulus.bitLength() >= MIN_BITS) {
                    parsed.put(kid, rsa(modulus, unsigned(key.path("e").asText())));
                }
            }
        } catch (Exception exception) {
            return Map.of();
        }
        return Map.copyOf(parsed);
    }

    private static BigInteger unsigned(String base64) {
        return new BigInteger(1, Base64.getUrlDecoder().decode(base64));
    }

    private static PublicKey rsa(BigInteger modulus, BigInteger exponent) throws GeneralSecurityException {
        return KeyFactory.getInstance("RSA").generatePublic(new RSAPublicKeySpec(modulus, exponent));
    }
}
