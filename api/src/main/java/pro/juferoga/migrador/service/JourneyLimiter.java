package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.MeterRegistry;
import io.quarkus.redis.datasource.RedisDataSource;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.time.Clock;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.RateLimitDecision;

@ApplicationScoped
public class JourneyLimiter {

    private final RateLimiter limiter;

    @Inject
    public JourneyLimiter(MigradorConfig config, Clock clock, RedisDataSource redis, MeterRegistry registry) {
        this(new RateLimiter("journey", config.journeyRateLimitPerMinute(), config.rateLimitMaxClients(), clock, redis,
                registry));
    }

    public JourneyLimiter(RateLimiter limiter) {
        this.limiter = limiter;
    }

    public RateLimitDecision tryAcquire(String client) {
        return limiter.tryAcquire(client);
    }
}
