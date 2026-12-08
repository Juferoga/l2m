package pro.juferoga.migrador.controller;

import io.smallrye.common.annotation.RunOnVirtualThread;
import io.vertx.core.http.HttpServerRequest;
import jakarta.ws.rs.Consumes;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.HeaderParam;
import jakarta.ws.rs.POST;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.PathParam;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.QueryParam;
import jakarta.ws.rs.core.Context;
import jakarta.ws.rs.core.HttpHeaders;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import org.eclipse.microprofile.openapi.annotations.Operation;
import org.eclipse.microprofile.openapi.annotations.enums.SchemaType;
import org.eclipse.microprofile.openapi.annotations.headers.Header;
import org.eclipse.microprofile.openapi.annotations.media.Content;
import org.eclipse.microprofile.openapi.annotations.media.ExampleObject;
import org.eclipse.microprofile.openapi.annotations.media.Schema;
import org.eclipse.microprofile.openapi.annotations.parameters.Parameter;
import org.eclipse.microprofile.openapi.annotations.parameters.RequestBody;
import org.eclipse.microprofile.openapi.annotations.responses.APIResponse;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.model.CachedBody;
import pro.juferoga.migrador.model.ErrorResponse;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.ReadScope;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.MigrationRequest;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.Submission;
import pro.juferoga.migrador.service.ETags;
import pro.juferoga.migrador.service.IdempotencyService;
import pro.juferoga.migrador.service.MigrationService;
import pro.juferoga.migrador.service.Identities;
import pro.juferoga.migrador.web.RateLimited;

@Path("/api/migrations")
@Produces(MediaType.APPLICATION_JSON)
@RunOnVirtualThread
@Tag(name = "Migraciones", description = "Traducción de un archivo COBOL o Delphi")
public class MigrationController {

    static final String IMMUTABLE = "private, max-age=86400, immutable";
    static final String REVALIDATE = "private, no-cache";
    static final String VARY = "Remote-User, Cookie";
    static final String NO_STORE = "no-store";
    static final String TOTAL_COUNT = "X-Total-Count";

    private final MigrationService service;
    private final Identities identities;

    public MigrationController(MigrationService service, Identities identities) {
        this.service = service;
        this.identities = identities;
    }

