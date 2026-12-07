package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.anyString;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneOffset;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.RetentionRepository;

class RetentionPurgerTest {

    private static final Instant NOW = Instant.parse("2026-12-06T12:00:00.000Z");
    private static final Instant OLD = NOW.minus(Duration.ofDays(31));
    private static final Instant RECENT = NOW.minus(Duration.ofDays(29));
    private static final String OWNER = "ana@ejemplo.test";

    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private final MigradorConfig config = mock(MigradorConfig.class);
    private final CacheService cache = mock(CacheService.class);
    private H2Database database;
    private RetentionPurger purger;

    @BeforeEach
    void setUp() {
        database = H2Database.create();
        when(config.retentionEnabled()).thenReturn(true);
        when(config.retentionDays()).thenReturn(30);
        when(config.retentionEphemeralHours()).thenReturn(24);
        when(config.retentionBatchSize()).thenReturn(500);
        when(config.retentionMaxBatches()).thenReturn(20);
        purger = new RetentionPurger(new RetentionRepository(database.dataSource()), cache, config, registry,
                Clock.fixed(NOW, ZoneOffset.UTC));
    }

    @Test
    void purgesFinishedJobsPastRetentionWithEverythingTheyOwn() {
        job("old-done", "done", OLD, true);
        job("old-failed", "failed", OLD, true);
        job("old-running", "running", null, true);
        job("old-queued", "queued", null, true);
        job("recent-done", "done", RECENT, true);
        database.update("UPDATE migration_job SET created_at = ? WHERE id IN ('old-running', 'old-queued')", OLD);
        database.update("INSERT INTO app_user (email, role, created_at, updated_at) VALUES (?, 'migrador', ?, ?)",
                OWNER, OLD, OLD);

        assertEquals(2, purger.purge());

        assertEquals(3, database.count("SELECT COUNT(*) FROM migration_job"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM migration_job WHERE id = 'old-done' "
                + "OR id = 'old-failed'"));
        assertEquals(3, database.count("SELECT COUNT(*) FROM migration_event"));
        assertEquals(3, database.count("SELECT COUNT(*) FROM job_outbox"));
        assertEquals(3, database.count("SELECT COUNT(*) FROM idempotency_key"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM app_user"));
        assertEquals(2.0, registry.counter(RetentionPurger.PURGED_METRIC, "kind", "file").count());
        verify(cache).delete(CacheKeys.job("old-done", OWNER));
        verify(cache).delete(CacheKeys.jobAnyOwner("old-failed"));
        verify(cache).delete(CacheKeys.SUMMARY);
        verify(cache).delete(CacheKeys.summary(OWNER));
        verify(cache, never()).delete(CacheKeys.jobAnyOwner("recent-done"));
        assertEquals(0, purger.purge());
    }

    @Test
    void jobsMarkedNotToKeepGoAfterTheShortWindow() {
        job("efimero-viejo", "done", NOW.minus(Duration.ofHours(25)), false);
        job("efimero-nuevo", "done", NOW.minus(Duration.ofHours(1)), false);
        job("guardado", "done", NOW.minus(Duration.ofHours(25)), true);
        job("efimero-en-cola", "queued", null, false);

        assertEquals(1, purger.purge());

        assertEquals(0, database.count("SELECT COUNT(*) FROM migration_job WHERE id = 'efimero-viejo'"));
        assertEquals(3, database.count("SELECT COUNT(*) FROM migration_job"));
    }

    @Test
    void purgesProjectsAndTheirCachedDetail() {
        project("p-viejo", "failed", OLD, true);
        project("p-nuevo", "done", RECENT, true);
        project("p-corriendo", "running", null, true);

        assertEquals(1, purger.purge());

        assertEquals(2, database.count("SELECT COUNT(*) FROM project_job"));
        assertEquals(2, database.count("SELECT COUNT(*) FROM migration_event"));
        assertEquals(1.0, registry.counter(RetentionPurger.PURGED_METRIC, "kind", "project").count());
        verify(cache).delete(CacheKeys.project("p-viejo", OWNER));
        verify(cache).delete(CacheKeys.projectAnyOwner("p-viejo"));
    }

    @Test
    void worksInBoundedBatchesPerRun() {
        when(config.retentionBatchSize()).thenReturn(2);
        when(config.retentionMaxBatches()).thenReturn(2);
        for (int index = 0; index < 5; index++) {
            job("viejo-" + index, "done", OLD.minusSeconds(index), true);
        }

        assertEquals(4, purger.purge());
        assertEquals(1, purger.purge());
        assertEquals(0, database.count("SELECT COUNT(*) FROM migration_job"));
    }

    @Test
    void canBeTurnedOff() {
        assertTrue(purger.active());
        when(config.retentionDays()).thenReturn(0);
        assertFalse(purger.active());
        when(config.retentionDays()).thenReturn(30);
        when(config.retentionEnabled()).thenReturn(false);
        assertFalse(purger.active());
    }

    @Test
    void aDatabaseErrorRollsBackTheBatchAndIsCounted() {
        job("old-done", "done", OLD, true);
        database.execute("DROP TABLE migration_event");

        assertEquals(0, purger.purge());

        assertEquals(1, database.count("SELECT COUNT(*) FROM migration_job"));
        assertEquals(1.0, registry.counter(RetentionPurger.ERRORS_METRIC).count());
        verify(cache, never()).delete(anyString());
    }

    private void job(String id, String status, Instant finishedAt, boolean retain) {
        Instant created = finishedAt == null ? NOW : finishedAt;
        database.update("INSERT INTO migration_job (id, created_at, updated_at, finished_at, status, "
                + "source_language, target_language, code_sha256, source_code, metrics_json, owner, retain) "
                + "VALUES (?, ?, ?, ?, ?, 'cobol', 'java', 'sha', 'DISPLAY A.', '{}', ?, ?)",
                id, created, created, finishedAt, status, OWNER, retain);
        dependents(id, created);
    }

    private void project(String id, String status, Instant finishedAt, boolean retain) {
        Instant created = finishedAt == null ? NOW : finishedAt;
        database.update("INSERT INTO project_job (id, created_at, updated_at, finished_at, status, "
                + "source_language, target_language, project_name, archive_sha256, files_json, metrics_json, owner, "
                + "retain) VALUES (?, ?, ?, ?, ?, 'cobol', 'java', 'demo', 'sha', '[]', '{}', ?, ?)",
                id, created, created, finishedAt, status, OWNER, retain);
        dependents(id, created);
    }

    private void dependents(String id, Instant at) {
        database.update("INSERT INTO migration_event (job_id, ts, level, message) VALUES (?, ?, 'info', 'x')", id, at);
        database.update("INSERT INTO job_outbox (job_id, kind, created_at, available_at, sent_at) "
                + "VALUES (?, 'file', ?, ?, ?)", id, at, at, at);
        database.update("INSERT INTO idempotency_key (owner, idem_key, request_sha256, job_id, kind, created_at, "
                + "expires_at) VALUES (?, ?, 'sha', ?, 'file', ?, ?)", OWNER, "k-" + id, id, at, at);
    }
}
