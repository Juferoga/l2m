package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.times;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import io.quarkus.redis.datasource.RedisDataSource;
import io.vertx.mutiny.redis.client.Response;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneId;
import java.time.ZoneOffset;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.RateLimitDecision;

class RateLimiterTest {

    private final MutableClock clock = new MutableClock(Instant.parse("2026-12-04T10:00:00Z"));

    @Test
    void allowsBurstUpToLimitThenRejectsWithRetryAfter() {
        RateLimiter limiter = new RateLimiter(30, 100, clock);
        for (int i = 0; i < 30; i++) {
            assertTrue(limiter.tryAcquire("10.0.0.1").allowed(), "request " + i);
        }
        RateLimitDecision rejected = limiter.tryAcquire("10.0.0.1");
        assertFalse(rejected.allowed());
        assertEquals(2, rejected.retryAfterSeconds());
    }

    @Test
    void scopedLimitersUseTheirOwnWindow() {
        MigradorConfig config = mock(MigradorConfig.class);
        when(config.revealRateLimitPerHour()).thenReturn(2);
        when(config.journeyRateLimitPerMinute()).thenReturn(1);
        when(config.rateLimitMaxClients()).thenReturn(10);
        RevealLimiter reveals = new RevealLimiter(config, clock, null, new SimpleMeterRegistry());
        assertTrue(reveals.tryAcquire("owner:a").allowed());
        assertTrue(reveals.tryAcquire("owner:a").allowed());
        assertEquals(1800, reveals.tryAcquire("owner:a").retryAfterSeconds());
        JourneyLimiter journeys = new JourneyLimiter(config, clock, null, new SimpleMeterRegistry());
        assertTrue(journeys.tryAcquire("owner:a").allowed());
        assertEquals(60, journeys.tryAcquire("owner:a").retryAfterSeconds());
    }

    @Test
    void refillsOverTime() {
        RateLimiter limiter = new RateLimiter(30, 100, clock);
        for (int i = 0; i < 30; i++) {
            limiter.tryAcquire("10.0.0.1");
        }
        assertFalse(limiter.tryAcquire("10.0.0.1").allowed());
        clock.advance(Duration.ofSeconds(2));
        assertTrue(limiter.tryAcquire("10.0.0.1").allowed());
        assertFalse(limiter.tryAcquire("10.0.0.1").allowed());
        clock.advance(Duration.ofMinutes(5));
        for (int i = 0; i < 30; i++) {
            assertTrue(limiter.tryAcquire("10.0.0.1").allowed());
        }
    }

    @Test
    void clientsAreIndependent() {
        RateLimiter limiter = new RateLimiter(1, 100, clock);
        assertTrue(limiter.tryAcquire("a").allowed());
        assertFalse(limiter.tryAcquire("a").allowed());
        assertTrue(limiter.tryAcquire("b").allowed());
    }

    @Test
    void zeroDisablesLimit() {
        RateLimiter limiter = new RateLimiter(0, 100, clock);
        for (int i = 0; i < 1000; i++) {
            assertTrue(limiter.tryAcquire("a").allowed());
        }
    }

    @Test
    void trackedClientsAreBounded() {
        RateLimiter limiter = new RateLimiter(5, 10, clock);
        for (int i = 0; i < 100; i++) {
            limiter.tryAcquire("client-" + i);
            clock.advance(Duration.ofMinutes(1));
        }
        assertTrue(limiter.trackedClients() <= 10, String.valueOf(limiter.trackedClients()));
    }

    @Test
    void fullTableEvictsTheLeastRecentlyUsedClientInsteadOfClearing() {
        RateLimiter limiter = new RateLimiter(1, 3, clock);
        assertTrue(limiter.tryAcquire("10.0.0.1").allowed());
        assertTrue(limiter.tryAcquire("10.0.0.2").allowed());
        assertTrue(limiter.tryAcquire("10.0.0.3").allowed());
        assertFalse(limiter.tryAcquire("10.0.0.1").allowed());
        assertTrue(limiter.tryAcquire("10.0.0.4").allowed());
        assertEquals(3, limiter.trackedClients());
        assertFalse(limiter.tracks("10.0.0.2"));
        assertTrue(limiter.tracks("10.0.0.1"));
        assertFalse(limiter.tryAcquire("10.0.0.1").allowed());
        for (int i = 0; i < 50; i++) {
            limiter.tryAcquire("198.51.100." + i);
            assertFalse(limiter.tryAcquire("198.51.100." + i).allowed());
        }
        assertEquals(3, limiter.trackedClients());
    }

