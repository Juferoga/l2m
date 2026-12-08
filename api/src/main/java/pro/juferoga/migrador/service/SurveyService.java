package pro.juferoga.migrador.service;

import com.fasterxml.jackson.databind.JsonNode;
import io.micrometer.core.instrument.MeterRegistry;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.inject.Inject;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.regex.Pattern;
import java.util.stream.IntStream;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.exception.UnauthenticatedException;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.JobStatus;
import pro.juferoga.migrador.model.ProjectJob;
import pro.juferoga.migrador.model.SurveyAnswer;
import pro.juferoga.migrador.model.SurveyContext;
import pro.juferoga.migrador.model.SurveyEntry;
import pro.juferoga.migrador.model.SurveyOutcome;
import pro.juferoga.migrador.model.SurveyPair;
import pro.juferoga.migrador.model.SurveyState;
import pro.juferoga.migrador.model.SurveySummary;
import pro.juferoga.migrador.repository.JobRepository;
import pro.juferoga.migrador.repository.ProjectRepository;
import pro.juferoga.migrador.repository.SurveyRepository;

@ApplicationScoped
public class SurveyService {

    public static final String CES = "ces";
    public static final int VERSION = 1;
    public static final int MIN_RESPONSES = 5;
    public static final int MAX_COMMENTS = 20;
    public static final String RESPONSES_METRIC = "migrador.survey.responses";
    public static final String FILE = "file";
    public static final String PROJECT = "project";

    private static final Logger LOG = Logger.getLogger(SurveyService.class);
    private static final int LOWEST = 1;
    private static final int HIGHEST = 7;
    private static final int EASY = 5;
    private static final Pattern ENGINE_VERSION = Pattern.compile("^[A-Za-z0-9._+-]{1,32}$");

    private final SurveyRepository repository;
    private final JobRepository jobs;
    private final ProjectRepository projects;
    private final MeterRegistry registry;
    private final Clock clock;
    private final Duration interval;

    @Inject
    public SurveyService(SurveyRepository repository, JobRepository jobs, ProjectRepository projects,
            MeterRegistry registry, Clock clock, MigradorConfig config) {
        this(repository, jobs, projects, registry, clock, Duration.ofDays(config.surveyIntervalDays()));
    }

    public SurveyService(SurveyRepository repository, JobRepository jobs, ProjectRepository projects,
            MeterRegistry registry, Clock clock, Duration interval) {
        this.repository = repository;
        this.jobs = jobs;
        this.projects = projects;
        this.registry = registry;
        this.clock = clock;
        this.interval = interval;
    }

    public SurveyState ces(Identity identity) {
        if (!identity.authenticated() || !identity.role().canWrite()) {
            return new SurveyState(false);
        }
        try {
            Instant since = now().minus(interval);
            return new SurveyState(repository.lastOffer(UserDirectory.normalize(identity.user()), CES)
                    .map(last -> !last.isAfter(since)).orElse(true));
        } catch (DataAccessException exception) {
            LOG.warnf("No se pudo leer la encuesta para /api/me: %s", exception.getMessage());
            return new SurveyState(false);
        }
    }

    public void respond(Identity identity, String key, SurveyAnswer answer) {
        if (!identity.authenticated()) {
            throw new UnauthenticatedException();
        }
        Identities.requireWriter(identity);
        requireSurvey(key);
        SurveyOutcome outcome = validate(answer);
        String owner = UserDirectory.normalize(identity.user());
        SurveyContext context = context(owner, answer);
        SurveyEntry entry = outcome == SurveyOutcome.ANSWERED
                ? new SurveyEntry(answer.score(), comment(answer.comment()), context) : null;
        Instant now = now();
        if (!repository.offer(owner, key, answer.version(), outcome, entry, now, now.minus(interval))) {
            throw new ConflictException("survey_not_due", "La encuesta ya se ofrecio en los ultimos "
                    + interval.toDays() + " dias");
        }
        registry.counter(RESPONSES_METRIC, "survey", key, "outcome", outcome.value()).increment();
    }

