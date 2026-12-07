package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import io.quarkus.runtime.Startup;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.net.URI;
import java.nio.charset.StandardCharsets;
import java.security.PublicKey;
import java.security.Signature;
import java.time.Clock;
import java.time.Duration;
import java.util.Base64;
import java.util.List;
import java.util.Optional;
import java.util.Set;
import java.util.function.Function;
import java.util.stream.Collectors;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;

@Startup
@ApplicationScoped
public class IdTokens {

    public static final String HEADER = "X-Auth-Request-Id-Token";

    static final long LEEWAY_SECONDS = 60;

    private static final Logger LOG = Logger.getLogger(IdTokens.class);
    private static final ObjectMapper MAPPER = new ObjectMapper();
    private static final int MAX_LENGTH = 8192;
    private static final String BEARER = "bearer ";

    private final boolean enabled;
    private final Set<String> issuers;
    private final String audience;
    private final Function<String, Optional<PublicKey>> keys;
    private final Clock clock;

    @Inject
    public IdTokens(MigradorConfig config) {
        this(config.idTokenEnabled(), config.idTokenIssuers(), audience(config), keys(config), Clock.systemUTC());
    }

    IdTokens(boolean enabled, List<String> issuers, String audience, Function<String, Optional<PublicKey>> keys,
            Clock clock) {
        this.enabled = enabled;
        this.issuers = issuers.stream().map(String::strip).filter(text -> !text.isEmpty()).collect(Collectors.toSet());
        this.audience = audience;
        this.keys = keys;
        this.clock = clock;
        if (enabled) {
            LOG.infof("Identidad por token firmado activa: emisores %s", this.issuers);
        }
    }

    public static IdTokens disabled() {
        return new IdTokens(false, List.of(), null, kid -> Optional.empty(), Clock.systemUTC());
    }

    public boolean enabled() {
        return enabled;
    }

    public Optional<String> email(String raw) {
        if (!enabled || raw == null) {
            return Optional.empty();
        }
        String token = raw.strip();
        if (token.regionMatches(true, 0, BEARER, 0, BEARER.length())) {
            token = token.substring(BEARER.length()).strip();
        }
        if (token.isEmpty() || token.length() > MAX_LENGTH) {
            return Optional.empty();
        }
        try {
            return verify(token);
        } catch (Exception exception) {
            return Optional.empty();
        }
    }

    private Optional<String> verify(String token) throws Exception {
        String[] parts = token.split("\\.", -1);
        if (parts.length != 3) {
            return Optional.empty();
        }
        Base64.Decoder decoder = Base64.getUrlDecoder();
        JsonNode header = MAPPER.readTree(decoder.decode(parts[0]));
        if (!"RS256".equals(header.path("alg").asText()) || !header.path("kid").isTextual()) {
            return Optional.empty();
        }
        Optional<PublicKey> key = keys.apply(header.path("kid").asText());
        if (key.isEmpty() || !signed(key.get(), parts[0] + "." + parts[1], decoder.decode(parts[2]))) {
            return Optional.empty();
        }
        JsonNode claims = MAPPER.readTree(decoder.decode(parts[1]));
        if (!issuers.contains(claims.path("iss").asText()) || !audienceMatches(claims) || !current(claims)
                || !verified(claims.path("email_verified"))) {
            return Optional.empty();
        }
        String email = claims.path("email").asText("").strip();
        return email.isEmpty() ? Optional.empty() : Optional.of(email);
    }

    private static boolean signed(PublicKey key, String content, byte[] signature) throws Exception {
        Signature verifier = Signature.getInstance("SHA256withRSA");
        verifier.initVerify(key);
        verifier.update(content.getBytes(StandardCharsets.US_ASCII));
        return verifier.verify(signature);
    }

    private boolean audienceMatches(JsonNode claims) {
        JsonNode aud = claims.path("aud");
        if (aud.isTextual()) {
            return aud.asText().equals(audience);
        }
        if (!aud.isArray() || aud.isEmpty()) {
            return false;
        }
        boolean listed = false;
        for (JsonNode value : aud) {
            listed |= value.asText().equals(audience);
        }
        return listed && (aud.size() == 1 || audience.equals(claims.path("azp").asText()));
    }

    private boolean current(JsonNode claims) {
        long now = clock.instant().getEpochSecond();
        JsonNode exp = claims.path("exp");
        if (!exp.isNumber() || exp.asLong() + LEEWAY_SECONDS <= now) {
            return false;
        }
        JsonNode iat = claims.path("iat");
        JsonNode nbf = claims.path("nbf");
        return (!iat.isNumber() || iat.asLong() - LEEWAY_SECONDS <= now)
                && (!nbf.isNumber() || nbf.asLong() - LEEWAY_SECONDS <= now);
    }

    private static boolean verified(JsonNode value) {
        return value.isBoolean() ? value.asBoolean() : "true".equals(value.asText());
    }

    private static String audience(MigradorConfig config) {
        String value = config.idTokenAudience().map(String::strip).orElse("");
        if (config.idTokenEnabled() && value.isEmpty()) {
            throw new IllegalStateException(
                    "MIGRADOR_ID_TOKEN_AUDIENCE debe tener el client id de OAuth cuando MIGRADOR_ID_TOKEN_ENABLED=true");
        }
        return value;
    }

    private static Function<String, Optional<PublicKey>> keys(MigradorConfig config) {
        if (!config.idTokenEnabled()) {
            return kid -> Optional.empty();
        }
        Jwks jwks = new Jwks(URI.create(config.idTokenJwksUrl()), Duration.ofSeconds(config.idTokenJwksTtl()),
                Clock.systemUTC());
        jwks.refresh();
        return jwks;
    }
}
