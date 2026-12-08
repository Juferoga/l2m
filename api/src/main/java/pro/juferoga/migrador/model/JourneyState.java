package pro.juferoga.migrador.model;

public record JourneyState(String key, int version, JourneyStatus status, int step) {

    public static JourneyState of(String key, UserJourney journey) {
        return new JourneyState(key, journey.version(), journey.status(), journey.stepReached());
    }
}
