package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import io.quarkus.redis.datasource.RedisDataSource;
import io.quarkus.redis.datasource.stream.StreamCommands;
import io.quarkus.redis.datasource.stream.XAddArgs;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;
import org.mockito.ArgumentCaptor;
import pro.juferoga.migrador.model.OutboxMessage;

class JobQueuePublisherTest {

    @Test
    @SuppressWarnings("unchecked")
    void publishingTrimsTheStreamApproximately() {
        RedisDataSource redis = mock(RedisDataSource.class);
        StreamCommands<String, String, String> stream = mock(StreamCommands.class);
        when(redis.stream(String.class)).thenReturn(stream);
        when(stream.xadd(eq(CacheKeys.JOB_STREAM), any(XAddArgs.class), any(Map.class))).thenReturn("1-0");

        String id = new JobQueuePublisher(redis, 5_000).publish(OutboxMessage.file("job-1", null));

        assertEquals("1-0", id);
        ArgumentCaptor<XAddArgs> args = ArgumentCaptor.forClass(XAddArgs.class);
        verify(stream).xadd(eq(CacheKeys.JOB_STREAM), args.capture(), any(Map.class));
        assertEquals(List.of("MAXLEN", "~", "5000", "*"), args.getValue().toArgs().stream().map(String::valueOf).toList());
    }

    @Test
    void aZeroLimitDisablesTrimming() {
        List<Object> args = new JobQueuePublisher(mock(RedisDataSource.class), 0).addArgs().toArgs();
        assertTrue(args.stream().map(String::valueOf).noneMatch("MAXLEN"::equals), args.toString());
    }
}
