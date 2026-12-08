package pro.juferoga.migrador.exception;

public class ForbiddenException extends RuntimeException {

    public static final String DEFAULT_CODE = "forbidden";

    private final String code;

    public ForbiddenException(String message) {
        this(DEFAULT_CODE, message);
    }

    public ForbiddenException(String code, String message) {
        super(message);
        this.code = code;
    }

    public String code() {
        return code;
    }
}
