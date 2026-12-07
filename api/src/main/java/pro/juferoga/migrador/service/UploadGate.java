package pro.juferoga.migrador.service;

import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.util.concurrent.Semaphore;
import java.util.function.Supplier;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.exception.ServiceBusyException;

@ApplicationScoped
public class UploadGate {

    private final Semaphore permits;
    private final int capacity;
    private final long retryAfterSeconds;

    @Inject
    public UploadGate(MigradorConfig config) {
        this(config.projectUploadConcurrency(), config.projectUploadRetryAfter());
    }

    public UploadGate(int capacity, long retryAfterSeconds) {
        this.capacity = Math.max(1, capacity);
        this.permits = new Semaphore(this.capacity);
        this.retryAfterSeconds = Math.max(1, retryAfterSeconds);
    }

    public <T> T run(Supplier<T> work) {
        if (!permits.tryAcquire()) {
            throw new ServiceBusyException("Hay demasiadas subidas de proyectos en curso; intenta de nuevo",
                    retryAfterSeconds);
        }
        try {
            return work.get();
        } finally {
            permits.release();
        }
    }

    public int available() {
        return permits.availablePermits();
    }

    public int capacity() {
        return capacity;
    }
}
