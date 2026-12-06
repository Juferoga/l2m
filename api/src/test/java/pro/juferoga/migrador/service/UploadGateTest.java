package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import jakarta.ws.rs.core.Response;
import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;
import java.util.concurrent.Future;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.ExceptionMappers;
import pro.juferoga.migrador.exception.ServiceBusyException;
import pro.juferoga.migrador.model.ErrorResponse;

class UploadGateTest {

    @Test
    void rejectsWhenAllPermitsAreTakenAndReleasesAfterwards() throws Exception {
        UploadGate gate = new UploadGate(4, 7);
        CountDownLatch started = new CountDownLatch(4);
        CountDownLatch release = new CountDownLatch(1);
        ExecutorService pool = Executors.newFixedThreadPool(4);
        try {
            List<Future<String>> running = new ArrayList<>();
            for (int i = 0; i < 4; i++) {
                running.add(pool.submit(() -> gate.run(() -> {
                    started.countDown();
                    try {
                        release.await(5, TimeUnit.SECONDS);
                    } catch (InterruptedException exception) {
                        Thread.currentThread().interrupt();
                    }
                    return "ok";
                })));
            }
            assertTrue(started.await(5, TimeUnit.SECONDS));
            assertEquals(0, gate.available());
            ServiceBusyException busy = assertThrows(ServiceBusyException.class, () -> gate.run(() -> "x"));
            assertEquals(7, busy.retryAfterSeconds());
            release.countDown();
            for (Future<String> future : running) {
                assertEquals("ok", future.get(5, TimeUnit.SECONDS));
            }
        } finally {
            pool.shutdownNow();
        }
        assertEquals(4, gate.available());
        assertEquals("y", gate.run(() -> "y"));
    }

    @Test
    void failuresReleaseThePermit() {
        UploadGate gate = new UploadGate(1, 5);
        assertThrows(IllegalStateException.class, () -> gate.run(() -> {
            throw new IllegalStateException("x");
        }));
        assertEquals(1, gate.available());
    }

    @Test
    void busyMapsTo503WithRetryAfter() {
        SimpleMeterRegistry registry = new SimpleMeterRegistry();
        Response response = new ExceptionMappers(registry).busy(new ServiceBusyException("ocupado", 5));
        assertEquals(503, response.getStatus());
        assertEquals("5", String.valueOf(response.getHeaderString("Retry-After")));
        assertEquals("busy", ((ErrorResponse) response.getEntity()).error());
        assertEquals(1.0, registry.counter(ExceptionMappers.REJECTED_METRIC, "reason", "busy").count());
    }
}
