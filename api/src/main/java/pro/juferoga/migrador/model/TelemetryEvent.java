package pro.juferoga.migrador.model;

import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.Pattern;
import jakarta.validation.constraints.Size;

public record TelemetryEvent(
        @NotNull @Pattern(regexp = "event|api|vital") String type,
        @Size(max = 60) @Pattern(regexp = "^[A-Za-z0-9_.:-]*$") String name,
        @Size(max = 60) @Pattern(regexp = "^[A-Za-z0-9_./:-]*$") String page,
        @Size(max = 80) @Pattern(regexp = "^[A-Za-z0-9_./:{} -]*$") String route,
        Double value) {
}
