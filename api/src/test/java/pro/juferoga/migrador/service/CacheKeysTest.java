package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNotEquals;

import org.junit.jupiter.api.Test;

class CacheKeysTest {

    private static final String CODE = "IF A > 0\n   DISPLAY A.";

    @Test
    void resultKeyHashesEngineVersionLanguagesAndCodeWithPipes() {
        assertEquals("migrador:result:4cdd1da81349b50c6a67bf0ee3d5cd899afb820a266205bfc71a8ac4e88a7b57",
                CacheKeys.result("2.0.0", "cobol", "java", CODE, "logger"));
    }

    @Test
    void resultKeyChangesWithEngineVersionAndTarget() {
        String base = CacheKeys.result("2.0.0", "cobol", "java", CODE, "logger");
        assertNotEquals(base, CacheKeys.result("2.0.1", "cobol", "java", CODE, "logger"));
        assertNotEquals(base, CacheKeys.result("2.0.0", "cobol", "go", CODE, "logger"));
    }

    @Test
    void loggerKeepsTheKeyAndStdoutAppendsItsSuffix() {
        assertEquals(Hashing.sha256Hex("2.0.0|cobol|java|" + CODE),
                CacheKeys.resultHash("2.0.0", "cobol", "java", CODE, "logger"));
        assertEquals(Hashing.sha256Hex("2.0.0|cobol|java|" + CODE + "|stdout"),
                CacheKeys.resultHash("2.0.0", "cobol", "java", CODE, "stdout"));
        assertNotEquals(CacheKeys.result("2.0.0", "cobol", "java", CODE, "logger"),
                CacheKeys.result("2.0.0", "cobol", "java", CODE, "stdout"));
    }

    @Test
    void projectKeyAppendsStdoutAfterFilesJson() {
        assertEquals(Hashing.sha256Hex("3.0.0|cobol|go|demo|[]"),
                CacheKeys.projectResultHash("3.0.0", "cobol", "go", "demo", "[]", "logger"));
        assertEquals(Hashing.sha256Hex("3.0.0|cobol|go|demo|[]|stdout"),
                CacheKeys.projectResultHash("3.0.0", "cobol", "go", "demo", "[]", "stdout"));
    }

    @Test
    void displayKeysMatchTheWorkerByteForByte() {
        assertEquals("6f9d78e0b80fecb5186cad2031a2373eeb48b1be5903718c24db0f8f2437a14e",
                CacheKeys.resultHash("3.2.0", "cobol", "java", "DISPLAY \"A\"", "logger"));
        assertEquals("e315d1fae20f1510d02a8a0cf82731c1f97132bd6968381618f25bef3846a616",
                CacheKeys.resultHash("3.2.0", "cobol", "java", "DISPLAY \"A\"", "stdout"));
        assertEquals("6c7c93c970b87523b9d5d6823736ef8034e3b0503293d666e35f8d51548cd79c",
                CacheKeys.projectResultHash("3.2.0", "cobol", "java", "demo", "[]", "logger"));
        assertEquals("f456771afdb0cf0ab6473d7e86f34d3b29a8a9bd108bb340b5bfdd6171ef2dab",
                CacheKeys.projectResultHash("3.2.0", "cobol", "java", "demo", "[]", "stdout"));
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
