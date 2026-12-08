package pro.juferoga.migrador.model;

import jakarta.validation.Valid;
import jakarta.validation.constraints.Max;
import jakarta.validation.constraints.Min;
import jakarta.validation.constraints.NotNull;
import jakarta.validation.constraints.Size;
import java.util.List;

public record JourneyBatch(
        @NotNull @Min(1) @Max(999) Integer version,
        @NotNull @Size(min = 1, max = 20) List<@Valid @NotNull JourneyEvent> events,
        Boolean measure) {

    public JourneyBatch(Integer version, List<JourneyEvent> events) {
        this(version, events, null);
    }

    public boolean measured() {
        return !Boolean.FALSE.equals(measure);
    }
}
