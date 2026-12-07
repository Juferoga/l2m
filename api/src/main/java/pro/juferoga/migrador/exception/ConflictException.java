package pro.juferoga.migrador.exception;

public class ConflictException extends RuntimeException {

    public static final String DEFAULT_CODE = "conflict";

    private final String code;

    public ConflictException(String message) {
        this(DEFAULT_CODE, message);
    }

    public ConflictException(String code, String message) {
        super(message);
        this.code = code;
    }

    public String code() {
        return code;
    }
}
