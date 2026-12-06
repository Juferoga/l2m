package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.Counter;
import io.micrometer.core.instrument.MeterRegistry;
import io.quarkus.runtime.ShutdownEvent;
import io.quarkus.runtime.StartupEvent;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.enterprise.event.Observes;
import java.sql.Connection;
import java.sql.SQLException;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.concurrent.Semaphore;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicLong;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.OutboxCandidate;
import pro.juferoga.migrador.model.OutboxRow;
import pro.juferoga.migrador.repository.IdempotencyRepository;
import pro.juferoga.migrador.repository.OutboxRepository;

@ApplicationScoped
public class OutboxPublisher {

    public static final String PENDING_METRIC = "migrador.outbox.pending";
    public static final String OLDEST_METRIC = "migrador.outbox.oldest.seconds";
    public static final String PUBLISHED_METRIC = "migrador.outbox.published";
    public static final String ERRORS_METRIC = "migrador.outbox.errors";
    public static final String CLEANED_METRIC = "migrador.outbox.cleaned";
    public static final String REDRIVEN_METRIC = "migrador.outbox.redriven";
    public static final String IDEMPOTENCY_EXPIRED_METRIC = "migrador.idempotency.expired";

    private static final Logger LOG = Logger.getLogger(OutboxPublisher.class);
    private static final int CLEANUP_BATCH = 1000;
    private static final int REDRIVE_BATCH = 100;

    private final OutboxRepository repository;
    private final IdempotencyRepository keys;
    private final JobQueuePublisher queue;
    private final MigradorConfig config;
    private final Clock clock;
    private final Semaphore wake = new Semaphore(0);
    private final AtomicLong pending = new AtomicLong();
    private final AtomicLong oldestSeconds = new AtomicLong();
    private final Counter published;
    private final Counter publishErrors;
    private final Counter dbErrors;
    private final Counter cleaned;
    private final Counter redriven;
    private final Counter expiredKeys;
    private volatile boolean running;
    private volatile Thread thread;
    private int failures;
    private Instant lastHousekeeping = Instant.EPOCH;

    public OutboxPublisher(OutboxRepository repository, IdempotencyRepository keys, JobQueuePublisher queue,
            MigradorConfig config, MeterRegistry registry, Clock clock) {
        this.repository = repository;
        this.keys = keys;
        this.queue = queue;
        this.config = config;
        this.clock = clock;
        registry.gauge(PENDING_METRIC, pending);
        registry.gauge(OLDEST_METRIC, oldestSeconds);
        this.published = registry.counter(PUBLISHED_METRIC);
        this.publishErrors = registry.counter(ERRORS_METRIC, "cause", "queue");
        this.dbErrors = registry.counter(ERRORS_METRIC, "cause", "db");
        this.cleaned = registry.counter(CLEANED_METRIC);
        this.redriven = registry.counter(REDRIVEN_METRIC);
        this.expiredKeys = registry.counter(IDEMPOTENCY_EXPIRED_METRIC);
    }

    void start(@Observes StartupEvent event) {
        if (!config.outboxEnabled()) {
            return;
        }
        running = true;
        thread = Thread.ofPlatform().name("migrador-outbox").daemon(true).start(this::loop);
    }

    void stop(@Observes ShutdownEvent event) {
        running = false;
        Thread current = thread;
        if (current != null) {
            current.interrupt();
        }
    }

    public void wake() {
        if (wake.availablePermits() == 0) {
            wake.release();
        }
    }

    public long pendingGauge() {
        return pending.get();
    }

    private void loop() {
        while (running) {
            int sent = 0;
            try {
                sent = drain();
                housekeepingIfDue();
            } catch (RuntimeException exception) {
                LOG.warnf("Publicador del outbox: %s", exception.getMessage());
            }
            if (sent >= config.outboxBatchSize() && failures == 0) {
                continue;
            }
            try {
                wake.tryAcquire(pauseMs(), TimeUnit.MILLISECONDS);
                wake.drainPermits();
            } catch (InterruptedException exception) {
                Thread.currentThread().interrupt();
                return;
            }
        }
    }

    long pauseMs() {
        if (failures == 0) {
            return config.outboxPollMs();
        }
        return backoffMs(failures);
    }

    long backoffMs(int attempt) {
        long base = Math.max(1, config.outboxPollMs());
        int shift = Math.min(Math.max(attempt - 1, 0), 20);
        return Math.min(base << shift, config.outboxMaxBackoffMs());
    }

    int failures() {
        return failures;
    }

    public int drain() {
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        int sent = 0;
        try (Connection connection = repository.connection()) {
            connection.setTransactionIsolation(Connection.TRANSACTION_READ_COMMITTED);
            connection.setAutoCommit(false);
            try {
                List<OutboxRow> rows = repository.lockPending(connection, now, config.outboxBatchSize());
                for (OutboxRow row : rows) {
                    String streamId;
                    try {
                        streamId = queue.publish(row.message());
                    } catch (RuntimeException exception) {
                        int attempt = row.attempts() + 1;
                        repository.markRetry(connection, row.id(), now.plusMillis(backoffMs(attempt)),
                                String.valueOf(exception.getMessage()));
                        publishErrors.increment();
                        failures++;
                        published.increment(sent);
                        LOG.warnf("No se pudo publicar %s (intento %d): %s", row.message().jobId(), attempt,
                                exception.getMessage());
                        connection.commit();
                        return sent;
                    }
                    repository.markSent(connection, row.id(), streamId, now);
                    sent++;
                }
                connection.commit();
            } catch (SQLException exception) {
                connection.rollback();
                throw exception;
            }
        } catch (SQLException exception) {
            dbErrors.increment();
            failures++;
            LOG.warnf("Outbox sin base de datos: %s", exception.getMessage());
            return 0;
        }
        published.increment(sent);
        if (sent > 0) {
            failures = 0;
        }
        return sent;
    }

    private void housekeepingIfDue() {
        Instant now = clock.instant();
        if (Duration.between(lastHousekeeping, now).toMillis() < config.outboxHousekeepingMs()) {
            return;
        }
        lastHousekeeping = now;
        housekeeping();
    }

    public void housekeeping() {
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        try {
            pending.set(repository.pending());
            oldestSeconds.set(repository.oldestPending()
                    .map(oldest -> Math.max(0, Duration.between(oldest, now).toSeconds())).orElse(0L));
            int removed = repository.cleanup(now.minus(Duration.ofHours(config.outboxRetentionHours())),
                    CLEANUP_BATCH);
            cleaned.increment(removed);
            expiredKeys.increment(keys.cleanup(now, CLEANUP_BATCH));
            redrive(now);
        } catch (SQLException exception) {
            dbErrors.increment();
            LOG.warnf("Mantenimiento del outbox fallido: %s", exception.getMessage());
        } catch (RuntimeException exception) {
            publishErrors.increment();
            LOG.warnf("Mantenimiento del outbox sin cola: %s", exception.getMessage());
        }
    }

    int redrive(Instant now) throws SQLException {
        Instant cutoff = now.minusMillis(config.outboxRedriveAfterMs());
        int count = 0;
        for (OutboxCandidate candidate : repository.stale(cutoff, now, REDRIVE_BATCH)) {
            if (queue.exists(candidate.streamId())) {
                continue;
            }
            if (repository.requeue(candidate.id(), cutoff, now)) {
                count++;
                LOG.infof("Job %s sin mensaje en la cola; se vuelve a publicar", candidate.jobId());
            }
        }
        if (count > 0) {
            redriven.increment(count);
            wake();
        }
        return count;
    }
}
