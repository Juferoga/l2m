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
import org.eclipse.microprofile.openapi.annotations.media.SchemaProperty;
import org.eclipse.microprofile.openapi.annotations.parameters.Parameter;
import org.eclipse.microprofile.openapi.annotations.parameters.RequestBody;
import org.eclipse.microprofile.openapi.annotations.responses.APIResponse;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import java.util.Set;
import pro.juferoga.migrador.model.CachedBody;
import pro.juferoga.migrador.model.ErrorResponse;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.ReadScope;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.ProjectDownload;
import pro.juferoga.migrador.model.ProjectJob;
import pro.juferoga.migrador.model.ProjectUpload;
import pro.juferoga.migrador.model.RemigrateRequest;
import pro.juferoga.migrador.service.IdempotencyService;
import pro.juferoga.migrador.service.MultipartForm;
import pro.juferoga.migrador.service.Identities;
import pro.juferoga.migrador.service.ProjectService;
import pro.juferoga.migrador.service.UploadGate;
import pro.juferoga.migrador.web.RateLimited;

@Path("/api/projects")
@Produces(MediaType.APPLICATION_JSON)
@RunOnVirtualThread
@Tag(name = "Proyectos", description = "Traducción de un proyecto completo en .zip")
public class ProjectController {

    static final String ZIP = "application/zip";
    static final Set<String> FILE_FIELDS = Set.of("file");
    static final Set<String> TEXT_FIELDS = Set.of("sourceLanguage", "targetLanguage", "projectName", "sampleId",
            "retain", "display");

    private final ProjectService service;
    private final Identities identities;
    private final UploadGate gate;

    public ProjectController(ProjectService service, Identities identities, UploadGate gate) {
        this.service = service;
        this.identities = identities;
        this.gate = gate;
    }

