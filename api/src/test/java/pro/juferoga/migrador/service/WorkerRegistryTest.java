package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.anyString;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import com.fasterxml.jackson.databind.ObjectMapper;
import io.quarkus.redis.datasource.RedisDataSource;
import io.quarkus.redis.datasource.keys.KeyCommands;
import io.quarkus.redis.datasource.sortedset.ScoreRange;
import io.quarkus.redis.datasource.sortedset.SortedSetCommands;
import io.quarkus.redis.datasource.value.ValueCommands;
import java.time.Clock;
import java.time.Instant;
import java.time.ZoneOffset;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.mockito.ArgumentCaptor;
import pro.juferoga.migrador.model.WorkerInfo;

class WorkerRegistryTest {

    private static final long NOW = 1_765_000_000_000L;

    private RedisDataSource redis;
    private SortedSetCommands<String, String> index;
    private ValueCommands<String, String> values;
    private KeyCommands<String> keys;
    private WorkerRegistry registry;

    @BeforeEach
    @SuppressWarnings("unchecked")
    void setUp() {
        redis = mock(RedisDataSource.class);
        index = mock(SortedSetCommands.class);
        values = mock(ValueCommands.class);
        keys = mock(KeyCommands.class);
        when(redis.sortedSet(String.class)).thenReturn(index);
        when(redis.value(String.class)).thenReturn(values);
        when(redis.key(String.class)).thenReturn(keys);
        registry = new WorkerRegistry(redis, new ObjectMapper(),
                Clock.fixed(Instant.ofEpochMilli(NOW), ZoneOffset.UTC));
    }

    @Test
    @SuppressWarnings("unchecked")
    void readsLiveWorkersFromTheIndexWithoutScanningTheKeyspace() {
        when(index.zrangebyscore(eq(CacheKeys.WORKERS_INDEX), any(ScoreRange.class)))
                .thenReturn(List.of("w-1", "w-2"));
        Map<String, String> stored = new HashMap<>();
        stored.put("migrador:workers:w-1",
                "{\"id\":\"w-1\",\"version\":\"3.0.5\",\"concurrency\":4,\"startedAt\":\"2026-12-05T00:00:00Z\"}");
        stored.put("migrador:workers:w-2", null);
        when(values.mget("migrador:workers:w-1", "migrador:workers:w-2")).thenReturn(stored);

        List<WorkerInfo> live = registry.liveWorkers();

        assertEquals(List.of(new WorkerInfo("w-1", "3.0.5", 4, "2026-12-05T00:00:00Z")), live);
        verify(redis, never()).key(String.class);
        ArgumentCaptor<ScoreRange<Double>> range = ArgumentCaptor.forClass(ScoreRange.class);
        verify(index).zrangebyscore(eq(CacheKeys.WORKERS_INDEX), range.capture());
        assertEquals(String.valueOf((double) (NOW - WorkerRegistry.WINDOW_MS)), range.getValue().getLowerBound());
        assertEquals("+inf", range.getValue().getUpperBound());
    }

    @Test
    @SuppressWarnings("unchecked")
    void removesEntriesOlderThanTheWindow() {
        when(index.zrangebyscore(eq(CacheKeys.WORKERS_INDEX), any(ScoreRange.class))).thenReturn(List.of());

        assertTrue(registry.liveWorkers().isEmpty());

        ArgumentCaptor<ScoreRange<Double>> range = ArgumentCaptor.forClass(ScoreRange.class);
        verify(index).zremrangebyscore(eq(CacheKeys.WORKERS_INDEX), range.capture());
        assertEquals("-inf", range.getValue().getLowerBound());
        assertEquals("(" + (double) (NOW - WorkerRegistry.WINDOW_MS), range.getValue().getUpperBound());
        verify(values, never()).mget(any(String[].class));
    }

    @Test
    @SuppressWarnings("unchecked")
    void aValkeyErrorReportsNoWorkersInsteadOfFailingHealth() {
        when(index.zremrangebyscore(anyString(), any(ScoreRange.class)))
                .thenThrow(new IllegalStateException("WRONGTYPE"));

        assertTrue(registry.liveWorkers().isEmpty());
    }

    @Test
    void workerKeysShareThePrefixWithTheIndex() {
        assertEquals("migrador:workers:abc", CacheKeys.worker("abc"));
        assertTrue(CacheKeys.WORKERS_INDEX.startsWith(CacheKeys.WORKERS_PREFIX));
    }
}
