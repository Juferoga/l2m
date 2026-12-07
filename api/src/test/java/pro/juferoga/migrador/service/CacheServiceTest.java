package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.times;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import io.quarkus.redis.datasource.RedisDataSource;
import io.quarkus.redis.datasource.value.ValueCommands;
import java.util.Optional;
import java.util.concurrent.atomic.AtomicLong;
import org.junit.jupiter.api.Test;

class CacheServiceTest {

    @Test
    @SuppressWarnings("unchecked")
    void aValkeyFailureOpensTheBreakerSoRequestsDoNotWaitForTimeouts() {
        RedisDataSource redis = mock(RedisDataSource.class);
        ValueCommands<String, String> values = mock(ValueCommands.class);
        when(redis.value(String.class)).thenReturn(values);
        when(values.get("k")).thenThrow(new IllegalStateException("timeout")).thenReturn("v");
        AtomicLong now = new AtomicLong(1_000);
        CacheService cache = new CacheService(redis, new SimpleMeterRegistry(), now::get);

        assertEquals(Optional.empty(), cache.peek("k"));
        assertTrue(cache.open());
        assertEquals(Optional.empty(), cache.get("result", "k"));
        assertEquals(Optional.empty(), cache.peek("k"));
        verify(values, times(1)).get("k");

        now.addAndGet(CacheService.OPEN_MS + 1);
        assertFalse(cache.open());
        assertEquals(Optional.of("v"), cache.peek("k"));
        verify(values, times(2)).get("k");
    }
}
