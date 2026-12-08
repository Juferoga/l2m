package pro.juferoga.migrador.controller;

import io.smallrye.common.annotation.RunOnVirtualThread;
import io.vertx.core.http.HttpServerRequest;
import jakarta.ws.rs.Consumes;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.POST;
import jakarta.ws.rs.PUT;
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
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.model.ErrorResponse;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.RevealedEmail;
import pro.juferoga.migrador.model.RoleChange;
import pro.juferoga.migrador.model.UserView;
import pro.juferoga.migrador.service.Identities;
import pro.juferoga.migrador.service.UserAdministration;
import pro.juferoga.migrador.web.RevealRateLimited;

@Path("/api/users")
@Produces(MediaType.APPLICATION_JSON)
@RunOnVirtualThread
@Tag(name = "Usuarios", description = "Administración de roles, solo admin")
public class UserController {

    private final UserAdministration administration;
    private final Identities identities;

    public UserController(UserAdministration administration, Identities identities) {
        this.administration = administration;
        this.identities = identities;
    }

    @GET
    @Operation(summary = "Listar usuarios",
            description = "El correo siempre llega ofuscado. q busca por correo o nombre solo si quien llama puede "
                    + "ver correos completos; si no, solo por nombre.")
    @APIResponse(responseCode = "200", description = "Página de usuarios con su actividad y su recorrido",
            headers = @Header(name = MigrationController.TOTAL_COUNT, description = "Total de usuarios del filtro"),
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(type = SchemaType.ARRAY, implementation = UserView.class),
                    examples = @ExampleObject(name = "lista", value = ApiExamples.USER_LIST)))
    @APIResponse(responseCode = "403", description = "Solo un admin puede administrar usuarios")
    public Response list(
            @Parameter(description = "Tamaño de página, 50 por defecto y 200 como máximo", example = "50")
            @QueryParam("limit") String limit,
            @Parameter(description = "Desplazamiento", example = "0") @QueryParam("offset") String offset,
            @Parameter(description = "Texto a buscar", example = "ana") @QueryParam("q") String query,
            @Context HttpServerRequest http) {
        Identity viewer = Identities.requireAdmin(identities.of(http));
        Page<UserView> page = administration.list(viewer, limit, offset, query);
        return Response.ok(page.items())
                .header(HttpHeaders.CACHE_CONTROL, MeController.PRIVATE_NO_STORE)
                .header(MigrationController.TOTAL_COUNT, page.total())
                .build();
    }

    @PUT
    @Path("/{id}/role")
    @Consumes(MediaType.APPLICATION_JSON)
    @Operation(summary = "Cambiar el rol de un usuario",
            description = "id es el id público; por compatibilidad con el front anterior también acepta el correo.")
    @RequestBody(required = true, content = @Content(mediaType = MediaType.APPLICATION_JSON,
            schema = @Schema(implementation = RoleChange.class),
            examples = @ExampleObject(name = "auditor", value = ApiExamples.ROLE_CHANGE)))
    @APIResponse(responseCode = "200", description = "Usuario con el rol nuevo",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = UserView.class),
                    examples = @ExampleObject(name = "usuario", value = ApiExamples.USER)))
    @APIResponse(responseCode = "400", description = "Rol inválido")
    @APIResponse(responseCode = "403", description = "Solo un admin puede administrar usuarios")
    @APIResponse(responseCode = "404", description = "No existe el usuario",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "no-existe", value = ApiExamples.USER_NOT_FOUND)))
    @APIResponse(responseCode = "409", description = "Admin fijado en ADMIN_EMAILS o último admin")
    public Response changeRole(@Parameter(description = "id público del usuario o, por compatibilidad, su correo")
            @PathParam("id") String id, RoleChange change, @Context HttpServerRequest http) {
        Identity actor = Identities.requireAdmin(identities.of(http));
        if (change == null || change.role() == null) {
            throw new InvalidRequestException("role: es obligatorio");
        }
        return Response.ok(administration.changeRole(actor, id, change.role()))
                .header(HttpHeaders.CACHE_CONTROL, MeController.PRIVATE_NO_STORE)
                .build();
    }

    @POST
    @Path("/{id}/reveal")
    @RevealRateLimited
    @Operation(summary = "Ver el correo completo de un usuario",
            description = "Solo para un admin fijado en ADMIN_EMAILS. Cada consulta queda auditada.")
    @APIResponse(responseCode = "200", description = "Correo completo",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = RevealedEmail.class),
                    examples = @ExampleObject(name = "revelado", value = ApiExamples.REVEALED)))
    @APIResponse(responseCode = "403", description = "No es admin, o es un admin no fijado en ADMIN_EMAILS",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class),
                    examples = @ExampleObject(name = "no-fijado", value = ApiExamples.REVEAL_FORBIDDEN)))
    @APIResponse(responseCode = "404", description = "No existe el usuario")
    @APIResponse(responseCode = "429", description = "Límite de consultas por hora superado")
    public Response reveal(@Parameter(description = "id público del usuario") @PathParam("id") String id,
            @Context HttpServerRequest http) {
        Identity actor = Identities.requireAdmin(identities.of(http));
        return Response.ok(administration.reveal(actor, id))
                .header(HttpHeaders.CACHE_CONTROL, MeController.PRIVATE_NO_STORE)
                .build();
    }
}
