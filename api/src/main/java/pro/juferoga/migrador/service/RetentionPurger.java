package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.Counter;
import io.micrometer.core.instrument.MeterRegistry;
import io.quarkus.runtime.ShutdownEvent;
import io.quarkus.runtime.StartupEvent;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.enterprise.event.Observes;
import java.sql.SQLException;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.Set;
import java.util.TreeSet;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.PurgedJob;
import pro.juferoga.migrador.repository.RetentionRepository;
import pro.juferoga.migrador.repository.RetentionRepository.Table;

@ApplicationScoped
public class RetentionPurger {

    public static final String PURGED_METRIC = "migrador.retention.purged";
    public static final String ERRORS_METRIC = "migrador.retention.errors";

    private static final Logger LOG = Logger.getLogger(RetentionPurger.class);

    private final RetentionRepository repository;
    private final CacheService cache;
    private final MigradorConfig config;
    private final Clock clock;
    private final Counter purgedFiles;
    private final Counter purgedProjects;
    private final Counter errors;
    private volatile boolean running;
    private volatile Thread thread;

    public RetentionPurger(RetentionRepository repository, CacheService cache, MigradorConfig config,
            MeterRegistry registry, Clock clock) {
        this.repository = repository;
        this.cache = cache;
        this.config = config;
        this.clock = clock;
        this.purgedFiles = registry.counter(PURGED_METRIC, "kind", Table.FILES.kind());
        this.purgedProjects = registry.counter(PURGED_METRIC, "kind", Table.PROJECTS.kind());
        this.errors = registry.counter(ERRORS_METRIC);
    }

    void start(@Observes StartupEvent event) {
        if (!active()) {
            LOG.info("Retencion de jobs apagada: los jobs terminados se conservan sin limite");
            return;
        }
        LOG.infof("Retencion de jobs activa: %d dias (%d horas sin guardar), cada %d minutos",
                config.retentionDays(), config.retentionEphemeralHours(), config.retentionIntervalMinutes());
        running = true;
        thread = Thread.ofPlatform().name("migrador-retention").daemon(true).start(this::loop);
    }

    void stop(@Observes ShutdownEvent event) {
        running = false;
        Thread current = thread;
        if (current != null) {
            current.interrupt();
        }
    }

    boolean active() {
        return config.retentionEnabled() && config.retentionDays() > 0;
    }

    private void loop() {
        while (running) {
            try {
                purge();
            } catch (RuntimeException exception) {
                errors.increment();
                LOG.warnf("Retencion de jobs: %s", exception.getClass().getSimpleName());
            }
            try {
                Thread.sleep(Duration.ofMinutes(Math.max(1, config.retentionIntervalMinutes())));
            } catch (InterruptedException exception) {
                Thread.currentThread().interrupt();
                return;
            }
        }
    }

    public int purge() {
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        Instant finishedBefore = now.minus(Duration.ofDays(config.retentionDays()));
        Instant ephemeralBefore = now.minus(Duration.ofHours(Math.max(0, config.retentionEphemeralHours())));
        Set<String> owners = new TreeSet<>();
        int files = drain(Table.FILES, finishedBefore, ephemeralBefore, owners);
        int projects = drain(Table.PROJECTS, finishedBefore, ephemeralBefore, owners);
        if (!owners.isEmpty()) {
            cache.delete(CacheKeys.SUMMARY);
            owners.forEach(owner -> cache.delete(CacheKeys.summary(owner)));
        }
        if (files + projects > 0) {
            LOG.infof("Retencion de jobs: %d migraciones y %d proyectos purgados (terminados antes de %s)", files,
                    projects, finishedBefore);
        }
        return files + projects;
    }

    private int drain(Table table, Instant finishedBefore, Instant ephemeralBefore, Set<String> owners) {
        int size = Math.max(1, config.retentionBatchSize());
        Counter counter = table == Table.FILES ? purgedFiles : purgedProjects;
        int total = 0;
        for (int round = 0; round < Math.max(1, config.retentionMaxBatches()); round++) {
            RetentionRepository.Batch batch;
            try {
                batch = repository.purge(table, finishedBefore, ephemeralBefore, size);
            } catch (SQLException exception) {
                errors.increment();
                LOG.warnf("Retencion de jobs sin base de datos: %s", exception.getSQLState());
                return total;
            }
            for (PurgedJob job : batch.purged()) {
                forget(table, job);
                owners.add(job.owner());
            }
            total += batch.purged().size();
            counter.increment(batch.purged().size());
            if (batch.scanned() < size) {
                break;
            }
        }
        return total;
    }

    private void forget(Table table, PurgedJob job) {
        if (table == Table.FILES) {
            cache.delete(CacheKeys.job(job.id(), job.owner()));
            cache.delete(CacheKeys.jobAnyOwner(job.id()));
        } else {
            cache.delete(CacheKeys.project(job.id(), job.owner()));
            cache.delete(CacheKeys.projectAnyOwner(job.id()));
        }
    }
}
