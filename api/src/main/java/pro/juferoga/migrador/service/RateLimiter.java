package pro.juferoga.migrador.service;

import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.time.Clock;
import java.util.LinkedHashMap;
import java.util.Map;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.RateLimitDecision;

@ApplicationScoped
public class RateLimiter {

    private static final long WINDOW_MILLIS = 60_000L;

    private final int capacity;
    private final int maxClients;
    private final Clock clock;
    private final LinkedHashMap<String, Bucket> buckets;

    @Inject
    public RateLimiter(MigradorConfig config, Clock clock) {
        this(config.rateLimitPerMinute(), config.rateLimitMaxClients(), clock);
    }

    public RateLimiter(int perMinute, int maxClients, Clock clock) {
        this.capacity = perMinute;
        this.maxClients = Math.max(1, maxClients);
        this.clock = clock;
        this.buckets = new LinkedHashMap<>(16, 0.75f, true) {
            @Override
            protected boolean removeEldestEntry(Map.Entry<String, Bucket> eldest) {
                return size() > RateLimiter.this.maxClients;
            }
        };
    }

    public synchronized RateLimitDecision tryAcquire(String client) {
        if (capacity <= 0) {
            return RateLimitDecision.allow();
        }
        long now = clock.millis();
        String key = IpAddresses.clientKey(client);
        Bucket bucket = buckets.get(key);
        if (bucket == null) {
            bucket = new Bucket(capacity, now);
            buckets.put(key, bucket);
        }
        bucket.refill(now, capacity);
        if (bucket.tokens >= 1.0) {
            bucket.tokens -= 1.0;
            return RateLimitDecision.allow();
        }
        double missing = 1.0 - bucket.tokens;
        long waitMillis = (long) Math.ceil(missing * WINDOW_MILLIS / capacity);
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

        private void refill(long now, int capacity) {
            if (now > updatedAt) {
                tokens = Math.min(capacity, tokens + (now - updatedAt) * (double) capacity / WINDOW_MILLIS);
                updatedAt = now;
            }
        }
    }
}
