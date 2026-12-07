package pro.juferoga.migrador.service;

import io.quarkus.runtime.Startup;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.nio.charset.StandardCharsets;
import java.security.GeneralSecurityException;
import java.security.SecureRandom;
import java.util.HexFormat;
import java.util.Optional;
import javax.crypto.Mac;
import javax.crypto.spec.SecretKeySpec;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;

@Startup
@ApplicationScoped
public class AuditHasher {

    public static final String PREFIX = "email:";
    public static final int MIN_KEY_LENGTH = 32;
    public static final int HEX_LENGTH = 12;

    private static final Logger LOG = Logger.getLogger(AuditHasher.class);
    private static final String ALGORITHM = "HmacSHA256";

    private final SecretKeySpec key;

    @Inject
    public AuditHasher(MigradorConfig config) {
        this(key(config.auditHashKey()));
    }

    public AuditHasher(byte[] key) {
        this.key = new SecretKeySpec(key, ALGORITHM);
    }

    public static AuditHasher random() {
        return new AuditHasher(randomKey());
    }

    static byte[] key(Optional<String> configured) {
        String value = configured.map(String::strip).filter(text -> !text.isEmpty()).orElse(null);
        if (value == null) {
            LOG.warn("AUDIT_HASH_KEY no esta definida: la auditoria usa una clave aleatoria de este proceso y "
                    + "los hashes de correo no se pueden correlacionar entre reinicios");
            return randomKey();
        }
        if (value.length() < MIN_KEY_LENGTH) {
            throw new IllegalStateException("AUDIT_HASH_KEY debe tener al menos " + MIN_KEY_LENGTH + " caracteres");
        }
        return value.getBytes(StandardCharsets.UTF_8);
    }

    private static final SecureRandom RANDOM = new SecureRandom();

    static byte[] randomKey() {
        byte[] bytes = new byte[MIN_KEY_LENGTH];
        RANDOM.nextBytes(bytes);
        return bytes;
    }

    public String subject(String value) {
        if (value == null || Owners.ANONYMOUS.equals(value)) {
            return Owners.ANONYMOUS;
        }
        return PREFIX + HexFormat.of().formatHex(mac(UserDirectory.normalize(value))).substring(0, HEX_LENGTH);
    }

    private byte[] mac(String value) {
        try {
            Mac mac = Mac.getInstance(ALGORITHM);
            mac.init(key);
            return mac.doFinal(value.getBytes(StandardCharsets.UTF_8));
        } catch (GeneralSecurityException exception) {
            throw new IllegalStateException(exception);
        }
    }
}
