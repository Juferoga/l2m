package pro.juferoga.migrador.model;

import java.time.Instant;

public record UserJourney(int version, JourneyStatus status, int stepReached, Instant startedAt, Instant updatedAt,
        Instant finishedAt) {

    public static UserJourney apply(UserJourney current, int version, JourneyEvent event, Instant now) {
        boolean fresh = current == null || current.version < version;
        if (!fresh && current.version > version) {
            return current;
        }
        int step = event.step();
        return switch (JourneyAction.of(event.action())) {
            case STARTED -> fresh ? new UserJourney(version, JourneyStatus.STARTED, step, now, now, null) : current;
            case STEP -> fresh || current.status.finished() ? current : current.reach(step, now);
            case COMPLETED -> fresh ? finished(version, JourneyStatus.COMPLETED, step, now)
                    : current.finish(JourneyStatus.COMPLETED, step, now);
            case SKIPPED -> fresh ? finished(version, JourneyStatus.SKIPPED, step, now)
                    : current.finish(JourneyStatus.SKIPPED, step, now);
            case REPLAYED -> current;
        };
    }

    private static UserJourney finished(int version, JourneyStatus status, int step, Instant now) {
        return new UserJourney(version, status, step, now, now, now);
    }

    private UserJourney reach(int step, Instant now) {
        return step <= stepReached ? this : new UserJourney(version, status, step, startedAt, now, finishedAt);
    }

    private UserJourney finish(JourneyStatus terminal, int step, Instant now) {
        if (status.finished()) {
            return this;
        }
        return new UserJourney(version, terminal, Math.max(stepReached, step), startedAt, now, now);
    }
}
