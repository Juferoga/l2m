package pro.juferoga.migrador.exception;

public class UnauthenticatedException extends RuntimeException {

    public UnauthenticatedException() {
        super("Inicia sesion para usar el API");
    }
}
