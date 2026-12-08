package pro.juferoga.migrador.service;

import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import com.fasterxml.jackson.databind.node.ObjectNode;
import io.micrometer.core.instrument.MeterRegistry;
import jakarta.enterprise.context.ApplicationScoped;
import java.time.Clock;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.Optional;
import java.util.function.Supplier;
import java.util.regex.Pattern;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.CachedBody;
import pro.juferoga.migrador.model.CachedResult;
import pro.juferoga.migrador.model.CodeStats;
import pro.juferoga.migrador.model.IdempotencyRecord;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.JobEvent;
import pro.juferoga.migrador.model.JobRequest;
import pro.juferoga.migrador.model.JobStatus;
import pro.juferoga.migrador.model.MigrationRequest;
import pro.juferoga.migrador.model.OutboxMessage;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.Submission;
import pro.juferoga.migrador.repository.JobRepository;

@ApplicationScoped
public class MigrationService {

    public static final int DEFAULT_LIMIT = 50;
    public static final int MAX_LIMIT = 200;
    public static final int MAX_OFFSET = 100_000;
    public static final String SUBMITTED_METRIC = "migrador.jobs.submitted";

    private static final Logger LOG = Logger.getLogger(MigrationService.class);
    private static final Pattern JOB_ID = Pattern.compile(JobIdGenerator.JOB_ID_PATTERN);
    private static final List<String> PHASES = List.of("lex", "parse", "transform", "generate", "report");

    private final JobRepository repository;
    private final OutboxPublisher outbox;
    private final CacheService cache;
    private final MigrationRequestValidator validator;
    private final JobIdGenerator ids;
    private final ObjectMapper mapper;
    private final MeterRegistry registry;
    private final MigradorConfig config;
    private final Clock clock;
    private final IdempotencyService idempotency;

    public MigrationService(JobRepository repository, OutboxPublisher outbox, CacheService cache,
            MigrationRequestValidator validator, JobIdGenerator ids, ObjectMapper mapper, MeterRegistry registry,
            MigradorConfig config, Clock clock, IdempotencyService idempotency) {
        this.repository = repository;
        this.outbox = outbox;
        this.cache = cache;
        this.validator = validator;
        this.ids = ids;
        this.mapper = mapper;
        this.registry = registry;
        this.config = config;
        this.clock = clock;
        this.idempotency = idempotency;
    }

    public Job create(MigrationRequest raw, String owner) {
        return submit(raw, owner, null).job();
    }

    public Submission<Job> submit(MigrationRequest raw, String owner, String idempotencyKey) {
        String key = IdempotencyService.validate(idempotencyKey);
        MigrationRequest request = validator.validate(raw);
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        String fingerprint = IdempotencyService.fingerprint("migration", request.sourceLanguage(),
                request.targetLanguage(), request.fileName(), request.code(), request.display());
        return idempotency.create(owner, key, fingerprint, now,
                id -> repository.findById(id, owner).map(Job::withoutDetail),
                () -> insertNew(request, owner, now, key, fingerprint));
    }

    private Job insertNew(MigrationRequest request, String owner, Instant now, String key, String fingerprint) {
        String id = ids.next(now);
        IdempotencyRecord claim = idempotency.record(owner, key, fingerprint, id, OutboxMessage.FILE, now);
        int lines = CodeStats.lines(request.code());
        JobRequest info = new JobRequest(request.sourceLanguage(), request.targetLanguage(), request.fileName(),
                Hashing.sha256Hex(request.code()), lines, request.display());
        String traceId = TraceContext.currentTraceId().orElse(null);
        Optional<CachedResult> cached = cachedResult(request);
        Job job;
        if (cached.isPresent()) {
            job = new Job(id, now, now, now, now, JobStatus.DONE.value(), info, request.code(),
                    cached.get().metrics(), cached.get().result(), null, traceId, true, null);
            repository.insert(job, owner, request.kept(), List.of(new JobEvent(id, now, null, "info",
                    "Resultado servido desde la cache del motor", 0)), null, claim);
            cache.delete(CacheKeys.SUMMARY);
            cache.delete(CacheKeys.summary(owner));
        } else {
            job = new Job(id, now, now, null, null, JobStatus.QUEUED.value(), info, request.code(),
                    initialMetrics(lines), null, null, traceId, false, null);
            repository.insert(job, owner, request.kept(), List.of(new JobEvent(id, now, null, "info",
                    "Migracion encolada (" + request.sourceLanguage() + " -> " + request.targetLanguage() + ")",
                    null)), OutboxMessage.file(id, TraceContext.currentTraceparent().orElse(null)), claim);
            outbox.wake();
        }
        registry.counter(SUBMITTED_METRIC, "source", request.sourceLanguage(), "target", request.targetLanguage())
                .increment();
        return job.withoutDetail();
    }

    public Page<Job> list(String limit, String offset, String status, String owner) {
        int effective = parseLimit(limit);
        int skip = parseOffset(offset);
        String filter = parseStatus(status);
        return Page.of(repository.list(effective, skip, filter, owner), effective, skip,
                () -> repository.count(filter, owner));
    }

