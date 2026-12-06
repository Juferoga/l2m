package pro.juferoga.migrador.web;

import io.micrometer.core.instrument.MeterRegistry;
import io.vertx.core.http.HttpServerRequest;
import io.vertx.core.net.SocketAddress;
import jakarta.ws.rs.HttpMethod;
import jakarta.ws.rs.container.ContainerRequestContext;
import jakarta.ws.rs.core.HttpHeaders;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import jakarta.inject.Inject;
import java.util.List;
import java.util.Optional;
import org.jboss.resteasy.reactive.server.ServerRequestFilter;
import pro.juferoga.migrador.exception.ExceptionMappers;
import pro.juferoga.migrador.model.ErrorResponse;
import pro.juferoga.migrador.model.RateLimitDecision;
import pro.juferoga.migrador.service.IpAddresses;
import pro.juferoga.migrador.service.Owners;
import pro.juferoga.migrador.service.RateLimiter;
import pro.juferoga.migrador.service.TrustedProxies;
import pro.juferoga.migrador.service.UserDirectory;

public class RateLimitFilter {

    static final String OWNER_PREFIX = "owner:";

    private final RateLimiter limiter;
    private final MeterRegistry registry;
    private final Owners owners;

    public RateLimitFilter(RateLimiter limiter, MeterRegistry registry) {
        this(limiter, registry, new Owners(new TrustedProxies(List.of())));
    }

    @Inject
    public RateLimitFilter(RateLimiter limiter, MeterRegistry registry, Owners owners) {
        this.limiter = limiter;
        this.registry = registry;
        this.owners = owners;
    }

    @ServerRequestFilter
    @RateLimited
    public Optional<Response> limit(ContainerRequestContext context, HttpServerRequest request) {
        if (HttpMethod.OPTIONS.equals(context.getMethod())) {
            return Optional.empty();
        }
        RateLimitDecision decision = limiter.tryAcquire(clientOf(request));
        String owner = UserDirectory.normalize(owners.of(request));
        if (decision.allowed() && !Owners.ANONYMOUS.equals(owner)) {
            decision = limiter.tryAcquire(OWNER_PREFIX + Owners.tag(owner));
        }
        return respond(decision, registry);
    }

    static Optional<Response> respond(RateLimitDecision decision, MeterRegistry registry) {
        if (decision.allowed()) {
            return Optional.empty();
        }
        registry.counter(ExceptionMappers.REJECTED_METRIC, "reason", "rate_limited").increment();
        return Optional.of(Response.status(429)
                .type(MediaType.APPLICATION_JSON)
                .header(HttpHeaders.RETRY_AFTER, decision.retryAfterSeconds())
                .entity(ErrorResponse.of("rate_limited", "Demasiadas solicitudes; intenta de nuevo en unos segundos"))
                .build());
    }

    static String clientOf(HttpServerRequest request) {
        SocketAddress address = request == null ? null : request.remoteAddress();
        return IpAddresses.clientKey(address == null ? null : address.hostAddress());
    }
}
