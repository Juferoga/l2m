package pro.juferoga.migrador.exception;

import java.util.List;

public class UploadRejectedException extends RuntimeException {

    private final int status;
    private final String error;
    private final String reason;
    private final List<String> details;

    public UploadRejectedException(int status, String error, String reason, String message, List<String> details) {
        super(message);
        this.status = status;
        this.error = error;
        this.reason = reason;
        this.details = List.copyOf(details);
    }

    public static UploadRejectedException archive(String reason, String detail) {
        return new UploadRejectedException(400, "invalid_archive", reason, "El zip no es valido", List.of(detail));
    }

    public static UploadRejectedException tooLarge(String reason, String detail) {
        return new UploadRejectedException(413, "payload_too_large", reason, "El zip supera el tamano permitido",
                List.of(detail));
    }

    public static UploadRejectedException multipart(String detail) {
        return new UploadRejectedException(400, "invalid_multipart", "multipart_invalid",
                "El formulario multipart no es valido", List.of(detail));
    }

    public int status() {
        return status;
    }

    public String error() {
        return error;
    }

    public String reason() {
        return reason;
    }

    public List<String> details() {
        return details;
    }
}