    @Test
    void ipv6AddressesAreGroupedBySlash64() {
        RateLimiter limiter = new RateLimiter(1, 100, clock);
        assertTrue(limiter.tryAcquire("2001:db8:aa:bb::1").allowed());
        assertFalse(limiter.tryAcquire("2001:db8:aa:bb:1234:5678:9abc:def0").allowed());
        assertFalse(limiter.tryAcquire("[2001:db8:aa:bb::2]").allowed());
        assertTrue(limiter.tryAcquire("2001:db8:aa:bc::1").allowed());
        assertTrue(limiter.tryAcquire("::ffff:192.0.2.1").allowed());
        assertFalse(limiter.tryAcquire("192.0.2.1").allowed());
        assertEquals("v6:20010db800aa00bb/64", IpAddresses.clientKey("2001:db8:aa:bb::1"));
        assertEquals("unknown", IpAddresses.clientKey(null));
        assertEquals("nombre.invalido", IpAddresses.clientKey("nombre.invalido"));
    }

    @Test
    void sharedBucketDecidesInValkeyWithTheSameRetryAfter() {
        RedisDataSource redis = mock(RedisDataSource.class);
        Response allowed = reply(0);
        Response rejected = reply(1_500);
        when(redis.execute(eq("EVAL"), any(String[].class))).thenReturn(allowed, rejected);
        SimpleMeterRegistry registry = new SimpleMeterRegistry();
        RateLimiter limiter = new RateLimiter("upload", 30, 100, clock, redis, registry);

        assertTrue(limiter.tryAcquire("10.0.0.1").allowed());
        RateLimitDecision decision = limiter.tryAcquire("10.0.0.1");
        assertFalse(decision.allowed());
        assertEquals(2, decision.retryAfterSeconds());
        verify(redis, times(2)).execute("EVAL", RateLimiter.SCRIPT, "1", RateLimiter.KEY_PREFIX + "upload:10.0.0.1",
                "30", "60000", String.valueOf(clock.millis()));
        assertEquals(0, limiter.trackedClients());
        assertEquals(0.0, registry.counter(RateLimiter.FALLBACK_METRIC, "scope", "upload").count());
    }

    @Test
    void valkeyDownFailsOpenToTheLocalBucketAndRetriesAfterTheBreaker() {
        RedisDataSource redis = mock(RedisDataSource.class);
        Response allowed = reply(0);
        when(redis.execute(eq("EVAL"), any(String[].class)))
                .thenThrow(new IllegalStateException("timeout"))
                .thenReturn(allowed);
        SimpleMeterRegistry registry = new SimpleMeterRegistry();
        RateLimiter limiter = new RateLimiter("telemetry", 2, 100, clock, redis, registry);

        assertTrue(limiter.tryAcquire("10.0.0.1").allowed());
        assertTrue(limiter.tryAcquire("10.0.0.1").allowed());
        RateLimitDecision local = limiter.tryAcquire("10.0.0.1");
        assertFalse(local.allowed());
        assertEquals(30, local.retryAfterSeconds());
        verify(redis, times(1)).execute(eq("EVAL"), any(String[].class));
        assertEquals(3.0, registry.counter(RateLimiter.FALLBACK_METRIC, "scope", "telemetry").count());

        clock.advance(Duration.ofMillis(RateLimiter.OPEN_MS));
        assertTrue(limiter.tryAcquire("10.0.0.1").allowed());
        verify(redis, times(2)).execute(eq("EVAL"), any(String[].class));
        assertEquals(3.0, registry.counter(RateLimiter.FALLBACK_METRIC, "scope", "telemetry").count());
    }

    private static Response reply(long waitMillis) {
        Response response = mock(Response.class);
        when(response.toLong()).thenReturn(waitMillis);
        return response;
    }

    static final class MutableClock extends Clock {

        private Instant now;

        MutableClock(Instant now) {
            this.now = now;
        }

        void advance(Duration duration) {
            now = now.plus(duration);
        }

        @Override
        public ZoneId getZone() {
            return ZoneOffset.UTC;
        }

        @Override
        public Clock withZone(ZoneId zone) {
            return this;
        }

        @Override
        public Instant instant() {
            return now;
        }
    }
}
