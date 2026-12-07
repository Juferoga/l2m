package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyString;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import io.quarkus.redis.datasource.RedisDataSource;
import io.vertx.mutiny.core.Vertx;
import io.vertx.mutiny.redis.client.Command;
import io.vertx.mutiny.redis.client.Redis;
import io.vertx.mutiny.redis.client.Request;
import java.time.Duration;
import java.time.Instant;
import java.util.UUID;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.Assumptions;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.RateLimitDecision;

class RateLimiterValkeyTest {

    private final RateLimiterTest.MutableClock clock =
            new RateLimiterTest.MutableClock(Instant.parse("2026-12-04T10:00:00Z"));
    private Vertx vertx;
    private Redis client;
    private RedisDataSource redis;
    private String scope;

    @BeforeEach
    void setUp() {
        String url = System.getenv("TEST_VALKEY_URL");
        Assumptions.assumeTrue(url != null && !url.isBlank(), "TEST_VALKEY_URL no definido");
        vertx = Vertx.vertx();
        client = Redis.createClient(vertx, url);
        redis = mock(RedisDataSource.class);
        when(redis.execute(anyString(), any(String[].class))).thenAnswer(invocation -> {
            Object[] arguments = invocation.getArguments();
            Request request = Request.cmd(Command.create((String) arguments[0]));
            for (int i = 1; i < arguments.length; i++) {
                request.arg((String) arguments[i]);
            }
            return client.send(request).await().atMost(Duration.ofSeconds(5));
        });
        scope = "test-" + UUID.randomUUID();
    }

    @AfterEach
    void tearDown() {
        if (client != null) {
            client.send(Request.cmd(Command.DEL).arg(RateLimiter.KEY_PREFIX + scope + ":10.0.0.1"))
                    .await().atMost(Duration.ofSeconds(5));
            client.close();
            vertx.closeAndAwait();
        }
    }

    @Test
    void twoReplicasShareOneBucket() {
        RateLimiter first = replica();
        RateLimiter second = replica();
        for (int i = 0; i < 15; i++) {
            assertTrue(first.tryAcquire("10.0.0.1").allowed(), "first " + i);
            assertTrue(second.tryAcquire("10.0.0.1").allowed(), "second " + i);
        }
        RateLimitDecision rejected = first.tryAcquire("10.0.0.1");
        assertFalse(rejected.allowed());
        assertEquals(2, rejected.retryAfterSeconds());
        assertFalse(second.tryAcquire("10.0.0.1").allowed());

        clock.advance(Duration.ofSeconds(2));
        assertTrue(second.tryAcquire("10.0.0.1").allowed());
        assertFalse(first.tryAcquire("10.0.0.1").allowed());

        clock.advance(Duration.ofMinutes(5));
        for (int i = 0; i < 30; i++) {
            assertTrue((i % 2 == 0 ? first : second).tryAcquire("10.0.0.1").allowed(), "refill " + i);
        }
        assertFalse(first.tryAcquire("10.0.0.1").allowed());
    }

    private RateLimiter replica() {
        return new RateLimiter(scope, 30, 100, clock, redis, new SimpleMeterRegistry());
    }
}
