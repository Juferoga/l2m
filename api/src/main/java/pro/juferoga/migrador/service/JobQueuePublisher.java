package pro.juferoga.migrador.service;

import io.quarkus.redis.datasource.RedisDataSource;
import io.quarkus.redis.datasource.stream.StreamRange;
import io.quarkus.redis.datasource.stream.XAddArgs;
import io.quarkus.redis.datasource.stream.XGroupCreateArgs;
import io.quarkus.runtime.StartupEvent;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.enterprise.event.Observes;
import jakarta.inject.Inject;
import java.util.LinkedHashMap;
import java.util.Map;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.OutboxMessage;

@ApplicationScoped
public class JobQueuePublisher {

    private static final Logger LOG = Logger.getLogger(JobQueuePublisher.class);

    private final RedisDataSource redis;
    private final long maxLength;

    @Inject
    public JobQueuePublisher(RedisDataSource redis, MigradorConfig config) {
        this(redis, config.queueMaxLength());
    }

    JobQueuePublisher(RedisDataSource redis, long maxLength) {
        this.redis = redis;
        this.maxLength = maxLength;
    }

    void ensureGroup(@Observes StartupEvent event) {
        try {
            redis.stream(String.class).xgroupCreate(CacheKeys.JOB_STREAM, CacheKeys.WORKER_GROUP, "0",
                    new XGroupCreateArgs().mkstream());
        } catch (RuntimeException exception) {
            if (!String.valueOf(exception.getMessage()).contains("BUSYGROUP")) {
                LOG.warnf("No se pudo preparar el stream %s: %s", CacheKeys.JOB_STREAM, exception.getMessage());
            }
        }
    }

    public String publish(OutboxMessage message) {
        Map<String, String> fields = new LinkedHashMap<>();
        fields.put("id", message.jobId());
        if (message.project()) {
            fields.put("kind", OutboxMessage.PROJECT);
        }
        if (message.traceparent() != null) {
            fields.put("traceparent", message.traceparent());
        }
        return redis.stream(String.class).xadd(CacheKeys.JOB_STREAM, addArgs(), fields);
    }

    XAddArgs addArgs() {
        return maxLength > 0 ? new XAddArgs().maxlen(maxLength).nearlyExactTrimming() : new XAddArgs();
    }

    public boolean exists(String streamId) {
        if (streamId == null) {
            return false;
        }
        return !redis.stream(String.class).xrange(CacheKeys.JOB_STREAM, StreamRange.of(streamId, streamId), 1)
                .isEmpty();
    }
}
