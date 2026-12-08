package pro.juferoga.migrador.model;

import jakarta.validation.Valid;
import jakarta.validation.constraints.Max;
import jakarta.validation.constraints.Min;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.Size;
import java.util.List;

public record JourneyBatch(
        @NotNull @Min(1) @Max(999) Integer version,
        @NotNull @Size(min = 1, max = 20) List<@Valid @NotNull JourneyEvent> events) {
}
