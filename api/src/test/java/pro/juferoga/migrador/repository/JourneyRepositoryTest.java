package pro.juferoga.migrador.repository;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.sql.Timestamp;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.model.JourneyActivation;
import pro.juferoga.migrador.model.JourneyBatch;
import pro.juferoga.migrador.model.JourneyEvent;
import pro.juferoga.migrador.model.JourneyStatus;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.model.UserJourney;

class JourneyRepositoryTest {

    private static final Instant NOW = Instant.parse("2026-12-08T10:41:27.315Z");
    private static final String ANA = "ana@ejemplo.test";

    private final H2Database database = H2Database.create();
    private final JourneyRepository repository = new JourneyRepository(database.dataSource());

    private static JourneyBatch batch(int version, JourneyEvent... events) {
        return new JourneyBatch(version, List.of(events));
    }

    private static JourneyEvent event(int step, String action) {
        return new JourneyEvent(step, action);
    }

    @Test
    void eventsAreStoredWithoutTheEmailAndTheStateFollowsThem() {
        repository.record(ANA, Role.MIGRADOR, "tour", "principal",
                batch(1, event(0, "started"), event(1, "step"), event(2, "step")), NOW);
        assertEquals(3, database.count("SELECT COUNT(*) FROM journey_event"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM journey_event WHERE role <> 'migrador'"));
        assertEquals(3, database.count("SELECT COUNT(*) FROM journey_event WHERE created_at = TIMESTAMP '"
                + Timestamp.from(NOW.truncatedTo(ChronoUnit.HOURS)) + "'"));
        assertEquals(new UserJourney(1, JourneyStatus.STARTED, 2, NOW, NOW, null),
                repository.find(ANA, "tour", "principal").orElseThrow());

        UserJourney done = repository.record(ANA, Role.MIGRADOR, "tour", "principal",
                batch(1, event(4, "completed")), NOW.plusSeconds(20));
        assertEquals(JourneyStatus.COMPLETED, done.status());
        assertEquals(done, repository.find(ANA, "tour", "principal").orElseThrow());

        repository.record(ANA, Role.MIGRADOR, "tour", "principal", batch(1, event(0, "replayed"), event(1, "step")), NOW);
        assertEquals(done, repository.find(ANA, "tour", "principal").orElseThrow());
        assertEquals(6, database.count("SELECT COUNT(*) FROM journey_event"));
    }

    @Test
    void aReplayWithoutStateOnlyCountsTheEvent() {
        repository.record(ANA, Role.AUDITOR, "tour", "principal", batch(1, event(0, "replayed")), NOW);
        assertTrue(repository.find(ANA, "tour", "principal").isEmpty());
        assertEquals(1, database.count("SELECT COUNT(*) FROM journey_event WHERE action = 'replayed'"));
    }

    @Test
    void readsTheStateOfAWholePage() {
        repository.record(ANA, Role.MIGRADOR, "tour", "principal", batch(1, event(0, "started")), NOW);
        repository.record("luis@ejemplo.test", Role.AUDITOR, "tour", "principal", batch(1, event(3, "skipped")), NOW);
        Map<String, UserJourney> states = repository.find(List.of(ANA, "luis@ejemplo.test", "eva@ejemplo.test"),
                "tour", "principal");
        assertEquals(2, states.size());
        assertEquals(JourneyStatus.SKIPPED, states.get("luis@ejemplo.test").status());
        assertEquals(Map.of(), repository.find(List.of(), "tour", "principal"));
    }

    @Test
    void summaryQueriesCountByVersionStatusStepAndSuccess() {
        for (String email : List.of(ANA, "luis@ejemplo.test", "eva@ejemplo.test", "teo@ejemplo.test")) {
            database.update("INSERT INTO app_user (email, role, created_at, updated_at) VALUES (?, 'migrador', ?, ?)",
                    email, NOW, NOW);
        }
        repository.record(ANA, Role.MIGRADOR, "tour", "principal",
                batch(1, event(0, "started"), event(4, "completed")), NOW);
        repository.record("luis@ejemplo.test", Role.MIGRADOR, "tour", "principal", batch(1, event(1, "skipped")), NOW);
        repository.record("eva@ejemplo.test", Role.MIGRADOR, "tour", "principal", batch(1, event(0, "started")), NOW);
        database.job("migration_job", "m1", ANA, "done", NOW);
        database.job("project_job", "p1", "luis@ejemplo.test", "failed", NOW);
        database.job("project_job", "p2", "teo@ejemplo.test", "done", NOW);

        assertEquals(1, repository.latestVersion("tour", "principal"));
        assertEquals(0, repository.latestVersion("tour", "otro"));
        assertEquals(Map.of(JourneyStatus.STARTED, 1L, JourneyStatus.COMPLETED, 1L, JourneyStatus.SKIPPED, 1L),
                repository.statuses("tour", "principal", 1));
        assertEquals(Map.of(0, 1L, 1, 1L, 4, 1L), repository.stepsReached("tour", "principal", 1));
        Map<String, JourneyActivation> activation = repository.activation("tour", "principal", 1);
        assertEquals(new JourneyActivation("completed", 1, 1), activation.get("completed"));
        assertEquals(new JourneyActivation("skipped", 1, 0), activation.get("skipped"));
        assertEquals(new JourneyActivation("started", 1, 0), activation.get("started"));
        assertEquals(new JourneyActivation("none", 1, 1), activation.get("none"));
    }

    @Test
    void failuresSurfaceAsDataAccess() {
        database.execute("DROP TABLE user_journey");
        assertThrows(DataAccessException.class, () -> repository.find(ANA, "tour", "principal"));
        assertThrows(DataAccessException.class, () -> repository.find(List.of(ANA), "tour", "principal"));
        assertThrows(DataAccessException.class, () -> repository.latestVersion("tour", "principal"));
        assertThrows(DataAccessException.class, () -> repository.statuses("tour", "principal", 1));
        assertThrows(DataAccessException.class,
                () -> repository.record(ANA, Role.MIGRADOR, "tour", "principal", batch(1, event(0, "started")), NOW));
        assertEquals(0, database.count("SELECT COUNT(*) FROM journey_event"));
    }
}
