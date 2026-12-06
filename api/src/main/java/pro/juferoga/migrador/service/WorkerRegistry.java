package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.ObjectMapper;
import io.quarkus.redis.datasource.RedisDataSource;
import io.quarkus.redis.datasource.sortedset.ScoreRange;
import io.quarkus.redis.datasource.sortedset.SortedSetCommands;
import jakarta.enterprise.context.ApplicationScoped;
import java.time.Clock;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.model.WorkerInfo;

@ApplicationScoped
public class WorkerRegistry {

    private static final Logger LOG = Logger.getLogger(WorkerRegistry.class);

    static final long WINDOW_MS = 120_000;

    private final RedisDataSource redis;
    private final ObjectMapper mapper;
    private final Clock clock;

    public WorkerRegistry(RedisDataSource redis, ObjectMapper mapper, Clock clock) {
        this.redis = redis;
        this.mapper = mapper;
        this.clock = clock;
    }

    public List<WorkerInfo> liveWorkers() {
        try {
            double cutoff = clock.millis() - WINDOW_MS;
            SortedSetCommands<String, String> index = redis.sortedSet(String.class);
            index.zremrangebyscore(CacheKeys.WORKERS_INDEX,
                    new ScoreRange<>(Double.NEGATIVE_INFINITY, true, cutoff, false));
            List<String> ids = index.zrangebyscore(CacheKeys.WORKERS_INDEX,
                    new ScoreRange<>(cutoff, true, Double.POSITIVE_INFINITY, true));
            if (ids.isEmpty()) {
                return List.of();
            }
            String[] keys = ids.stream().map(CacheKeys::worker).toArray(String[]::new);
            Map<String, String> values = redis.value(String.class).mget(keys);
            List<WorkerInfo> workers = new ArrayList<>();
            for (String key : keys) {
                String json = values.get(key);
                if (json != null) {
                    workers.add(mapper.readValue(json, WorkerInfo.class));
                }
            }
            return workers;
        } catch (Exception exception) {
            LOG.warnf("No se pudo leer los workers: %s", exception.getMessage());
            return List.of();
        }
    }
}
