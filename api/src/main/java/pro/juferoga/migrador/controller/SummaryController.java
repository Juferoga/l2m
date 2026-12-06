package pro.juferoga.migrador.controller;

import io.smallrye.common.annotation.RunOnVirtualThread;
import io.vertx.core.http.HttpServerRequest;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.core.Context;
import jakarta.ws.rs.core.HttpHeaders;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import org.eclipse.microprofile.openapi.annotations.Operation;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.service.Identities;
import pro.juferoga.migrador.service.SummaryService;

@Path("/api/metrics/summary")
@RunOnVirtualThread
@Tag(name = "Métricas", description = "Resumen de los últimos 1000 jobs")
public class SummaryController {

    private final SummaryService service;
    private final Identities identities;

    public SummaryController(SummaryService service, Identities identities) {
        this.service = service;
        this.identities = identities;
    }

    @GET
    @Produces(MediaType.APPLICATION_JSON)
    @Operation(summary = "Resumen de métricas")
    public Response summary(@Context HttpServerRequest http) {
        return Response.ok(service.summary(identities.of(http).user()), MediaType.APPLICATION_JSON)
                .header(HttpHeaders.CACHE_CONTROL, "private, no-cache")
                .header(HttpHeaders.VARY, MigrationController.VARY)
                .build();
    }
}
