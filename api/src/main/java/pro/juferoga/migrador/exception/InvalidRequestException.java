package pro.juferoga.migrador.exception;

import java.util.List;

public class InvalidRequestException extends RuntimeException {

    public static final String VALIDATION_ERROR = "validation_error";

    private final String code;
    private final List<String> details;

    public InvalidRequestException(String code, String message, List<String> details) {
        super(message);
        this.code = code;
        this.details = List.copyOf(details);
    }

    public InvalidRequestException(String message, List<String> details) {
        this(VALIDATION_ERROR, message, details);
    }

    public InvalidRequestException(String detail) {
        this("La solicitud no es valida", List.of(detail));
    }

    public String code() {
        return code;
    }

    public List<String> details() {
        return details;
    }
}