    public SurveySummary summary(String key) {
        requireSurvey(key);
        Map<Integer, Long> counts = repository.distribution(key, VERSION);
        long dismissed = repository.dismissed(key, VERSION);
        long responses = counts.values().stream().mapToLong(Long::longValue).sum();
        if (responses < MIN_RESPONSES) {
            return new SurveySummary(VERSION, responses, dismissed, null, null, null, List.of(), List.of());
        }
        List<Long> distribution = IntStream.rangeClosed(LOWEST, HIGHEST)
                .mapToObj(score -> counts.getOrDefault(score, 0L)).toList();
        long total = counts.entrySet().stream().mapToLong(count -> count.getKey() * count.getValue()).sum();
        long easy = counts.entrySet().stream().filter(count -> count.getKey() >= EASY)
                .mapToLong(Map.Entry::getValue).sum();
        return new SurveySummary(VERSION, responses, dismissed, round((double) total / responses, 1),
                round((double) easy / responses, 2), distribution,
                repository.pairs(key, VERSION, MIN_RESPONSES).stream().map(SurveyService::rounded).toList(),
                repository.comments(key, VERSION, MAX_COMMENTS));
    }

    private static SurveyPair rounded(SurveyPair pair) {
        return new SurveyPair(pair.source(), pair.target(), pair.responses(), round(pair.score(), 1));
    }

    static String bucket(long millis) {
        if (millis < 5_000) {
            return "<5s";
        }
        if (millis < 30_000) {
            return "5-30s";
        }
        if (millis < 120_000) {
            return "30s-2m";
        }
        return ">2m";
    }

    static String comment(String raw) {
        if (raw == null) {
            return null;
        }
        StringBuilder clean = new StringBuilder();
        raw.strip().codePoints().filter(point -> point == '\n' || !Character.isISOControl(point))
                .forEach(clean::appendCodePoint);
        String value = clean.toString().strip();
        return value.isEmpty() ? null : value;
    }

    private static SurveyOutcome validate(SurveyAnswer answer) {
        SurveyOutcome outcome = SurveyOutcome.of(answer.outcome());
        List<String> details = new ArrayList<>();
        if (answer.version() != VERSION) {
            details.add("version: debe ser " + VERSION);
        }
        if (outcome == SurveyOutcome.ANSWERED && answer.score() == null) {
            details.add("score: es obligatorio con answered");
        }
        if (outcome == SurveyOutcome.DISMISSED && answer.score() != null) {
            details.add("score: no va con dismissed");
        }
        if ((answer.jobId() == null) == (answer.projectId() == null)) {
            details.add("jobId, projectId: debe venir exactamente uno");
        }
        if (!details.isEmpty()) {
            throw new InvalidRequestException("La solicitud no es valida", details);
        }
        return outcome;
    }

    private SurveyContext context(String owner, SurveyAnswer answer) {
        if (answer.jobId() != null) {
            Job job = jobs.findById(answer.jobId(), owner).orElseThrow(SurveyService::targetNotFound);
            requireDone(job.status());
            return new SurveyContext(job.request().sourceLanguage(), job.request().targetLanguage(), FILE,
                    job.cacheHit(), bucket(elapsed(job.createdAt(), job.finishedAt(), job.metrics())),
                    engineVersion(job.result()));
        }
        ProjectJob project = projects.findById(answer.projectId(), owner).orElseThrow(SurveyService::targetNotFound);
        requireDone(project.status());
        return new SurveyContext(project.request().sourceLanguage(), project.request().targetLanguage(), PROJECT,
                project.cacheHit(), bucket(elapsed(project.createdAt(), project.finishedAt(), project.metrics())),
                engineVersion(project.result()));
    }

    static long elapsed(Instant createdAt, Instant finishedAt, JsonNode metrics) {
        if (createdAt != null && finishedAt != null) {
            return Math.max(0, Duration.between(createdAt, finishedAt).toMillis());
        }
        return metrics == null ? 0 : metrics.path("totalMs").asLong(0);
    }

    static String engineVersion(JsonNode result) {
        String version = result == null ? null : result.path("engineVersion").textValue();
        return version != null && ENGINE_VERSION.matcher(version).matches() ? version : null;
    }

    private static void requireDone(String status) {
        if (!JobStatus.DONE.value().equals(status)) {
            throw new ConflictException("survey_target_not_done", "La migracion aun no termina con exito");
        }
    }

    private static NotFoundException targetNotFound() {
        return new NotFoundException("survey_target_not_found", "No existe la migracion o el proyecto");
    }

    private static void requireSurvey(String key) {
        if (!CES.equals(key)) {
            throw new NotFoundException("No existe la encuesta");
        }
    }

    private Instant now() {
        return clock.instant().truncatedTo(ChronoUnit.MILLIS);
    }

    private static double round(double value, int decimals) {
        double scale = Math.pow(10, decimals);
        return Math.round(value * scale) / scale;
    }
}
