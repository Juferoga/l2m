package pro.juferoga.migrador.web;

import io.micrometer.core.instrument.MeterRegistry;
import io.vertx.core.http.HttpServerRequest;
import jakarta.ws.rs.HttpMethod;
import jakarta.ws.rs.container.ContainerRequestContext;
import jakarta.ws.rs.core.Response;
import java.util.Optional;
import org.jboss.resteasy.reactive.server.ServerRequestFilter;
import pro.juferoga.migrador.service.TelemetryLimiter;

public class TelemetryRateLimitFilter {

    private final TelemetryLimiter limiter;
    private final MeterRegistry registry;

    public TelemetryRateLimitFilter(TelemetryLimiter limiter, MeterRegistry registry) {
        this.limiter = limiter;
        this.registry = registry;
    }

    @ServerRequestFilter
    @TelemetryRateLimited
    public Optional<Response> limit(ContainerRequestContext context, HttpServerRequest request) {
        if (HttpMethod.OPTIONS.equals(context.getMethod())) {
            return Optional.empty();
        }
        return RateLimitFilter.respond(limiter.tryAcquire(RateLimitFilter.clientOf(request)), registry);
    }
}
