package pro.juferoga.migrador.service;

import jakarta.enterprise.context.ApplicationScoped;
import java.util.List;
import pro.juferoga.migrador.model.HealthStatus;
import pro.juferoga.migrador.model.WorkerInfo;
import pro.juferoga.migrador.repository.JobRepository;

@ApplicationScoped
public class HealthService {

    private final JobRepository repository;
    private final CacheService cache;
    private final WorkerRegistry workers;

    public HealthService(JobRepository repository, CacheService cache, WorkerRegistry workers) {
        this.repository = repository;
        this.cache = cache;
        this.workers = workers;
    }

    public HealthStatus status() {
        boolean db = repository.ping();
        boolean redis = cache.ping();
        List<WorkerInfo> live = redis ? workers.liveWorkers() : List.of();
        return new HealthStatus(db && redis ? "ok" : "degraded", db, redis, live.size());
    }
}
