package pro.juferoga.migrador.web;

import io.vertx.core.http.HttpServerRequest;
import jakarta.ws.rs.HttpMethod;
import jakarta.ws.rs.Priorities;
import jakarta.ws.rs.container.ContainerRequestContext;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import java.util.Optional;
import org.jboss.resteasy.reactive.server.ServerRequestFilter;
import pro.juferoga.migrador.exception.UnauthenticatedException;
import pro.juferoga.migrador.model.ErrorResponse;
import pro.juferoga.migrador.service.Identities;

public class AuthRequiredFilter {

    private final Identities identities;

    public AuthRequiredFilter(Identities identities) {
        this.identities = identities;
    }

    @ServerRequestFilter(priority = Priorities.AUTHENTICATION)
    public Optional<Response> require(ContainerRequestContext context, HttpServerRequest request) {
        if (HttpMethod.OPTIONS.equals(context.getMethod()) || isHealth(context.getUriInfo().getPath())
                || identities.authenticatedOrOptional(request)) {
            return Optional.empty();
        }
        return Optional.of(Response.status(401).type(MediaType.APPLICATION_JSON)
                .entity(ErrorResponse.of("unauthenticated", new UnauthenticatedException().getMessage())).build());
    }

    static boolean isHealth(String path) {
        return path != null && (path.equals("/health") || path.startsWith("/health/"));
    }
}
