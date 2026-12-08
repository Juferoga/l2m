package pro.juferoga.migrador.model;

import com.fasterxml.jackson.annotation.JsonInclude;

public record Journeys(@JsonInclude(JsonInclude.Include.ALWAYS) JourneyState tour) {
}
