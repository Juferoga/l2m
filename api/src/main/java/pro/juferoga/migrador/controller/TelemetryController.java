package pro.juferoga.migrador.controller;

import jakarta.validation.Valid;
import jakarta.validation.constraints.NotNull;
import jakarta.ws.rs.Consumes;
import jakarta.ws.rs.POST;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import org.eclipse.microprofile.openapi.annotations.Operation;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.model.TelemetryBatch;
import pro.juferoga.migrador.service.TelemetryService;
import pro.juferoga.migrador.web.TelemetryRateLimited;

@Path("/api/telemetry")
@Tag(name = "Telemetría", description = "Eventos de uso del front")
public class TelemetryController {

    private final TelemetryService service;

    public TelemetryController(TelemetryService service) {
        this.service = service;
    }

    @POST
    @TelemetryRateLimited
    @Consumes(MediaType.APPLICATION_JSON)
    @Operation(summary = "Registrar eventos de telemetría del front")
    public Response record(@Valid @NotNull TelemetryBatch batch) {
        service.record(batch.events());
        return Response.noContent().build();
    }
}
