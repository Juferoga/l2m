package pro.juferoga.migrador.model;

import jakarta.validation.Valid;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.Size;
import java.util.List;

public record TelemetryBatch(@NotNull @Size(max = 100) List<@Valid @NotNull TelemetryEvent> events) {
}
