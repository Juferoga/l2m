package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.nio.charset.StandardCharsets;
import java.util.Optional;
import org.junit.jupiter.api.Test;

class AuditHasherTest {

    private static final String KEY = "clave-de-prueba-con-32-caracteres!";

    private final AuditHasher hasher = new AuditHasher(KEY.getBytes(StandardCharsets.UTF_8));

    @Test
    void theSameEmailAlwaysGivesTheSameShortHash() {
        String hash = hasher.subject("ana@ejemplo.test");
        assertTrue(hash.matches("^email:[0-9a-f]{12}$"), hash);
        assertEquals(hash, hasher.subject("ana@ejemplo.test"));
        assertEquals(hash, hasher.subject("  ANA@Ejemplo.test "));
        assertFalse(hash.contains("ana"));
        assertNotEquals(hash, hasher.subject("beto@ejemplo.test"));
    }

    @Test
    void anotherKeyGivesAnotherHash() {
        AuditHasher other = new AuditHasher("otra-clave-de-prueba-de-32-caracteres".getBytes(StandardCharsets.UTF_8));
        assertNotEquals(hasher.subject("ana@ejemplo.test"), other.subject("ana@ejemplo.test"));
    }

    @Test
    void anonymousStaysReadable() {
        assertEquals(Owners.ANONYMOUS, hasher.subject(Owners.ANONYMOUS));
        assertEquals(Owners.ANONYMOUS, hasher.subject(null));
    }

    @Test
    void shortKeysFailFast() {
        IllegalStateException error = assertThrows(IllegalStateException.class,
                () -> AuditHasher.key(Optional.of("corta")));
        assertTrue(error.getMessage().contains("AUDIT_HASH_KEY"));
    }

    @Test
    void configuredKeyIsUsedAsIs() {
        AuditHasher configured = new AuditHasher(AuditHasher.key(Optional.of("  " + KEY + " ")));
        assertEquals(hasher.subject("ana@ejemplo.test"), configured.subject("ana@ejemplo.test"));
    }

    @Test
    void missingKeyFallsBackToARandomKeyPerProcess() {
        byte[] first = AuditHasher.key(Optional.empty());
        byte[] second = AuditHasher.key(Optional.of("   "));
        assertEquals(AuditHasher.MIN_KEY_LENGTH, first.length);
        assertNotEquals(new AuditHasher(first).subject("ana@ejemplo.test"),
                new AuditHasher(second).subject("ana@ejemplo.test"));
    }
}
