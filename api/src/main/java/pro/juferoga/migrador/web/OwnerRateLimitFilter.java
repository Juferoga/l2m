package pro.juferoga.migrador.web;

import io.micrometer.core.instrument.MeterRegistry;
import io.vertx.core.http.HttpServerRequest;
import jakarta.ws.rs.HttpMethod;
import jakarta.ws.rs.container.ContainerRequestContext;
import jakarta.ws.rs.core.Response;
import java.util.Optional;
import java.util.function.Function;
import org.jboss.resteasy.reactive.server.ServerRequestFilter;
import pro.juferoga.migrador.model.RateLimitDecision;
import pro.juferoga.migrador.service.JourneyLimiter;
import pro.juferoga.migrador.service.Owners;
import pro.juferoga.migrador.service.RevealLimiter;
import pro.juferoga.migrador.service.SurveyLimiter;
import pro.juferoga.migrador.service.UserDirectory;

public class OwnerRateLimitFilter {

    private final JourneyLimiter journeys;
    private final RevealLimiter reveals;
    private final SurveyLimiter surveys;
    private final MeterRegistry registry;
    private final Owners owners;

    public OwnerRateLimitFilter(JourneyLimiter journeys, RevealLimiter reveals, SurveyLimiter surveys,
            MeterRegistry registry, Owners owners) {
        this.journeys = journeys;
        this.reveals = reveals;
        this.surveys = surveys;
        this.registry = registry;
        this.owners = owners;
    }

    @ServerRequestFilter
    @JourneyRateLimited
    public Optional<Response> journey(ContainerRequestContext context, HttpServerRequest request) {
        return limit(context, request, journeys::tryAcquire);
    }

    @ServerRequestFilter
    @RevealRateLimited
    public Optional<Response> reveal(ContainerRequestContext context, HttpServerRequest request) {
        return limit(context, request, reveals::tryAcquire);
    }

    @ServerRequestFilter
    @SurveyRateLimited
    public Optional<Response> survey(ContainerRequestContext context, HttpServerRequest request) {
        return limit(context, request, surveys::tryAcquire);
    }

    private Optional<Response> limit(ContainerRequestContext context, HttpServerRequest request,
            Function<String, RateLimitDecision> limiter) {
        if (HttpMethod.OPTIONS.equals(context.getMethod())) {
            return Optional.empty();
        }
        return RateLimitFilter.respond(limiter.apply(clientOf(request)), registry);
    }

    String clientOf(HttpServerRequest request) {
        String owner = UserDirectory.normalize(owners.of(request));
        if (Owners.ANONYMOUS.equals(owner)) {
            return RateLimitFilter.clientOf(request);
        }
        return RateLimitFilter.OWNER_PREFIX + Owners.tag(owner);
    }
}
