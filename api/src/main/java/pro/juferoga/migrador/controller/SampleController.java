package pro.juferoga.migrador.controller;

import io.smallrye.common.annotation.RunOnVirtualThread;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.core.HttpHeaders;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import org.eclipse.microprofile.openapi.annotations.Operation;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.service.CatalogService;

@Path("/api/samples")
@RunOnVirtualThread
@Tag(name = "Catálogo")
public class SampleController {

    private final CatalogService catalog;

    public SampleController(CatalogService catalog) {
        this.catalog = catalog;
    }

    @GET
    @Produces(MediaType.APPLICATION_JSON)
    @Operation(summary = "Ejemplos de un archivo")
    public Response samples() {
        return Response.ok(catalog.samples(), MediaType.APPLICATION_JSON)
                .header(HttpHeaders.CACHE_CONTROL, "public, max-age=60")
                .build();
    }

    @GET
    @Path("/projects")
    @Produces(MediaType.APPLICATION_JSON)
    @Operation(summary = "Proyectos de ejemplo")
    public Response projectSamples() {
        return Response.ok(catalog.projectSamples(), MediaType.APPLICATION_JSON)
                .header(HttpHeaders.CACHE_CONTROL, "public, max-age=60")
                .build();
    }
}
