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
import pro.juferoga.migrador.model.SurveyAnswer;
import pro.juferoga.migrador.model.SurveySummary;
import pro.juferoga.migrador.service.Identities;
import pro.juferoga.migrador.service.SurveyService;
import pro.juferoga.migrador.web.SurveyRateLimited;

@Path("/api/surveys/{key}")
@Produces(MediaType.APPLICATION_JSON)
@RunOnVirtualThread
@Tag(name = "Encuestas", description = "Encuesta CES tras una migración exitosa: respuestas solo agregadas")
public class SurveyController {

    private final SurveyService service;
    private final Identities identities;

    public SurveyController(SurveyService service, Identities identities) {
        this.service = service;
        this.identities = identities;
    }

    @POST
    @Path("/responses")
    @SurveyRateLimited
    @Consumes(MediaType.APPLICATION_JSON)
    @Operation(summary = "Responder o descartar la encuesta",
            description = "Registra la oferta de la encuesta para quien llama. Con answered guarda el puntaje sin "
                    + "correo ni id del trabajo, con el contexto que el API deriva de la migración o el proyecto.")
    @RequestBody(required = true, content = @Content(mediaType = MediaType.APPLICATION_JSON,
            schema = @Schema(implementation = SurveyAnswer.class),
            examples = {@ExampleObject(name = "respondida", value = ApiExamples.SURVEY_ANSWER),
                    @ExampleObject(name = "ahora-no", value = ApiExamples.SURVEY_DISMISS)}))
    @APIResponse(responseCode = "204", description = "Oferta registrada")
    @APIResponse(responseCode = "400", description = "version, outcome, score, comment o destino inválidos",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "validacion", value = ApiExamples.SURVEY_VALIDATION)))
    @APIResponse(responseCode = "401", description = "Sin sesión",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "sin-sesion", value = ApiExamples.UNAUTHENTICATED)))
    @APIResponse(responseCode = "403", description = "Un auditor no responde encuestas")
    @APIResponse(responseCode = "404", description = "No existe la encuesta, o la migración o el proyecto no es tuyo",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "sin-destino", value = ApiExamples.SURVEY_TARGET_NOT_FOUND)))
    @APIResponse(responseCode = "409", description = "La encuesta no toca todavía o el trabajo no terminó en done",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = {@ExampleObject(name = "no-toca", value = ApiExamples.SURVEY_NOT_DUE),
                            @ExampleObject(name = "sin-terminar", value = ApiExamples.SURVEY_TARGET_NOT_DONE)}))
    @APIResponse(responseCode = "429", description = "Límite de peticiones por hora superado")
    public Response respond(@Parameter(description = "Encuesta", example = SurveyService.CES)
            @PathParam("key") String key, @Valid @NotNull SurveyAnswer answer, @Context HttpServerRequest http) {
        service.respond(identities.of(http), key, answer);
        return Response.noContent().build();
    }

    @GET
    @Path("/summary")
    @Operation(summary = "Resumen de la encuesta",
            description = "Solo cifras agregadas. Con menos de 5 respuestas trae solo los contadores; un par de "
                    + "lenguajes aparece con al menos 5 respuestas propias. Nunca correos ni ids de trabajos.")
    @APIResponse(responseCode = "200", description = "Resumen",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = SurveySummary.class),
                    examples = {@ExampleObject(name = "con-cifras", value = ApiExamples.SURVEY_SUMMARY),
                            @ExampleObject(name = "pocas-respuestas", value = ApiExamples.SURVEY_FEW)}))
    @APIResponse(responseCode = "403", description = "Solo un admin puede ver el resumen")
    @APIResponse(responseCode = "404", description = "No existe la encuesta")
    public Response summary(@Parameter(description = "Encuesta", example = SurveyService.CES)
            @PathParam("key") String key, @Context HttpServerRequest http) {
        Identities.requireAdmin(identities.of(http));
        return Response.ok(service.summary(key))
                .header(HttpHeaders.CACHE_CONTROL, MeController.PRIVATE_NO_STORE)
                .build();
    }
}
