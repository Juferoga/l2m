package pro.juferoga.migrador.controller;

import io.smallrye.common.annotation.RunOnVirtualThread;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.core.HttpHeaders;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import org.eclipse.microprofile.openapi.annotations.Operation;
import org.eclipse.microprofile.openapi.annotations.enums.SchemaType;
import org.eclipse.microprofile.openapi.annotations.media.Content;
import org.eclipse.microprofile.openapi.annotations.media.ExampleObject;
import org.eclipse.microprofile.openapi.annotations.media.Schema;
import org.eclipse.microprofile.openapi.annotations.responses.APIResponse;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.service.CatalogService;

@Path("/api/rules")
@RunOnVirtualThread
@Tag(name = "Catálogo", description = "Reglas, warnings y ejemplos que publica el worker")
public class RuleController {

    private final CatalogService catalog;

    public RuleController(CatalogService catalog) {
        this.catalog = catalog;
    }

    @GET
    @Produces(MediaType.APPLICATION_JSON)
    @Operation(summary = "Catálogo de reglas",
            description = "Reglas de traducción y códigos de warning de la versión del motor que corre. Lo publica el "
                    + "worker al arrancar; si aún no lo hay, rules y warnings vienen vacíos.")
    @APIResponse(responseCode = "200", description = "Catálogo",
            content = @Content(mediaType = MediaType.APPLICATION_JSON, schema = @Schema(type = SchemaType.OBJECT),
                    examples = @ExampleObject(name = "catalogo", value = ApiExamples.RULES)))
    public Response rules() {
        return Response.ok(catalog.rules(), MediaType.APPLICATION_JSON)
                .header(HttpHeaders.CACHE_CONTROL, "public, max-age=60")
                .build();
    }
}
