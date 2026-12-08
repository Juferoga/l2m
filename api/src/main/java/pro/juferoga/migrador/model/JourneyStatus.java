package pro.juferoga.migrador.model;

import com.fasterxml.jackson.annotation.JsonValue;
import java.util.Locale;

public enum JourneyStatus {
    STARTED,
    COMPLETED,
    SKIPPED;

    @JsonValue
    public String value() {
        return name().toLowerCase(Locale.ROOT);
    }

    public static JourneyStatus of(String text) {
        return valueOf(text.toUpperCase(Locale.ROOT));
    }

    public boolean finished() {
        return this != STARTED;
    }
}
