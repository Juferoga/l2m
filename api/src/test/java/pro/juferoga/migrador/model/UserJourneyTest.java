package pro.juferoga.migrador.model;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertSame;

import java.time.Instant;
import org.junit.jupiter.api.Test;

class UserJourneyTest {

    private static final Instant START = Instant.parse("2026-12-08T10:00:00Z");
    private static final Instant LATER = START.plusSeconds(30);

    private static UserJourney apply(UserJourney current, int version, String action, int step, Instant at) {
        return UserJourney.apply(current, version, new JourneyEvent(step, action), at);
    }

    @Test
    void startedCreatesTheRowAndStepsOnlyMoveForward() {
        UserJourney started = apply(null, 1, "started", 0, START);
        assertEquals(new UserJourney(1, JourneyStatus.STARTED, 0, START, START, null), started);
        UserJourney third = apply(started, 1, "step", 3, LATER);
        assertEquals(3, third.stepReached());
        assertEquals(LATER, third.updatedAt());
        assertSame(third, apply(third, 1, "step", 2, LATER.plusSeconds(1)));
        assertSame(third, apply(third, 1, "started", 0, LATER.plusSeconds(1)));
    }

    @Test
    void completedAndSkippedAreTerminalWithinAVersion() {
        UserJourney started = apply(null, 1, "started", 0, START);
        UserJourney completed = apply(started, 1, "completed", 4, LATER);
        assertEquals(new UserJourney(1, JourneyStatus.COMPLETED, 4, START, LATER, LATER), completed);
        for (String action : new String[] {"started", "step", "skipped", "completed", "replayed"}) {
            assertSame(completed, apply(completed, 1, action, 6, LATER.plusSeconds(5)), action);
        }
        UserJourney skipped = apply(apply(started, 1, "step", 2, START), 1, "skipped", 1, LATER);
        assertEquals(JourneyStatus.SKIPPED, skipped.status());
        assertEquals(2, skipped.stepReached());
        assertEquals(LATER, skipped.finishedAt());
    }

    @Test
    void aNewerVersionRestartsAndAnOlderOneIsIgnored() {
        UserJourney completed = apply(apply(null, 1, "started", 0, START), 1, "completed", 4, START);
        UserJourney restarted = apply(completed, 2, "started", 0, LATER);
        assertEquals(new UserJourney(2, JourneyStatus.STARTED, 0, LATER, LATER, null), restarted);
        assertSame(restarted, apply(restarted, 1, "completed", 4, LATER));
        assertSame(completed, apply(completed, 2, "step", 1, LATER));
        assertEquals(new UserJourney(3, JourneyStatus.SKIPPED, 1, LATER, LATER, LATER),
                apply(completed, 3, "skipped", 1, LATER));
    }

    @Test
    void replaysAndStepsWithoutARowChangeNothing() {
        assertNull(apply(null, 1, "replayed", 0, START));
        assertNull(apply(null, 1, "step", 2, START));
        assertEquals(new UserJourney(1, JourneyStatus.COMPLETED, 4, START, START, START),
                apply(null, 1, "completed", 4, START));
        UserJourney started = apply(null, 1, "started", 0, START);
        assertSame(started, apply(started, 1, "replayed", 3, LATER));
    }

    @Test
    void statusesAndActionsReadTheirWireValues() {
        assertEquals("skipped", JourneyStatus.of("skipped").value());
        assertEquals(JourneyAction.REPLAYED, JourneyAction.of("replayed"));
        assertEquals("step", JourneyAction.STEP.value());
    }
}
