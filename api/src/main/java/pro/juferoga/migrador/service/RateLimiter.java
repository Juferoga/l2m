package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.MeterRegistry;
import io.quarkus.redis.datasource.RedisDataSource;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.time.Clock;
import java.util.LinkedHashMap;
import java.util.Map;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.RateLimitDecision;

@ApplicationScoped
public class RateLimiter {

    private static final Logger LOG = Logger.getLogger(RateLimiter.class);

    static final long MINUTE_MILLIS = 60_000L;

    static final long OPEN_MS = 5_000L;
    static final String KEY_PREFIX = "migrador:ratelimit:";
    static final String FALLBACK_METRIC = "migrador.ratelimit.fallback";
    static final String SCRIPT = """
            local capacity = tonumber(ARGV[1])
            local window = tonumber(ARGV[2])
            local now = tonumber(ARGV[3])
            local state = redis.call('HMGET', KEYS[1], 'tokens', 'updated')
            local tokens = tonumber(state[1])
            local updated = tonumber(state[2])
            if tokens == nil or updated == nil then
              tokens = capacity
              updated = now
            end
            if now > updated then
              tokens = math.min(capacity, tokens + (now - updated) * capacity / window)
              updated = now
            end
            local wait = 0
            if tokens >= 1 then
              tokens = tokens - 1
            else
              wait = math.ceil((1 - tokens) * window / capacity)
            end
            redis.call('HSET', KEYS[1], 'tokens', tostring(tokens), 'updated', string.format('%d', updated))
            redis.call('PEXPIRE', KEYS[1], window)
            return wait
            """;

    private final String scope;
    private final long windowMillis;
    private final int capacity;
    private final int maxClients;
    private final Clock clock;
    private final RedisDataSource redis;
    private final MeterRegistry registry;
    private final LinkedHashMap<String, Bucket> buckets;
    private volatile long openUntil;

    @Inject
    public RateLimiter(MigradorConfig config, Clock clock, RedisDataSource redis, MeterRegistry registry) {
        this("upload", config.rateLimitPerMinute(), config.rateLimitMaxClients(), clock, redis, registry);
    }

    public RateLimiter(int perMinute, int maxClients, Clock clock) {
        this("local", perMinute, maxClients, clock, null, null);
    }

    RateLimiter(String scope, int perMinute, int maxClients, Clock clock, RedisDataSource redis,
            MeterRegistry registry) {
        this(scope, perMinute, MINUTE_MILLIS, maxClients, clock, redis, registry);
    }

    RateLimiter(String scope, int perWindow, long windowMillis, int maxClients, Clock clock, RedisDataSource redis,
            MeterRegistry registry) {
        this.scope = scope;
        this.windowMillis = windowMillis;
        this.capacity = perWindow;
        this.maxClients = Math.max(1, maxClients);
        this.clock = clock;
        this.redis = redis;
        this.registry = registry;
        this.buckets = new LinkedHashMap<>(16, 0.75f, true) {
            @Override
            protected boolean removeEldestEntry(Map.Entry<String, Bucket> eldest) {
                return size() > RateLimiter.this.maxClients;
            }
        };
    }

    public RateLimitDecision tryAcquire(String client) {
        if (capacity <= 0) {
            return RateLimitDecision.allow();
        }
        long now = clock.millis();
        String key = IpAddresses.clientKey(client);
        if (redis == null) {
            return decide(local(key, now));
        }
        if (now >= openUntil) {
            try {
                return decide(shared(key, now));
            } catch (RuntimeException exception) {
                openUntil = now + OPEN_MS;
                LOG.warnf("Rate limit %s sin Valkey, se usa el cupo local: %s", scope, exception.getMessage());
            }
        }
        registry.counter(FALLBACK_METRIC, "scope", scope).increment();
        return decide(local(key, now));
    }

    private long shared(String key, long now) {
        return redis.execute("EVAL", SCRIPT, "1", KEY_PREFIX + scope + ":" + key, String.valueOf(capacity),
                String.valueOf(windowMillis), String.valueOf(now)).toLong();
    }

    private synchronized long local(String key, long now) {
        Bucket bucket = buckets.get(key);
        if (bucket == null) {
            bucket = new Bucket(capacity, now);
            buckets.put(key, bucket);
        }
        bucket.refill(now, capacity, windowMillis);
        if (bucket.tokens >= 1.0) {
            bucket.tokens -= 1.0;
            return 0;
        }
        return (long) Math.ceil((1.0 - bucket.tokens) * windowMillis / capacity);
    }

    private static RateLimitDecision decide(long waitMillis) {
        if (waitMillis <= 0) {
            return RateLimitDecision.allow();
        }
        return RateLimitDecision.reject(Math.max(1, (waitMillis + 999) / 1000));
    }

    synchronized int trackedClients() {
        return buckets.size();
    }

    synchronized boolean tracks(String client) {
        return buckets.containsKey(IpAddresses.clientKey(client));
    }

    private static final class Bucket {

        private double tokens;
        private long updatedAt;

        private Bucket(double tokens, long updatedAt) {
            this.tokens = tokens;
            this.updatedAt = updatedAt;
        }

        private void refill(long now, int capacity, long window) {
            if (now > updatedAt) {
                tokens = Math.min(capacity, tokens + (now - updatedAt) * (double) capacity / window);
                updatedAt = now;
            }
        }
    }
}
