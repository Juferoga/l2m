package pro.juferoga.migrador.model;

import com.fasterxml.jackson.annotation.JsonValue;
import java.util.Locale;

public enum SurveyOutcome {
    ANSWERED,
    DISMISSED;

    public static final String PATTERN = "answered|dismissed";

    @JsonValue
    public String value() {
        return name().toLowerCase(Locale.ROOT);
    }

    public static SurveyOutcome of(String text) {
        return valueOf(text.toUpperCase(Locale.ROOT));
    }
}