    public Page<Job> listAllOwners(String limit, String offset, String status, String viewer) {
        int effective = parseLimit(limit);
        int skip = parseOffset(offset);
        String filter = parseStatus(status);
        List<Job> items = repository.listAllOwners(effective, skip, filter).stream()
                .map(job -> job.seenBy(viewer)).toList();
        return Page.of(items, effective, skip, () -> repository.countAllOwners(filter));
    }

    public CachedBody detail(String id, String owner) {
        return detail(id, CacheKeys.job(id, owner), () -> repository.findById(id, owner));
    }

    public CachedBody detailAnyOwner(String id, String viewer) {
        requireId(id);
        Job job = repository.findByIdAnyOwner(id).orElseThrow(() -> new NotFoundException("No existe la migracion"));
        String body = write(job.seenBy(viewer).withEvents(repository.events(id)));
        return job.terminal() ? new CachedBody(body, ETags.of(body), true) : new CachedBody(body, null, false);
    }

    private static void requireId(String id) {
        if (id == null || !JOB_ID.matcher(id).matches()) {
            throw new NotFoundException("No existe la migracion");
        }
    }

    private CachedBody detail(String id, String key, Supplier<Optional<Job>> finder) {
        requireId(id);
        Optional<String> cached = cache.get("job", key);
        if (cached.isPresent()) {
            return new CachedBody(cached.get(), ETags.of(cached.get()), true);
        }
        Job job = finder.get().orElseThrow(() -> new NotFoundException("No existe la migracion"));
        String body = write(job.withEvents(repository.events(id)));
        if (job.terminal()) {
            cache.put(key, body, config.immutableTtl());
            return new CachedBody(body, ETags.of(body), true);
        }
        return new CachedBody(body, null, false);
    }

    static String parseStatus(String status) {
        String filter = status == null || status.isBlank() ? null : status;
        if (filter != null && !JobStatus.isKnown(filter)) {
            throw new InvalidRequestException("status: debe ser queued | running | done | failed");
        }
        return filter;
    }

    static int parseOffset(String offset) {
        if (offset == null || offset.isBlank()) {
            return 0;
        }
        int value;
        try {
            value = Integer.parseInt(offset.strip());
        } catch (NumberFormatException exception) {
            throw new InvalidRequestException("offset: debe ser un entero entre 0 y " + MAX_OFFSET);
        }
        if (value < 0 || value > MAX_OFFSET) {
            throw new InvalidRequestException("offset: debe ser un entero entre 0 y " + MAX_OFFSET);
        }
        return value;
    }

    static int parseLimit(String limit) {
        if (limit == null || limit.isBlank()) {
            return DEFAULT_LIMIT;
        }
        int value;
        try {
            value = Integer.parseInt(limit.strip());
        } catch (NumberFormatException exception) {
            throw new InvalidRequestException("limit: debe ser un entero entre 1 y " + MAX_LIMIT);
        }
        if (value <= 0) {
            throw new InvalidRequestException("limit: debe ser un entero entre 1 y " + MAX_LIMIT);
        }
        return Math.min(value, MAX_LIMIT);
    }

    private Optional<CachedResult> cachedResult(MigrationRequest request) {
        Optional<String> engineVersion = cache.peek(CacheKeys.ENGINE_VERSION).map(String::strip)
                .filter(version -> !version.isEmpty());
        if (engineVersion.isEmpty()) {
            return Optional.empty();
        }
        String key = CacheKeys.result(engineVersion.get(), request.sourceLanguage(), request.targetLanguage(),
                request.code(), request.display());
        return cache.get("result", key).flatMap(this::parseCachedResult);
    }

    private Optional<CachedResult> parseCachedResult(String json) {
        try {
            JsonNode node = mapper.readTree(json);
            JsonNode result = node.get("result");
            JsonNode metrics = node.get("metrics");
            if (result == null || !result.isObject() || metrics == null || !metrics.isObject()) {
                return Optional.empty();
            }
            return Optional.of(new CachedResult(result, metrics));
        } catch (JsonProcessingException exception) {
            LOG.warn("Resultado en cache con formato invalido; se encola el job");
            return Optional.empty();
        }
    }

    private ObjectNode initialMetrics(int lines) {
        ObjectNode metrics = mapper.createObjectNode();
        metrics.put("totalMs", 0);
        ObjectNode phases = metrics.putObject("phasesMs");
        PHASES.forEach(phase -> phases.put(phase, 0));
        metrics.put("linesIn", lines);
        metrics.put("linesOut", 0);
        metrics.put("statements", 0);
        metrics.put("statementsTranslated", 0);
        metrics.put("rulesApplied", 0);
        metrics.put("warnings", 0);
        metrics.put("coverage", 0.0);
        return metrics;
    }

    private String write(Object value) {
        try {
            return mapper.writeValueAsString(value);
        } catch (JsonProcessingException exception) {
            throw new IllegalStateException(exception);
        }
    }
}
