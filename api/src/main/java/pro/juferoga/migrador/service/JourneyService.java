package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.MeterRegistry;
import jakarta.enterprise.context.ApplicationScoped;
import java.time.Clock;
import java.time.temporal.ChronoUnit;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Set;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.exception.DataAccessException;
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
import pro.juferoga.migrador.repository.JourneyRepository;

@ApplicationScoped
public class JourneyService {

    public static final String TOUR = "tour";
    public static final String MAIN_TOUR = "principal";
    public static final String EVENTS_METRIC = "migrador.journey.events";

    private static final Logger LOG = Logger.getLogger(JourneyService.class);
    private static final Set<String> TOURS = Set.of(MAIN_TOUR);
    private static final List<String> GROUPS = List.of(JourneyStatus.COMPLETED.value(), JourneyStatus.SKIPPED.value(),
            JourneyStatus.STARTED.value(), JourneyRepository.NO_JOURNEY);

    private final JourneyRepository repository;
    private final MeterRegistry registry;
    private final Clock clock;

    public JourneyService(JourneyRepository repository, MeterRegistry registry, Clock clock) {
        this.repository = repository;
        this.registry = registry;
        this.clock = clock;
    }

    public void record(Identity identity, String key, JourneyBatch batch) {
        if (!identity.authenticated()) {
            throw new UnauthenticatedException();
        }
        requireTour(key);
        repository.record(UserDirectory.normalize(identity.user()), identity.role(), TOUR, key, batch,
                clock.instant().truncatedTo(ChronoUnit.MILLIS));
        if (!batch.measured()) {
            return;
        }
        for (JourneyEvent event : batch.events()) {
            registry.counter(EVENTS_METRIC, "kind", TOUR, "key", key, "action", event.action()).increment();
        }
    }

    public JourneyState tour(Identity identity) {
        if (!identity.authenticated()) {
            return null;
        }
        try {
            return repository.find(UserDirectory.normalize(identity.user()), TOUR, MAIN_TOUR)
                    .map(journey -> JourneyState.of(MAIN_TOUR, journey)).orElse(null);
        } catch (DataAccessException exception) {
            LOG.warnf("No se pudo leer el recorrido para /api/me: %s", exception.getMessage());
            return null;
        }
    }

    public Map<String, JourneyState> tours(List<String> emails) {
        Map<String, JourneyState> states = new HashMap<>();
        repository.find(emails, TOUR, MAIN_TOUR).forEach((email, journey) -> states.put(email,
                JourneyState.of(null, journey)));
        return states;
    }

    public JourneySummary summary(String key) {
        requireTour(key);
        int version = Math.max(1, repository.latestVersion(TOUR, key));
        Map<JourneyStatus, Long> statuses = repository.statuses(TOUR, key, version);
        Map<String, JourneyActivation> groups = repository.activation(TOUR, key, version);
        List<JourneyActivation> activation = GROUPS.stream()
                .map(group -> groups.getOrDefault(group, new JourneyActivation(group, 0, 0))).toList();
        long users = activation.stream().mapToLong(JourneyActivation::users).sum();
        return new JourneySummary(key, version, users,
                statuses.getOrDefault(JourneyStatus.STARTED, 0L),
                statuses.getOrDefault(JourneyStatus.COMPLETED, 0L),
                statuses.getOrDefault(JourneyStatus.SKIPPED, 0L),
                steps(repository.stepsReached(TOUR, key, version)), activation);
    }

    static List<JourneyStepCount> steps(Map<Integer, Long> reached) {
        int last = reached.keySet().stream().mapToInt(Integer::intValue).max().orElse(-1);
        long remaining = reached.values().stream().mapToLong(Long::longValue).sum();
        List<JourneyStepCount> steps = new ArrayList<>();
        for (int step = 0; step <= last; step++) {
            steps.add(new JourneyStepCount(step, remaining));
            remaining -= reached.getOrDefault(step, 0L);
        }
        return steps;
    }

    private static void requireTour(String key) {
        if (key == null || !TOURS.contains(key)) {
            throw new NotFoundException("No existe el recorrido");
        }
    }
}
