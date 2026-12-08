package pro.juferoga.migrador.model;

import jakarta.validation.constraints.Max;
import jakarta.validation.constraints.Min;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.Pattern;

public record JourneyEvent(
        @NotNull @Min(0) @Max(50) Integer step,
        @NotNull @Pattern(regexp = JourneyAction.PATTERN) String action) {
}
