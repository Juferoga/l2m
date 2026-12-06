package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;

import org.junit.jupiter.api.Test;

class CacheKeysTest {

    private static final String CODE = "IF A > 0\n   DISPLAY A.";

    @Test
    void resultKeyHashesEngineVersionLanguagesAndCodeWithPipes() {
        assertEquals("migrador:result:4cdd1da81349b50c6a67bf0ee3d5cd899afb820a266205bfc71a8ac4e88a7b57",
                CacheKeys.result("2.0.0", "cobol", "java", CODE));
    }

    @Test
    void resultKeyChangesWithEngineVersionAndTarget() {
        String base = CacheKeys.result("2.0.0", "cobol", "java", CODE);
        assertNotEquals(base, CacheKeys.result("2.0.1", "cobol", "java", CODE));
        assertNotEquals(base, CacheKeys.result("2.0.0", "cobol", "go", CODE));
    }

    @Test
    void codeHashIsPlainSha256OfCode() {
        assertEquals("2f6a6a5cf26a337b22873a2d3b88d20613db03a27f063c479aafb955b30a9b31", Hashing.sha256Hex(CODE));
    }

    @Test
    void fixedKeysFollowContract() {
        assertEquals("migrador:api:job:20261204-1a2b3c4d:" + Owners.tag("anonymous"),
                CacheKeys.job("20261204-1a2b3c4d", "anonymous"));
        assertNotEquals(CacheKeys.job("20261204-1a2b3c4d", "ana"), CacheKeys.job("20261204-1a2b3c4d", "luis"));
        assertNotEquals(CacheKeys.project("P20261204-1a2b3c4d", "ana"),
                CacheKeys.project("P20261204-1a2b3c4d", "luis"));
        assertNotEquals(CacheKeys.summary("ana"), CacheKeys.summary("luis"));
        assertEquals("migrador:engine:version", CacheKeys.ENGINE_VERSION);
        assertEquals("migrador:catalog", CacheKeys.CATALOG);
        assertEquals("migrador:samples", CacheKeys.SAMPLES);
        assertEquals("migrador:api:summary", CacheKeys.SUMMARY);
    }
}
