package pro.juferoga.migrador.model;

import java.util.Locale;

public enum JourneyAction {
    STARTED,
    STEP,
    COMPLETED,
    SKIPPED,
    REPLAYED;

    public static final String PATTERN = "started|step|completed|skipped|replayed";

    public String value() {
        return name().toLowerCase(Locale.ROOT);
    }

    public static JourneyAction of(String text) {
        return valueOf(text.toUpperCase(Locale.ROOT));
    }
}
