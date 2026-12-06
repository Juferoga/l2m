package pro.juferoga.migrador.controller;

import io.smallrye.common.annotation.RunOnVirtualThread;
import io.vertx.core.http.HttpServerRequest;
import jakarta.ws.rs.Consumes;
import jakarta.ws.rs.GET;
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
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.RoleChange;
import pro.juferoga.migrador.model.UserView;
import pro.juferoga.migrador.service.Identities;
import pro.juferoga.migrador.service.UserDirectory;

@Path("/api/users")
@Produces(MediaType.APPLICATION_JSON)
@RunOnVirtualThread
@Tag(name = "Usuarios", description = "Administración de roles, solo admin")
public class UserController {

    private final UserDirectory directory;
    private final Identities identities;

    public UserController(UserDirectory directory, Identities identities) {
        this.directory = directory;
        this.identities = identities;
    }

    @GET
    @Operation(summary = "Listar usuarios")
    public Response list(@QueryParam("limit") String limit, @QueryParam("offset") String offset,
            @QueryParam("q") String query, @Context HttpServerRequest http) {
        Identities.requireAdmin(identities.of(http));
        Page<UserView> page = directory.list(limit, offset, query);
        return Response.ok(page.items())
                .header(HttpHeaders.CACHE_CONTROL, MeController.PRIVATE_NO_STORE)
                .header(MigrationController.TOTAL_COUNT, page.total())
                .build();
    }

    @PUT
    @Path("/{email}/role")
    @Consumes(MediaType.APPLICATION_JSON)
    @Operation(summary = "Cambiar el rol de un usuario")
    public Response changeRole(@PathParam("email") String email, RoleChange change, @Context HttpServerRequest http) {
        Identity actor = Identities.requireAdmin(identities.of(http));
        if (change == null || change.role() == null) {
            throw new InvalidRequestException("role: es obligatorio");
        }
        return Response.ok(directory.changeRole(actor.user(), email, change.role()))
                .header(HttpHeaders.CACHE_CONTROL, MeController.PRIVATE_NO_STORE)
                .build();
    }
}
