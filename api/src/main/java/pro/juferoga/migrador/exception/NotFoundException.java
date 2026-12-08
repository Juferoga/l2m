package pro.juferoga.migrador.exception;

public class NotFoundException extends RuntimeException {

    public static final String DEFAULT_CODE = "not_found";

    private final String code;

    public NotFoundException(String message) {
        this(DEFAULT_CODE, message);
    }

    public NotFoundException(String code, String message) {
        super(message);
        this.code = code;
    }

    public String code() {
        return code;
    }
}
