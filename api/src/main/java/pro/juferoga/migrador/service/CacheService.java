package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.MeterRegistry;
import io.quarkus.redis.datasource.RedisDataSource;
import io.quarkus.redis.datasource.value.ValueCommands;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.util.Optional;
import java.util.function.LongSupplier;
import org.jboss.logging.Logger;

@ApplicationScoped
public class CacheService {

    private static final Logger LOG = Logger.getLogger(CacheService.class);

    static final long OPEN_MS = 5_000;

    private final RedisDataSource redis;
    private final MeterRegistry registry;
    private final LongSupplier clock;
    private volatile long openUntil;

    @Inject
    public CacheService(RedisDataSource redis, MeterRegistry registry) {
        this(redis, registry, System::currentTimeMillis);
    }

    CacheService(RedisDataSource redis, MeterRegistry registry, LongSupplier clock) {
        this.redis = redis;
        this.registry = registry;
        this.clock = clock;
    }

    public boolean open() {
        return clock.getAsLong() < openUntil;
    }

    private void trip() {
        openUntil = clock.getAsLong() + OPEN_MS;
    }

    public Optional<String> get(String cache, String key) {
        if (open()) {
            count(cache, "error");
            return Optional.empty();
        }
        try {
            String value = values().get(key);
            count(cache, value == null ? "miss" : "hit");
            return Optional.ofNullable(value);
        } catch (RuntimeException exception) {
            trip();
            LOG.warnf("Cache %s no disponible: %s", cache, exception.getMessage());
            count(cache, "error");
            return Optional.empty();
        }
    }

    public Optional<String> peek(String key) {
        if (open()) {
            return Optional.empty();
        }
        try {
            return Optional.ofNullable(values().get(key));
        } catch (RuntimeException exception) {
            trip();
            LOG.warnf("Cache no disponible al leer %s: %s", key, exception.getMessage());
            return Optional.empty();
        }
    }

    public void delete(String key) {
        if (open()) {
            return;
        }
        try {
            redis.key(String.class).del(key);
        } catch (RuntimeException exception) {
            trip();
            LOG.warnf("No se pudo borrar %s de cache: %s", key, exception.getMessage());
        }
    }

    public void put(String key, String value, long ttlSeconds) {
        if (open()) {
            return;
        }
        try {
            values().setex(key, ttlSeconds, value);
        } catch (RuntimeException exception) {
            trip();
            LOG.warnf("No se pudo guardar %s en cache: %s", key, exception.getMessage());
        }
    }

    public boolean ping() {
        try {
            redis.execute("PING");
            openUntil = 0;
            return true;
        } catch (RuntimeException exception) {
            trip();
            return false;
        }
    }

    private ValueCommands<String, String> values() {
        return redis.value(String.class);
    }

    private void count(String cache, String result) {
        registry.counter("migrador.cache.requests", "cache", cache, "result", result).increment();
    }
}
