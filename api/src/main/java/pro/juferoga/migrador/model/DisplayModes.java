package pro.juferoga.migrador.model;

import java.util.List;
import pro.juferoga.migrador.exception.InvalidRequestException;

public final class DisplayModes {

    public static final String LOGGER = "logger";
    public static final String STDOUT = "stdout";
    public static final List<String> VALUES = List.of(LOGGER, STDOUT);
    public static final String INVALID = "invalid_display";

    private DisplayModes() {
    }

    public static String require(String value) {
        String mode = value == null ? "" : value.strip();
        if (mode.isEmpty()) {
            return LOGGER;
        }
        if (!VALUES.contains(mode)) {
            throw new InvalidRequestException(INVALID, "La salida de DISPLAY no es valida",
                    List.of("display: debe ser " + String.join(" | ", VALUES)));
        }
        return mode;
    }
}
