package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.time.Instant;
import org.junit.jupiter.api.Test;

class JobIdGeneratorTest {

    @Test
    void usesUtcDayAndSixteenHexChars() {
        JobIdGenerator generator = new JobIdGenerator();
        Instant instant = Instant.parse("2026-12-04T23:59:59Z");
        String id = generator.next(instant);
        assertTrue(id.matches("^20261204-[0-9a-f]{16}$"), id);
        assertTrue(id.matches(JobIdGenerator.JOB_ID_PATTERN), id);
        assertTrue(("P" + id).matches(JobIdGenerator.PROJECT_ID_PATTERN), id);
        assertTrue("20261204-1a2b3c4d".matches(JobIdGenerator.JOB_ID_PATTERN));
        assertTrue("P20261204-1a2b3c4d".matches(JobIdGenerator.PROJECT_ID_PATTERN));
        assertFalse("20261204-1a2b3c4d5".matches(JobIdGenerator.JOB_ID_PATTERN));
        assertFalse("20261204-1A2B3C4D1A2B3C4D".matches(JobIdGenerator.JOB_ID_PATTERN));
        assertNotEquals(id, generator.next(instant));
    }
}
