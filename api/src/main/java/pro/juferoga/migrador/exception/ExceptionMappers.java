package pro.juferoga.migrador.exception;

import com.fasterxml.jackson.core.JsonLocation;
import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.exc.MismatchedInputException;
import io.micrometer.core.instrument.MeterRegistry;
import jakarta.validation.ConstraintViolation;
import jakarta.validation.ConstraintViolationException;
import jakarta.ws.rs.WebApplicationException;
import jakarta.ws.rs.core.MediaType;
import jakarta.ws.rs.core.Response;
import java.util.List;
import org.jboss.logging.Logger;
import org.jboss.resteasy.reactive.server.ServerExceptionMapper;
import pro.juferoga.migrador.model.ErrorResponse;

public class ExceptionMappers {

    public static final String REJECTED_METRIC = "migrador.request.rejected";

    private static final Logger LOG = Logger.getLogger(ExceptionMappers.class);

    private final MeterRegistry registry;

    public ExceptionMappers(MeterRegistry registry) {
        this.registry = registry;
    }

    @ServerExceptionMapper
    public Response invalidRequest(InvalidRequestException exception) {
        reject("validation");
        return respond(400, new ErrorResponse("validation_error", exception.getMessage(), exception.details()));
    }

    @ServerExceptionMapper
    public Response payloadTooLarge(PayloadTooLargeException exception) {
        reject("too_large");
        return respond(413, ErrorResponse.of("payload_too_large", exception.getMessage()));
    }

    @ServerExceptionMapper
    public Response uploadRejected(UploadRejectedException exception) {
        reject(exception.reason());
        return respond(exception.status(),
                new ErrorResponse(exception.error(), exception.getMessage(), exception.details()));
    }

    @ServerExceptionMapper
    public Response busy(ServiceBusyException exception) {
        reject("busy");
        return Response.status(503).type(MediaType.APPLICATION_JSON)
                .header("Retry-After", exception.retryAfterSeconds())
                .entity(ErrorResponse.of("busy", exception.getMessage()))
                .build();
    }

    @ServerExceptionMapper
    public Response conflict(ConflictException exception) {
        return respond(409, ErrorResponse.of(exception.code(), exception.getMessage()));
    }

    @ServerExceptionMapper
    public Response unauthenticated(UnauthenticatedException exception) {
        reject("unauthenticated");
        return respond(401, ErrorResponse.of("unauthenticated", exception.getMessage()));
    }

    @ServerExceptionMapper
    public Response forbidden(ForbiddenException exception) {
        reject("forbidden");
        return respond(403, ErrorResponse.of(exception.code(), exception.getMessage()));
    }

    @ServerExceptionMapper
    public Response notFound(NotFoundException exception) {
        return respond(404, ErrorResponse.of(exception.code(), exception.getMessage()));
    }

    @ServerExceptionMapper
    public Response constraintViolation(ConstraintViolationException exception) {
        reject("validation");
        List<String> details = exception.getConstraintViolations().stream()
                .map(ExceptionMappers::describe)
                .sorted()
                .toList();
        return respond(400, new ErrorResponse("validation_error", "La solicitud no es valida", details));
    }

    @ServerExceptionMapper
    public Response invalidJson(JsonProcessingException exception) {
        reject("invalid_json");
        JsonLocation location = exception.getLocation();
        List<String> details = location == null ? List.of()
                : List.of("linea " + location.getLineNr() + ", columna " + location.getColumnNr());
        return respond(400, new ErrorResponse("invalid_json", "El cuerpo no es un JSON valido para esta ruta", details));
    }

    @ServerExceptionMapper
    public Response mismatchedInput(MismatchedInputException exception) {
        return invalidJson(exception);
    }

    @ServerExceptionMapper
    public Response dataAccess(DataAccessException exception) {
        LOG.error(exception.getMessage(), exception);
        return respond(503, ErrorResponse.of("unavailable", "Base de datos no disponible"));
    }

    @ServerExceptionMapper
    public Response queueUnavailable(QueueUnavailableException exception) {
        LOG.error(exception.getMessage(), exception);
        return respond(503, ErrorResponse.of("unavailable", "Cola de trabajos no disponible"));
    }

    @ServerExceptionMapper
    public Response webApplication(WebApplicationException exception) {
        JsonProcessingException json = jsonCause(exception);
        if (json != null) {
            return invalidJson(json);
        }
        int status = exception.getResponse() == null ? 500 : exception.getResponse().getStatus();
        if (status == 413) {
            reject("too_large");
        }
        String code = status >= 500 ? "internal_error" : "http_" + status;
        String reason = Response.Status.fromStatusCode(status) == null ? "Error"
                : Response.Status.fromStatusCode(status).getReasonPhrase();
        return respond(status, ErrorResponse.of(code, reason));
    }

    @ServerExceptionMapper
    public Response unexpected(Exception exception) {
        LOG.error("Error no controlado", exception);
        return respond(500, ErrorResponse.of("internal_error", "Error interno"));
    }

    private void reject(String reason) {
        registry.counter(REJECTED_METRIC, "reason", reason).increment();
    }

    private static Response respond(int status, ErrorResponse body) {
        return Response.status(status).type(MediaType.APPLICATION_JSON).entity(body).build();
    }

    private static JsonProcessingException jsonCause(Throwable exception) {
        Throwable current = exception.getCause();
        for (int depth = 0; current != null && depth < 5; depth++) {
            if (current instanceof JsonProcessingException json) {
                return json;
            }
            current = current.getCause();
        }
        return null;
    }

    private static String describe(ConstraintViolation<?> violation) {
        String path = violation.getPropertyPath().toString();
        int dot = path.indexOf('.', path.indexOf('.') + 1);
        String field = dot > 0 ? path.substring(dot + 1) : path;
        return field + ": " + violation.getMessage();
    }
}