    @POST
    @RateLimited
    @Consumes(MediaType.APPLICATION_JSON)
    @Operation(summary = "Encolar una migración",
            description = "Recibe un archivo COBOL o Delphi como texto y devuelve el job en queued, o en done si el "
                    + "resultado ya estaba en caché. El motor nunca compila ni ejecuta el código.")
    @RequestBody(required = true, content = @Content(mediaType = MediaType.APPLICATION_JSON,
            schema = @Schema(implementation = MigrationRequest.class),
            examples = @ExampleObject(name = "cobol-a-java", value = ApiExamples.MIGRATION_REQUEST)))
    @APIResponse(responseCode = "202", description = "Job aceptado",
            headers = @Header(name = IdempotencyService.REPLAYED_HEADER,
                    description = "true si la misma Idempotency-Key ya había creado este job"),
            content = @Content(mediaType = MediaType.APPLICATION_JSON, schema = @Schema(implementation = Job.class),
                    examples = @ExampleObject(name = "encolado", value = ApiExamples.QUEUED)))
    @APIResponse(responseCode = "400", description = "Validación fallida",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "validacion", value = ApiExamples.VALIDATION)))
    @APIResponse(responseCode = "401", description = "Sin sesión cuando el API exige identidad")
    @APIResponse(responseCode = "403", description = "El rol auditor no puede crear migraciones")
    @APIResponse(responseCode = "409", description = "Idempotency-Key reutilizada con otro cuerpo")
    @APIResponse(responseCode = "413", description = "El código supera 64 KiB")
    @APIResponse(responseCode = "429", description = "Límite de peticiones por minuto superado")
    @APIResponse(responseCode = "503", description = "Cola llena o no disponible")
    public Response create(MigrationRequest request,
            @Parameter(description = "Clave opcional para reintentar sin duplicar el job")
            @HeaderParam(IdempotencyService.HEADER) String idempotencyKey, @Context HttpServerRequest http) {
        Identity identity = Identities.requireWriter(identities.of(http));
        String key = IdempotencyService.validate(idempotencyKey);
        return accepted(service.submit(request, identity.user(), key));
    }

    @GET
    @Operation(summary = "Listar migraciones",
            description = "Más recientes primero, sin sourceCode ni events. X-Total-Count trae el total.")
    @APIResponse(responseCode = "200", description = "Página de jobs",
            headers = @Header(name = TOTAL_COUNT, description = "Total de jobs que cumplen el filtro"),
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(type = SchemaType.ARRAY, implementation = Job.class),
                    examples = @ExampleObject(name = "lista", value = ApiExamples.JOB_LIST)))
    @APIResponse(responseCode = "400", description = "limit, offset, status o scope inválidos",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class)))
    public Response list(
            @Parameter(description = "Tamaño de página, 50 por defecto y 200 como máximo", example = "50")
            @QueryParam("limit") String limit,
            @Parameter(description = "Desplazamiento", example = "0") @QueryParam("offset") String offset,
            @Parameter(description = "queued, running, done o failed", example = "done")
            @QueryParam("status") String status,
            @Parameter(description = "all para ver todos los dueños (admin y auditor)", example = "all")
            @QueryParam("scope") String scope, @Context HttpServerRequest http) {
        Identity identity = identities.of(http);
        Page<Job> page = Identities.scope(scope, identity) == ReadScope.ALL
                ? service.listAllOwners(limit, offset, status, identity.user())
                : service.list(limit, offset, status, identity.user());
        return Response.ok(page.items()).header(HttpHeaders.CACHE_CONTROL, MigrationController.NO_STORE)
                .header(TOTAL_COUNT, page.total()).build();
    }

    @GET
    @Path("/{id}")
    @Operation(summary = "Detalle de una migración",
            description = "Job completo con sourceCode y events. Un job terminado es inmutable y trae ETag.")
    @APIResponse(responseCode = "200", description = "Job",
            content = @Content(mediaType = MediaType.APPLICATION_JSON, schema = @Schema(implementation = Job.class),
                    examples = @ExampleObject(name = "terminado", value = ApiExamples.JOB)))
    @APIResponse(responseCode = "304", description = "If-None-Match coincide con el ETag")
    @APIResponse(responseCode = "404", description = "No existe o es de otro dueño",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "no-existe", value = ApiExamples.NOT_FOUND)))
    public Response detail(
            @Parameter(description = "Id del job", example = "20261204-1a2b3c4d5e6f7a8b") @PathParam("id") String id,
            @HeaderParam(HttpHeaders.IF_NONE_MATCH) String ifNoneMatch,
            @Parameter(description = "all para leer un job de otro dueño (admin y auditor)")
            @QueryParam("scope") String scope, @Context HttpServerRequest http) {
        Identity identity = identities.of(http);
        boolean all = Identities.scope(scope, identity) == ReadScope.ALL;
        CachedBody cached = all ? service.detailAnyOwner(id, identity.user()) : service.detail(id, identity.user());
        return respond(cached, ifNoneMatch, all);
    }

    static Response accepted(Submission<?> submission) {
        Response.ResponseBuilder response = Response.accepted(submission.job())
                .header(HttpHeaders.CACHE_CONTROL, NO_STORE);
        if (submission.replayed()) {
            response.header(IdempotencyService.REPLAYED_HEADER, "true");
        }
        return response.build();
    }

    static Response respond(CachedBody cached, String ifNoneMatch, boolean all) {
        if (!cached.immutable()) {
            return Response.ok(cached.body(), MediaType.APPLICATION_JSON)
                    .header(HttpHeaders.CACHE_CONTROL, NO_STORE).build();
        }
        String cacheControl = all ? REVALIDATE : IMMUTABLE;
        if (ETags.matches(ifNoneMatch, cached.etag())) {
            return Response.notModified().header(HttpHeaders.ETAG, cached.etag())
                    .header(HttpHeaders.CACHE_CONTROL, cacheControl)
                    .header(HttpHeaders.VARY, VARY).build();
        }
        return Response.ok(cached.body(), MediaType.APPLICATION_JSON)
                .header(HttpHeaders.ETAG, cached.etag())
                .header(HttpHeaders.CACHE_CONTROL, cacheControl)
                .header(HttpHeaders.VARY, VARY)
                .build();
    }
}
