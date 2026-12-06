package pro.juferoga.migrador.model;

import com.fasterxml.jackson.annotation.JsonValue;
import java.util.Locale;
import java.util.Optional;

public enum Role {
    ADMIN,
    MIGRADOR,
    AUDITOR;

    @JsonValue
    public String value() {
        return name().toLowerCase(Locale.ROOT);
    }

    public static Optional<Role> parse(String text) {
        if (text == null) {
            return Optional.empty();
        }
        String value = text.strip().toLowerCase(Locale.ROOT);
        for (Role role : values()) {
            if (role.value().equals(value)) {
                return Optional.of(role);
            }
        }
        return Optional.empty();
    }

    public boolean canWrite() {
        return this == ADMIN || this == MIGRADOR;
    }

    public boolean canReadAll() {
        return this == ADMIN || this == AUDITOR;
    }
}
