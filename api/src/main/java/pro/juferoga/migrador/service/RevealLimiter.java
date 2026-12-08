package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.MeterRegistry;
import io.quarkus.redis.datasource.RedisDataSource;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.time.Clock;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.RateLimitDecision;

@ApplicationScoped
public class RevealLimiter {

    static final long HOUR_MILLIS = 3_600_000L;

    private final RateLimiter limiter;

    @Inject
    public RevealLimiter(MigradorConfig config, Clock clock, RedisDataSource redis, MeterRegistry registry) {
        this(new RateLimiter("reveal", config.revealRateLimitPerHour(), HOUR_MILLIS, config.rateLimitMaxClients(),
                clock, redis, registry));
    }

    public RevealLimiter(RateLimiter limiter) {
        this.limiter = limiter;
    }

    public RateLimitDecision tryAcquire(String client) {
        return limiter.tryAcquire(client);
    }
}
