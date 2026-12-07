package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.times;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.util.concurrent.atomic.AtomicReference;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.OutboxMessage;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.IdempotencyRepository;
import pro.juferoga.migrador.repository.OutboxRepository;

class OutboxPublisherTest {

    private static final Instant START = Instant.parse("2026-12-05T12:00:00.000Z");

    private final MutableClock clock = new MutableClock(START);
    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private H2Database database;
    private OutboxRepository repository;
    private JobQueuePublisher queue;
    private OutboxPublisher publisher;

    @BeforeEach
    void setUp() {
        database = H2Database.create();
        repository = new OutboxRepository(database.dataSource());
        queue = mock(JobQueuePublisher.class);
        MigradorConfig config = mock(MigradorConfig.class);
        when(config.outboxPollMs()).thenReturn(200L);
        when(config.outboxBatchSize()).thenReturn(2);
        when(config.outboxMaxBackoffMs()).thenReturn(5000L);
        when(config.outboxRetentionHours()).thenReturn(24L);
        when(config.outboxRedriveAfterMs()).thenReturn(60_000L);
        publisher = new OutboxPublisher(repository, mock(IdempotencyRepository.class), queue, config, registry, clock);
    }

    @Test
    void valkeyDownKeepsTheRowPendingAndItIsPublishedWhenValkeyReturns() {
        outbox("20261205-0000000000000001", "file", START);
        when(queue.publish(any(OutboxMessage.class)))
                .thenThrow(new IllegalStateException("Connection refused"))
                .thenThrow(new IllegalStateException("Connection refused"))
                .thenReturn("1765000000000-0");

        assertEquals(0, publisher.drain());
        assertEquals(1, publisher.failures());
        assertEquals("1", database.text("SELECT attempts FROM job_outbox"));
        assertEquals("Connection refused", database.text("SELECT last_error FROM job_outbox"));
        assertNull(database.text("SELECT sent_at FROM job_outbox"));
        assertEquals(200, publisher.pauseMs());

        assertEquals(0, publisher.drain());
        verify(queue, times(1)).publish(any(OutboxMessage.class));

        clock.advance(Duration.ofMillis(200));
        assertEquals(0, publisher.drain());
        assertEquals(2, publisher.failures());
        assertEquals(400, publisher.pauseMs());

        clock.advance(Duration.ofMillis(400));
        assertEquals(1, publisher.drain());
        assertEquals(0, publisher.failures());
        assertEquals("1765000000000-0", database.text("SELECT stream_id FROM job_outbox"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM job_outbox WHERE sent_at IS NOT NULL"));
        assertEquals(1.0, registry.counter(OutboxPublisher.PUBLISHED_METRIC).count());
        assertEquals(2.0, registry.counter(OutboxPublisher.ERRORS_METRIC, "cause", "queue").count());
    }

    @Test
    void publishesInOrderRespectingTheBatchLimitAndTheKind() {
        outbox("20261205-0000000000000001", "file", START);
        outbox("P20261205-0000000000000002", "project", START.plusMillis(1));
        outbox("20261205-0000000000000003", "file", START.plusMillis(2));
        clock.advance(Duration.ofMillis(5));
        when(queue.publish(any(OutboxMessage.class))).thenReturn("1-0", "2-0", "3-0");

        assertEquals(2, publisher.drain());
        assertEquals(1, publisher.drain());
        assertEquals(0, publisher.drain());
        verify(queue).publish(new OutboxMessage("20261205-0000000000000001", "file", null));
        verify(queue).publish(new OutboxMessage("P20261205-0000000000000002", "project", null));
        assertEquals("3-0", database.text("SELECT stream_id FROM job_outbox WHERE job_id = '20261205-0000000000000003'"));
    }

    @Test
    void backoffDoublesUpToTheCap() {
        assertEquals(200, publisher.backoffMs(1));
        assertEquals(400, publisher.backoffMs(2));
        assertEquals(3200, publisher.backoffMs(5));
        assertEquals(5000, publisher.backoffMs(6));
        assertEquals(5000, publisher.backoffMs(60));
    }

    @Test
    void housekeepingCountsPendingCleansOldRowsAndRedrivesLostMessages() {
        database.execute("INSERT INTO migration_job (id, created_at, updated_at, status, source_language, "
                + "target_language, code_sha256, source_code, metrics_json) VALUES "
                + "('20261205-00000000000000a1', NOW(), NOW(), 'queued', 'cobol', 'java', 'x', 'x', '{}'), "
                + "('20261205-00000000000000a2', NOW(), NOW(), 'queued', 'cobol', 'java', 'x', 'x', '{}'), "
                + "('20261205-00000000000000a3', NOW(), NOW(), 'done', 'cobol', 'java', 'x', 'x', '{}')");
        database.update("INSERT INTO project_job (id, created_at, updated_at, status, source_language, "
                + "target_language, project_name, archive_sha256, files_json, metrics_json, lease_until) VALUES "
                + "('P20261205-00000000000000b1', NOW(), NOW(), 'running', 'cobol', 'java', 'p', 'x', '[]', '{}', ?)",
                START.minus(Duration.ofHours(1)));
        sent("20261205-00000000000000a1", "file", START.minus(Duration.ofMinutes(5)), "lost-1");
        sent("20261205-00000000000000a2", "file", START.minus(Duration.ofMinutes(5)), "alive-1");
        sent("20261205-00000000000000a3", "file", START.minus(Duration.ofDays(2)), "old-1");
        sent("P20261205-00000000000000b1", "project", START.minus(Duration.ofMinutes(5)), "lost-2");
        outbox("20261205-00000000000000a4", "file", START);
        when(queue.exists("lost-1")).thenReturn(false);
        when(queue.exists("alive-1")).thenReturn(true);
        when(queue.exists("lost-2")).thenReturn(false);

        publisher.housekeeping();

        assertEquals(0, database.count("SELECT COUNT(*) FROM job_outbox WHERE job_id = '20261205-00000000000000a3'"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM job_outbox WHERE sent_at IS NULL "
                + "AND job_id = '20261205-00000000000000a1'"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM job_outbox WHERE sent_at IS NULL "
                + "AND job_id = 'P20261205-00000000000000b1'"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM job_outbox WHERE sent_at IS NOT NULL "
                + "AND job_id = '20261205-00000000000000a2'"));
        assertEquals(1.0, registry.counter(OutboxPublisher.CLEANED_METRIC).count());
        assertEquals(2.0, registry.counter(OutboxPublisher.REDRIVEN_METRIC).count());
        assertEquals(1.0, registry.get(OutboxPublisher.PENDING_METRIC).gauge().value());
        verify(queue, never()).exists("old-1");
    }

    private void outbox(String jobId, String kind, Instant at) {
        database.update("INSERT INTO job_outbox (job_id, kind, created_at, available_at) VALUES (?, ?, ?, ?)",
                jobId, kind, at, at);
    }

    private void sent(String jobId, String kind, Instant at, String streamId) {
        database.update("INSERT INTO job_outbox (job_id, kind, created_at, available_at, sent_at, stream_id) "
                + "VALUES (?, ?, ?, ?, ?, ?)", jobId, kind, at, at, at, streamId);
    }

    private static final class MutableClock extends Clock {

        private final AtomicReference<Instant> now;

        MutableClock(Instant start) {
            now = new AtomicReference<>(start);
        }

        void advance(Duration duration) {
            now.updateAndGet(value -> value.plus(duration));
        }

        @Override
        public ZoneId getZone() {
            return ZoneOffset.UTC;
        }

        @Override
        public Clock withZone(ZoneId zone) {
            return this;
        }

        @Override
        public Instant instant() {
            return now.get();
        }
    }
}
