package pro.juferoga.migrador.exception;

public class IdempotencyConflictException extends RuntimeException {

    public IdempotencyConflictException(Throwable cause) {
        super("La llave de idempotencia ya esta en uso", cause);
    }
}
