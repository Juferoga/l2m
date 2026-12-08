package pro.juferoga.migrador.controller;

import io.smallrye.common.annotation.RunOnVirtualThread;
import jakarta.ws.rs.GET;
import jakarta.ws.rs.Path;
import jakarta.ws.rs.PathParam;
import jakarta.ws.rs.Produces;
import jakarta.ws.rs.core.HttpHeaders;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import org.eclipse.microprofile.openapi.annotations.Operation;
import org.eclipse.microprofile.openapi.annotations.enums.SchemaType;
import org.eclipse.microprofile.openapi.annotations.headers.Header;
import org.eclipse.microprofile.openapi.annotations.media.Content;
import org.eclipse.microprofile.openapi.annotations.media.Schema;
import org.eclipse.microprofile.openapi.annotations.responses.APIResponse;
import org.eclipse.microprofile.openapi.annotations.tags.Tag;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.ErrorResponse;
import pro.juferoga.migrador.model.ProjectDownload;
import pro.juferoga.migrador.service.CatalogService;
import pro.juferoga.migrador.service.ProjectSampleCatalog;

@Path("/api/samples")
@RunOnVirtualThread
@Tag(name = "Catálogo")
public class SampleController {

    static final String NOT_DOWNLOADABLE = "sample_not_downloadable";
    static final String ZIP_CACHE = "private, max-age=3600";

    private final CatalogService catalog;
    private final ProjectSampleCatalog projects;

    public SampleController(CatalogService catalog, ProjectSampleCatalog projects) {
        this.catalog = catalog;
        this.projects = projects;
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
    @Operation(summary = "Proyectos de ejemplo", description = "Catálogo del worker con los metadatos de "
            + "samples/project-meta.json por id: nivel, cobertura por destino, estado, motor, fecha y, en los del "
            + "corpus, github. descargable es true solo en los de la casa.")
    public Response projectSamples() {
        return Response.ok(projects.list(), MediaType.APPLICATION_JSON)
                .header(HttpHeaders.CACHE_CONTROL, "public, max-age=60")
                .build();
    }

    @GET
    @Path("/projects/{id}/zip")
    @Produces({ProjectController.ZIP, MediaType.APPLICATION_JSON})
    @Operation(summary = "Descargar un proyecto de ejemplo de la casa", description = "Zip armado en memoria con "
            + "los archivos del ejemplo y un README.txt, hasta 1 MiB. Los del corpus no se redistribuyen: se "
            + "enlazan a GitHub fijados al commit.")
    @APIResponse(responseCode = "200", description = "Zip",
            headers = @Header(name = "Content-Disposition", description = "attachment; filename=\"<id>.zip\""),
            content = @Content(mediaType = ProjectController.ZIP,
                    schema = @Schema(type = SchemaType.STRING, format = "binary")))
    @APIResponse(responseCode = "404", description = "No existe o es del corpus",
            content = @Content(mediaType = MediaType.APPLICATION_JSON,
                    schema = @Schema(implementation = ErrorResponse.class)))
    public Response projectSampleZip(@PathParam("id") String id) {
        ProjectDownload download = projects.houseZip(id).orElseThrow(() -> new NotFoundException(NOT_DOWNLOADABLE,
                "El ejemplo no existe o no se puede descargar"));
        return Response.ok(download.zip(), ProjectController.ZIP)
                .header("Content-Disposition", "attachment; filename=\"" + download.fileName() + "\"")
                .header(HttpHeaders.CACHE_CONTROL, ZIP_CACHE)
                .build();
    }
}
