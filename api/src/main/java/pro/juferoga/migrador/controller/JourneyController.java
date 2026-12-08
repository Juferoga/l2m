package pro.juferoga.migrador.controller;

import io.smallrye.common.annotation.RunOnVirtualThread;
import io.vertx.core.http.HttpServerRequest;
import jakarta.validation.Valid;
import jakarta.validation.constraints.NotNull;
import jakarta.ws.rs.Consumes;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.POST;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.PathParam;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.core.Context;
import jakarta.ws.rs.core.HttpHeaders;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import org.eclipse.microprofile.openapi.annotations.Operation;
import org.eclipse.microprofile.openapi.annotations.media.Content;
import org.eclipse.microprofile.openapi.annotations.media.ExampleObject;
import org.eclipse.microprofile.openapi.annotations.media.Schema;
import org.eclipse.microprofile.openapi.annotations.parameters.Parameter;
import org.eclipse.microprofile.openapi.annotations.parameters.RequestBody;
import org.eclipse.microprofile.openapi.annotations.responses.APIResponse;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.model.ErrorResponse;
import pro.juferoga.migrador.model.JourneyBatch;
import pro.juferoga.migrador.model.JourneySummary;
import pro.juferoga.migrador.service.Identities;
import pro.juferoga.migrador.service.JourneyService;
import pro.juferoga.migrador.web.JourneyRateLimited;

@Path("/api/journeys/tour/{key}")
@Produces(MediaType.APPLICATION_JSON)
@RunOnVirtualThread
@Tag(name = "Recorridos", description = "Recorrido guiado: estado por usuario y embudo de pasos sin correo")
public class JourneyController {

    private final JourneyService service;
    private final Identities identities;

    public JourneyController(JourneyService service, Identities identities) {
        this.service = service;
        this.identities = identities;
    }

    @POST
    @Path("/events")
    @JourneyRateLimited
    @Consumes(MediaType.APPLICATION_JSON)
    @Operation(summary = "Registrar pasos del recorrido",
            description = "Guarda el estado del recorrido de quien llama y cuenta cada paso sin su correo.")
    @RequestBody(required = true, content = @Content(mediaType = MediaType.APPLICATION_JSON,
            schema = @Schema(implementation = JourneyBatch.class),
            examples = @ExampleObject(name = "completo", value = ApiExamples.JOURNEY_EVENTS)))
    @APIResponse(responseCode = "204", description = "Eventos registrados")
    @APIResponse(responseCode = "400", description = "version, step, action o cantidad de eventos inválidos",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "validacion", value = ApiExamples.JOURNEY_VALIDATION)))
    @APIResponse(responseCode = "401", description = "Sin sesión",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "sin-sesion", value = ApiExamples.UNAUTHENTICATED)))
    @APIResponse(responseCode = "404", description = "No existe el recorrido",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "no-existe", value = ApiExamples.JOURNEY_NOT_FOUND)))
    @APIResponse(responseCode = "429", description = "Límite de peticiones por minuto superado")
    public Response record(@Parameter(description = "Recorrido", example = JourneyService.MAIN_TOUR)
            @PathParam("key") String key, @Valid @NotNull JourneyBatch batch, @Context HttpServerRequest http) {
        service.record(identities.of(http), key, batch);
        return Response.noContent().build();
    }

    @GET
    @Path("/summary")
    @Operation(summary = "Resumen del recorrido",
            description = "Solo cifras: cuántos lo empezaron, completaron o saltaron, hasta qué paso llegaron y "
                    + "cuántos de cada grupo tienen al menos una migración exitosa. Nunca correos.")
    @APIResponse(responseCode = "200", description = "Resumen",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = JourneySummary.class),
                    examples = @ExampleObject(name = "principal", value = ApiExamples.JOURNEY_SUMMARY)))
    @APIResponse(responseCode = "403", description = "Solo un admin puede ver el resumen")
    @APIResponse(responseCode = "404", description = "No existe el recorrido")
    public Response summary(@Parameter(description = "Recorrido", example = JourneyService.MAIN_TOUR)
            @PathParam("key") String key, @Context HttpServerRequest http) {
        Identities.requireAdmin(identities.of(http));
        return Response.ok(service.summary(key))
                .header(HttpHeaders.CACHE_CONTROL, MeController.PRIVATE_NO_STORE)
                .build();
    }
}
