package pro.juferoga.migrador.web;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import io.vertx.core.http.HttpServerRequest;
import io.vertx.core.net.SocketAddress;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.NameBinding;
import jakarta.ws.rs.POST;
import jakarta.ws.rs.container.ContainerRequestContext;
import jakarta.ws.rs.core.Response;
import java.lang.reflect.Method;
import java.time.Clock;
import java.time.Instant;
import java.time.ZoneOffset;
import java.util.Optional;
import org.jboss.resteasy.reactive.server.ServerRequestFilter;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.controller.MigrationController;
import pro.juferoga.migrador.controller.ProjectController;
import pro.juferoga.migrador.controller.SampleController;
import pro.juferoga.migrador.controller.SummaryController;
import pro.juferoga.migrador.controller.TelemetryController;
import pro.juferoga.migrador.exception.ExceptionMappers;
import pro.juferoga.migrador.model.ErrorResponse;
import pro.juferoga.migrador.service.RateLimiter;

class RateLimitFilterTest {

    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private final RateLimitFilter filter = new RateLimitFilter(
            new RateLimiter(2, 100, Clock.fixed(Instant.EPOCH, ZoneOffset.UTC)), registry);

    @Test
    void rejectsAfterTheBucketIsEmpty() {
        HttpServerRequest http = request("192.0.2.10");
        assertTrue(filter.limit(context("POST"), http).isEmpty());
        assertTrue(filter.limit(context("POST"), http).isEmpty());
        Optional<Response> rejected = filter.limit(context("POST"), http);
        assertTrue(rejected.isPresent());
        assertEquals(429, rejected.get().getStatus());
        assertEquals("rate_limited", ((ErrorResponse) rejected.get().getEntity()).error());
        assertEquals("30", String.valueOf(rejected.get().getHeaderString("Retry-After")));
        assertEquals(1.0, registry.counter(ExceptionMappers.REJECTED_METRIC, "reason", "rate_limited").count());
        assertTrue(filter.limit(context("OPTIONS"), http).isEmpty());
        assertTrue(filter.limit(context("POST"), request("192.0.2.11")).isEmpty());
    }

    @Test
    void ipv6ClientsShareTheirSlash64() {
        assertTrue(filter.limit(context("POST"), request("2001:db8:1:2::1")).isEmpty());
        assertTrue(filter.limit(context("POST"), request("2001:db8:1:2:ffff::9")).isEmpty());
        assertTrue(filter.limit(context("POST"), request("2001:db8:1:2:aaaa:bbbb:cccc:dddd")).isPresent());
        assertTrue(filter.limit(context("POST"), request("2001:db8:1:3::1")).isEmpty());
    }

    @Test
    void filterIsBoundByAnnotationOnlyToUploadMethods() throws NoSuchMethodException {
        assertTrue(RateLimited.class.isAnnotationPresent(NameBinding.class));
        Method limit = RateLimitFilter.class.getMethod("limit", ContainerRequestContext.class,
                HttpServerRequest.class);
        assertTrue(limit.isAnnotationPresent(ServerRequestFilter.class));
        assertTrue(limit.isAnnotationPresent(RateLimited.class));
        for (Class<?> resource : new Class<?>[] {MigrationController.class, ProjectController.class,
                SummaryController.class, SampleController.class, TelemetryController.class}) {
            for (Method method : resource.getDeclaredMethods()) {
                boolean upload = method.isAnnotationPresent(POST.class)
                        && (resource == MigrationController.class || resource == ProjectController.class);
                assertEquals(upload, method.isAnnotationPresent(RateLimited.class),
                        resource.getSimpleName() + "." + method.getName());
                if (method.isAnnotationPresent(GET.class)) {
                    assertFalse(method.isAnnotationPresent(RateLimited.class));
                }
            }
            assertFalse(resource.isAnnotationPresent(RateLimited.class));
        }
        Method telemetry = TelemetryController.class.getDeclaredMethods()[0];
        for (Method method : TelemetryController.class.getDeclaredMethods()) {
            if (method.isAnnotationPresent(POST.class)) {
                telemetry = method;
            }
        }
        assertTrue(telemetry.isAnnotationPresent(TelemetryRateLimited.class));
        assertTrue(TelemetryRateLimited.class.isAnnotationPresent(NameBinding.class));
        assertTrue(TelemetryRateLimitFilter.class.getMethod("limit", ContainerRequestContext.class,
                HttpServerRequest.class).isAnnotationPresent(TelemetryRateLimited.class));
    }

    private static ContainerRequestContext context(String method) {
        ContainerRequestContext context = mock(ContainerRequestContext.class);
        when(context.getMethod()).thenReturn(method);
        return context;
    }

    private static HttpServerRequest request(String ip) {
        HttpServerRequest request = mock(HttpServerRequest.class);
        when(request.remoteAddress()).thenReturn(SocketAddress.inetSocketAddress(40000, ip));
        return request;
    }
}
