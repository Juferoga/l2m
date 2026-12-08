package pro.juferoga.migrador.model;

import java.util.List;

public record JourneySummary(String key, int version, long users, long started, long completed, long skipped,
        List<JourneyStepCount> steps, List<JourneyActivation> activation) {
}
