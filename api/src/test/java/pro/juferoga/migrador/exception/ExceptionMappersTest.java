package pro.juferoga.migrador.exception;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.ObjectMapper;
import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import jakarta.ws.rs.BadRequestException;
import jakarta.ws.rs.NotSupportedException;
import jakarta.ws.rs.core.Response;
import java.sql.SQLException;
import java.util.List;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.DisplayModes;
import pro.juferoga.migrador.model.ErrorResponse;

class ExceptionMappersTest {

    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private final ExceptionMappers mappers = new ExceptionMappers(registry);

    @Test
    void validationIs400WithDetailsAndCounted() {
        Response response = mappers.invalidRequest(new InvalidRequestException("La solicitud no es valida",
                List.of("code: no puede estar vacio")));
        assertEquals(400, response.getStatus());
        ErrorResponse body = (ErrorResponse) response.getEntity();
        assertEquals("validation_error", body.error());
        assertEquals(List.of("code: no puede estar vacio"), body.details());
        assertEquals(1.0, rejected("validation"));
    }

    @Test
    void invalidDisplayIs400WithItsOwnCode() {
        Response response = mappers.invalidRequest(new InvalidRequestException(DisplayModes.INVALID,
                "La salida de DISPLAY no es valida", List.of("display: debe ser logger | stdout")));
        assertEquals(400, response.getStatus());
        assertEquals("invalid_display", ((ErrorResponse) response.getEntity()).error());
        assertEquals(1.0, rejected("validation"));
    }

    @Test
    void tooLargeIs413AndCounted() {
        Response response = mappers.payloadTooLarge(new PayloadTooLargeException("code supera 64 KiB"));
        assertEquals(413, response.getStatus());
        assertEquals("payload_too_large", ((ErrorResponse) response.getEntity()).error());
        assertEquals(1.0, rejected("too_large"));
    }

    @Test
    void invalidJsonDoesNotEchoInput() {
        String secret = "SECRETO-1234";
        JsonProcessingException exception = assertThrowsJson("{\"code\": " + secret + "}");
        Response response = mappers.invalidJson(exception);
        assertEquals(400, response.getStatus());
        ErrorResponse body = (ErrorResponse) response.getEntity();
        assertEquals("invalid_json", body.error());
        assertFalse(body.message().contains(secret));
        body.details().forEach(detail -> assertFalse(detail.contains(secret)));
        assertEquals(1.0, rejected("invalid_json"));
    }

    @Test
    void unexpectedErrorsHideInternals() {
        Response response = mappers.unexpected(new IllegalStateException("password=hunter2 at Foo.bar(Foo.java:1)"));
        assertEquals(500, response.getStatus());
        ErrorResponse body = (ErrorResponse) response.getEntity();
        assertEquals("internal_error", body.error());
        assertFalse(body.message().contains("hunter2"));
        assertTrue(body.details().isEmpty());
    }

    @Test
    void infrastructureFailuresAre503() {
        assertEquals(503, mappers.dataAccess(new DataAccessException("x", new SQLException("boom"))).getStatus());
        assertEquals(503, mappers.queueUnavailable(new QueueUnavailableException("x", null)).getStatus());
    }

    @Test
    void webApplicationKeepsStatus() {
        Response response = mappers.webApplication(new NotSupportedException());
        assertEquals(415, response.getStatus());
        assertEquals("http_415", ((ErrorResponse) response.getEntity()).error());
    }

    @Test
    void wrappedJsonErrorsAreInvalidJson() {
        JsonProcessingException cause = assertThrowsJson("{\"code\": SECRETO}");
        Response response = mappers.webApplication(new BadRequestException(cause));
        assertEquals(400, response.getStatus());
        assertEquals("invalid_json", ((ErrorResponse) response.getEntity()).error());
        assertEquals(1.0, rejected("invalid_json"));
    }

    @Test
    void rejectedArchiveUsesItsStatusAndReason() {
        Response response = mappers.uploadRejected(UploadRejectedException.archive("zip_symlink",
                "entrada 2 (link.cbl): enlace simbolico"));
        assertEquals(400, response.getStatus());
        ErrorResponse body = (ErrorResponse) response.getEntity();
        assertEquals("invalid_archive", body.error());
        assertEquals(List.of("entrada 2 (link.cbl): enlace simbolico"), body.details());
        assertEquals(1.0, rejected("zip_symlink"));

        Response tooLarge = mappers.uploadRejected(UploadRejectedException.tooLarge("zip_too_large", "file: 5 MiB"));
        assertEquals(413, tooLarge.getStatus());
        assertEquals(1.0, rejected("zip_too_large"));
    }

    @Test
    void conflictIs409() {
        Response response = mappers.conflict(new ConflictException("El proyecto no esta terminado"));
        assertEquals(409, response.getStatus());
        assertEquals("conflict", ((ErrorResponse) response.getEntity()).error());
    }

    @Test
    void notFoundIs404() {
        assertEquals(404, mappers.notFound(new NotFoundException("No existe")).getStatus());
    }

    private double rejected(String reason) {
        return registry.counter(ExceptionMappers.REJECTED_METRIC, "reason", reason).count();
    }

    private static JsonProcessingException assertThrowsJson(String json) {
        try {
            new ObjectMapper().readTree(json);
        } catch (JsonProcessingException exception) {
            return exception;
        }
        throw new AssertionError("se esperaba JSON invalido");
    }
}
