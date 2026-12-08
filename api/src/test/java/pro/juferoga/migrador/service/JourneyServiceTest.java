package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.time.Clock;
import java.time.Instant;
import java.time.ZoneOffset;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.exception.UnauthenticatedException;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.JourneyActivation;
import pro.juferoga.migrador.model.JourneyBatch;
import pro.juferoga.migrador.model.JourneyEvent;
import pro.juferoga.migrador.model.JourneyState;
import pro.juferoga.migrador.model.JourneyStatus;
import pro.juferoga.migrador.model.JourneyStepCount;
import pro.juferoga.migrador.model.JourneySummary;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.JourneyRepository;

class JourneyServiceTest {

    private static final Instant NOW = Instant.parse("2026-12-08T10:00:00.123456Z");
    private static final Identity ANA = new Identity("ana@ejemplo.test", Role.MIGRADOR, true, "Ana");
    private static final Identity LUIS = new Identity("luis@ejemplo.test", Role.AUDITOR, true, null);

    private final H2Database database = H2Database.create();
    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private final JourneyRepository repository = new JourneyRepository(database.dataSource());
    private final JourneyService service = new JourneyService(repository, registry, Clock.fixed(NOW, ZoneOffset.UTC));

    private static JourneyBatch batch(int version, JourneyEvent... events) {
        return new JourneyBatch(version, List.of(events));
    }

    @Test
    void recordsTheTourAndCountsEachAction() {
        service.record(ANA, "principal", batch(1, new JourneyEvent(0, "started"), new JourneyEvent(1, "step"),
                new JourneyEvent(2, "step")));
        assertEquals(new JourneyState("principal", 1, JourneyStatus.STARTED, 2), service.tour(ANA));
        assertEquals(2.0, registry.counter(JourneyService.EVENTS_METRIC, "kind", "tour", "key", "principal",
                "action", "step").count());
        assertEquals(NOW.truncatedTo(ChronoUnit.MILLIS), repository.find(ANA.user(), "tour", "principal").orElseThrow()
                .startedAt());
        assertNull(service.tour(LUIS));
    }

    @Test
    void withoutMeasurementTheStateIsKeptButNothingIsCounted() {
        service.record(ANA, "principal", new JourneyBatch(1, List.of(new JourneyEvent(0, "started"),
                new JourneyEvent(3, "skipped")), false));
        assertEquals(new JourneyState("principal", 1, JourneyStatus.SKIPPED, 3), service.tour(ANA));
        assertEquals(0, database.count("SELECT COUNT(*) FROM journey_event"));
        assertEquals(0.0, registry.counter(JourneyService.EVENTS_METRIC, "kind", "tour", "key", "principal",
                "action", "skipped").count());
    }

    @Test
    void anonymousCallersAndUnknownToursAreRejected() {
        Identity anonymous = new Identity("anonymous", Role.MIGRADOR, false, null);
        JourneyBatch started = batch(1, new JourneyEvent(0, "started"));
        assertThrows(UnauthenticatedException.class, () -> service.record(anonymous, "principal", started));
        assertThrows(NotFoundException.class, () -> service.record(ANA, "otro", started));
        assertThrows(NotFoundException.class, () -> service.summary("otro"));
        assertThrows(NotFoundException.class, () -> service.summary(null));
        assertNull(service.tour(anonymous));
        assertEquals(0, database.count("SELECT COUNT(*) FROM journey_event"));
    }

    @Test
    void aBrokenStoreDoesNotBreakMe() {
        database.execute("DROP TABLE user_journey");
        assertNull(service.tour(ANA));
    }

    @Test
    void tourStatesForAPageCarryNoKey() {
        service.record(LUIS, "principal", batch(1, new JourneyEvent(3, "skipped")));
        Map<String, JourneyState> tours = service.tours(List.of(ANA.user(), LUIS.user()));
        assertEquals(Map.of(LUIS.user(), new JourneyState(null, 1, JourneyStatus.SKIPPED, 3)), tours);
    }

    @Test
    void anEmptySummaryStartsAtVersionOne() {
        JourneySummary summary = service.summary("principal");
        assertEquals(new JourneySummary("principal", 1, 0, 0, 0, 0, List.of(), List.of(
                new JourneyActivation("completed", 0, 0), new JourneyActivation("skipped", 0, 0),
                new JourneyActivation("started", 0, 0), new JourneyActivation("none", 0, 0))), summary);
    }

    @Test
    void theSummaryUsesTheLatestVersionAndOnlyNumbers() {
        for (String email : List.of(ANA.user(), LUIS.user(), "eva@ejemplo.test")) {
            database.update("INSERT INTO app_user (email, role, created_at, updated_at) VALUES (?, 'migrador', ?, ?)",
                    email, NOW, NOW);
        }
        service.record(LUIS, "principal", batch(1, new JourneyEvent(0, "started")));
        service.record(ANA, "principal", batch(2, new JourneyEvent(0, "started"), new JourneyEvent(3, "completed")));
        database.job("migration_job", "m1", ANA.user(), "done", NOW);
        JourneySummary summary = service.summary("principal");
        assertEquals(2, summary.version());
        assertEquals(3, summary.users());
        assertEquals(1, summary.completed());
        assertEquals(0, summary.started());
        assertEquals(List.of(new JourneyStepCount(0, 1), new JourneyStepCount(1, 1), new JourneyStepCount(2, 1),
                new JourneyStepCount(3, 1)), summary.steps());
        assertEquals(List.of(new JourneyActivation("completed", 1, 1), new JourneyActivation("skipped", 0, 0),
                new JourneyActivation("started", 0, 0), new JourneyActivation("none", 2, 0)), summary.activation());
    }

    @Test
    void stepsCountEveryoneWhoReachedAtLeastThatStep() {
        assertEquals(List.of(new JourneyStepCount(0, 9), new JourneyStepCount(1, 8), new JourneyStepCount(2, 6),
                new JourneyStepCount(3, 6), new JourneyStepCount(4, 6)), JourneyService.steps(Map.of(0, 1L, 1, 2L,
                4, 6L)));
        assertEquals(List.of(), JourneyService.steps(Map.of()));
    }
}
