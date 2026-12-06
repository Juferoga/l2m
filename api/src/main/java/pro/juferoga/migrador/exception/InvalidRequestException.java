package pro.juferoga.migrador.exception;

import java.util.List;

public class InvalidRequestException extends RuntimeException {

    private final List<String> details;

    public InvalidRequestException(String message, List<String> details) {
        super(message);
        this.details = List.copyOf(details);
    }

    public InvalidRequestException(String detail) {
        this("La solicitud no es valida", List.of(detail));
    }

    public List<String> details() {
        return details;
    }
}