    @POST
    @RateLimited
    @Consumes(MediaType.MULTIPART_FORM_DATA)
    @Operation(summary = "Encolar un proyecto",
            description = "Multipart con el .zip en file, o con sampleId para usar un proyecto de ejemplo. El API "
                    + "valida el zip y el worker nunca lo ve.")
    @RequestBody(required = true, content = @Content(mediaType = MediaType.MULTIPART_FORM_DATA,
            schema = @Schema(type = SchemaType.OBJECT, requiredProperties = {"sourceLanguage", "targetLanguage"},
                    properties = {
                            @SchemaProperty(name = "file", type = SchemaType.STRING, format = "binary",
                                    description = "Proyecto en .zip"),
                            @SchemaProperty(name = "sourceLanguage", type = SchemaType.STRING,
                                    enumeration = {"cobol", "delphi"}, example = "cobol"),
                            @SchemaProperty(name = "targetLanguage", type = SchemaType.STRING,
                                    enumeration = {"java", "node", "python", "go", "rust"}, example = "java"),
                            @SchemaProperty(name = "projectName", type = SchemaType.STRING, example = "cooperativa"),
                            @SchemaProperty(name = "sampleId", type = SchemaType.STRING,
                                    description = "Proyecto de ejemplo en lugar de file",
                                    example = "cooperativa-cobol"),
                            @SchemaProperty(name = "retain", type = SchemaType.STRING,
                                    enumeration = {"true", "false"},
                                    description = "false: se borra al pasar la ventana corta de retención",
                                    example = "true"),
                            @SchemaProperty(name = "display", type = SchemaType.STRING,
                                    enumeration = {"logger", "stdout"}, defaultValue = "logger",
                                    description = "Salida de DISPLAY y WriteLn en el código generado",
                                    example = "logger")})))
    @APIResponse(responseCode = "202", description = "Proyecto aceptado",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ProjectJob.class),
                    examples = @ExampleObject(name = "terminado", value = ApiExamples.PROJECT)))
    @APIResponse(responseCode = "400", description = "Zip o campos inválidos",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class)))
    @APIResponse(responseCode = "403", description = "El rol auditor no puede crear proyectos")
    @APIResponse(responseCode = "413", description = "El zip supera el límite")
    @APIResponse(responseCode = "429", description = "Límite de peticiones por minuto superado")
    @APIResponse(responseCode = "503", description = "Demasiadas cargas a la vez; reintentar tras Retry-After",
            headers = @Header(name = "Retry-After", description = "Segundos de espera"))
    public Response create(@HeaderParam(HttpHeaders.CONTENT_TYPE) String contentType, byte[] body,
            @HeaderParam(IdempotencyService.HEADER) String idempotencyKey, @Context HttpServerRequest http) {
        String owner = Identities.requireWriter(identities.of(http)).user();
        String key = IdempotencyService.validate(idempotencyKey);
        return MigrationController.accepted(gate.run(() -> service.submit(upload(contentType, body), owner, key)));
    }

    @GET
    @Operation(summary = "Listar proyectos", description = "Más recientes primero, sin archivos generados.")
    @APIResponse(responseCode = "200", description = "Página de proyectos",
            headers = @Header(name = MigrationController.TOTAL_COUNT, description = "Total que cumple el filtro"),
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(type = SchemaType.ARRAY, implementation = ProjectJob.class),
                    examples = @ExampleObject(name = "lista", value = ApiExamples.PROJECT_LIST)))
    public Response list(
            @Parameter(description = "Tamaño de página, 50 por defecto y 200 como máximo", example = "50")
            @QueryParam("limit") String limit,
            @Parameter(description = "Desplazamiento", example = "0") @QueryParam("offset") String offset,
            @Parameter(description = "queued, running, done o failed", example = "done")
            @QueryParam("status") String status,
            @Parameter(description = "all para ver todos los dueños (admin y auditor)")
            @QueryParam("scope") String scope, @Context HttpServerRequest http) {
        Identity identity = identities.of(http);
        Page<ProjectJob> page = Identities.scope(scope, identity) == ReadScope.ALL
                ? service.listAllOwners(limit, offset, status, identity.user())
                : service.list(limit, offset, status, identity.user());
        return Response.ok(page.items()).header(HttpHeaders.CACHE_CONTROL, MigrationController.NO_STORE)
                .header(MigrationController.TOTAL_COUNT, page.total()).build();
    }

    @GET
    @Path("/{id}")
    @Operation(summary = "Detalle de un proyecto",
            description = "Incluye archivos generados, reporte por archivo y grafo de dependencias.")
    @APIResponse(responseCode = "200", description = "Proyecto",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ProjectJob.class),
                    examples = @ExampleObject(name = "terminado", value = ApiExamples.PROJECT)))
    @APIResponse(responseCode = "304", description = "If-None-Match coincide con el ETag")
    @APIResponse(responseCode = "404", description = "No existe o es de otro dueño",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "no-existe", value = ApiExamples.PROJECT_NOT_FOUND)))
    public Response detail(
            @Parameter(description = "Id del proyecto", example = "P20261205-1a2b3c4d5e6f7a8b")
            @PathParam("id") String id, @HeaderParam(HttpHeaders.IF_NONE_MATCH) String ifNoneMatch,
            @QueryParam("scope") String scope, @Context HttpServerRequest http) {
        Identity identity = identities.of(http);
        boolean all = Identities.scope(scope, identity) == ReadScope.ALL;
        CachedBody cached = all ? service.detailAnyOwner(id, identity.user()) : service.detail(id, identity.user());
        return MigrationController.respond(cached, ifNoneMatch, all);
    }

    @POST
    @Path("/{id}/remigrate")
    @RateLimited
    @Consumes(MediaType.APPLICATION_JSON)
    @Operation(summary = "Migrar un proyecto a otro lenguaje",
            description = "Crea un proyecto nuevo con los mismos archivos fuente, el mismo origen y el mismo nombre "
                    + "del original, pero con otro destino, sin volver a subir el zip. Sirve también para proyectos "
                    + "creados desde un ejemplo. Aplica las mismas reglas de acceso que el detalle (scope=all para "
                    + "admin) y el proyecto nuevo queda a nombre de quien lo pide.")
    @RequestBody(required = true, content = @Content(mediaType = MediaType.APPLICATION_JSON,
            schema = @Schema(implementation = RemigrateRequest.class),
            examples = @ExampleObject(name = "a-node", value = ApiExamples.REMIGRATE_REQUEST)))
    @APIResponse(responseCode = "202", description = "Proyecto nuevo aceptado",
            headers = @Header(name = IdempotencyService.REPLAYED_HEADER,
                    description = "true si la misma Idempotency-Key ya había creado este proyecto"),
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ProjectJob.class),
                    examples = @ExampleObject(name = "encolado", value = ApiExamples.REMIGRATED)))
    @APIResponse(responseCode = "400", description = "Destino inválido o igual al del original",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "mismo-destino", value = ApiExamples.SAME_TARGET)))
    @APIResponse(responseCode = "403", description = "El rol auditor no puede crear proyectos")
    @APIResponse(responseCode = "404", description = "No existe o es de otro dueño",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "no-existe", value = ApiExamples.PROJECT_NOT_FOUND)))
    @APIResponse(responseCode = "409", description = "Idempotency-Key en proceso")
    @APIResponse(responseCode = "422", description = "Idempotency-Key reutilizada con otro cuerpo")
    @APIResponse(responseCode = "429", description = "Límite de peticiones por minuto superado")
    @APIResponse(responseCode = "503", description = "Demasiadas cargas a la vez; reintentar tras Retry-After",
            headers = @Header(name = "Retry-After", description = "Segundos de espera"))
    public Response remigrate(
            @Parameter(description = "Id del proyecto original", example = "P20261205-1a2b3c4d5e6f7a8b")
            @PathParam("id") String id, RemigrateRequest request,
            @Parameter(description = "all para partir de un proyecto de otro dueño (admin)")
            @QueryParam("scope") String scope,
            @Parameter(description = "Clave opcional para reintentar sin duplicar el proyecto")
            @HeaderParam(IdempotencyService.HEADER) String idempotencyKey, @Context HttpServerRequest http) {
        Identity identity = Identities.requireWriter(identities.of(http));
        boolean all = Identities.scope(scope, identity) == ReadScope.ALL;
        String key = IdempotencyService.validate(idempotencyKey);
        String target = request == null ? null : request.targetLanguage();
        return MigrationController.accepted(
                gate.run(() -> service.remigrate(id, target, identity.user(), all, key)));
    }

    @GET
    @Path("/{id}/download")
    @Produces({ZIP, MediaType.APPLICATION_JSON})
    @Operation(summary = "Descargar el proyecto traducido", description = "Zip con el código generado y el reporte, "
            + "los fuentes originales en legacy/ y los archivos de datos del zip subido en su ruta original.")
    @APIResponse(responseCode = "200", description = "Zip",
            headers = @Header(name = "Content-Disposition", description = "attachment con el nombre del zip"),
            content = @Content(mediaType = ZIP, schema = @Schema(type = SchemaType.STRING, format = "binary")))
    @APIResponse(responseCode = "404", description = "No existe, es de otro dueño o aún no termina",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class)))
    public Response download(@PathParam("id") String id, @QueryParam("scope") String scope,
            @Context HttpServerRequest http) {
        Identity identity = identities.of(http);
        ProjectDownload download = Identities.scope(scope, identity) == ReadScope.ALL
                ? service.downloadAnyOwner(id)
                : service.download(id, identity.user());
        return Response.ok(download.zip(), ZIP)
                .header("Content-Disposition", "attachment; filename=\"" + download.fileName() + "\"")
                .header(HttpHeaders.CACHE_CONTROL, MigrationController.NO_STORE)
                .build();
    }

    static ProjectUpload upload(String contentType, byte[] body) {
        MultipartForm form = MultipartForm.parse(contentType, body, FILE_FIELDS, TEXT_FIELDS);
        MultipartForm.Part file = form.part("file");
        return new ProjectUpload(
                form.field("sourceLanguage"),
                form.field("targetLanguage"),
                form.field("projectName"),
                file == null ? null : file.fileName(),
                file == null ? null : file.data(),
                form.field("sampleId"),
                form.field("retain"),
                form.field("display"));
    }
}
