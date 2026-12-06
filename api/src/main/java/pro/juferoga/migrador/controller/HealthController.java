package pro.juferoga.migrador.controller;

import io.smallrye.common.annotation.RunOnVirtualThread;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.core.MediaType;
import org.eclipse.microprofile.openapi.annotations.Operation;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.model.HealthStatus;
import pro.juferoga.migrador.service.HealthService;

@Path("/health")
@RunOnVirtualThread
@Tag(name = "Salud", description = "Estado de base de datos, caché y workers")
public class HealthController {

    private final HealthService service;

    public HealthController(HealthService service) {
        this.service = service;
    }

    @GET
    @Produces(MediaType.APPLICATION_JSON)
    @Operation(summary = "Salud del servicio")
    public HealthStatus health() {
        return service.status();
    }
}
