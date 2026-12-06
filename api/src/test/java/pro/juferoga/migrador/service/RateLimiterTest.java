package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.ZoneId;
import java.time.ZoneOffset;
import org.junit.jupiter.api.Test;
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
