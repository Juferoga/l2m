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
import org.eclipse.microprofile.openapi.annotations.media.Content;
import org.eclipse.microprofile.openapi.annotations.media.ExampleObject;
import org.eclipse.microprofile.openapi.annotations.media.Schema;
import org.eclipse.microprofile.openapi.annotations.responses.APIResponse;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.model.ErrorResponse;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.Me;
import pro.juferoga.migrador.service.Identities;
import pro.juferoga.migrador.service.JourneyService;
import pro.juferoga.migrador.service.SurveyService;
import pro.juferoga.migrador.service.UserDirectory;

@Path("/api/me")
@Produces(MediaType.APPLICATION_JSON)
@RunOnVirtualThread
@Tag(name = "Identidad", description = "Quién llama y con qué rol")
public class MeController {

    static final String PRIVATE_NO_STORE = "private, no-store";

    private final Identities identities;
    private final UserDirectory directory;
    private final JourneyService journeys;
    private final SurveyService surveys;

    public MeController(Identities identities, UserDirectory directory, JourneyService journeys,
            SurveyService surveys) {
        this.identities = identities;
        this.directory = directory;
        this.journeys = journeys;
        this.surveys = surveys;
    }

    @GET
    @Operation(summary = "Identidad actual",
            description = "Correo, rol y nombre que el API tomó del header Remote-User puesto por el proxy de login, "
                    + "si puede ver correos completos, el estado del recorrido guiado (null si nunca lo empezó) y si toca "
                    + "ofrecer la encuesta CES (surveys.ces.due). loginRequired es false cuando el API corre sin login "
                    + "(modo local): las llamadas sin identidad usan el rol anónimo configurado.")
    @APIResponse(responseCode = "200", description = "Identidad",
            content = @Content(mediaType = MediaType.APPLICATION_JSON, schema = @Schema(implementation = Me.class),
                    examples = @ExampleObject(name = "migrador", value = ApiExamples.ME)))
    @APIResponse(responseCode = "401", description = "Sin sesión cuando el API exige identidad",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "sin-sesion", value = ApiExamples.UNAUTHENTICATED)))
    public Response me(@Context HttpServerRequest http) {
        Identity identity = identities.of(http);
        Me me = Me.of(identity, identities.required(), directory.canReveal(identity), journeys.tour(identity),
                surveys.ces(identity));
        return Response.ok(me)
                .header(HttpHeaders.CACHE_CONTROL, PRIVATE_NO_STORE)
                .header(HttpHeaders.VARY, MigrationController.VARY)
                .build();
    }
}
