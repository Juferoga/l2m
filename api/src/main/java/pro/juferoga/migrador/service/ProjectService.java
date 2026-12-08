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
import java.util.ArrayList;
import java.util.List;
import java.util.Optional;
import java.util.Set;
import java.util.function.Supplier;
import java.util.regex.Pattern;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.exception.UploadRejectedException;
import pro.juferoga.migrador.model.CachedBody;
import pro.juferoga.migrador.model.CachedResult;
import pro.juferoga.migrador.model.CodeStats;
import pro.juferoga.migrador.model.DisplayModes;
import pro.juferoga.migrador.model.IdempotencyRecord;
import pro.juferoga.migrador.model.JobEvent;
import pro.juferoga.migrador.model.JobStatus;
import pro.juferoga.migrador.model.Languages;
import pro.juferoga.migrador.model.OutboxMessage;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.ProjectArchive;
import pro.juferoga.migrador.model.ProjectDownload;
import pro.juferoga.migrador.model.ProjectFile;
import pro.juferoga.migrador.model.ProjectJob;
import pro.juferoga.migrador.model.ProjectRequest;
import pro.juferoga.migrador.model.ProjectSource;
import pro.juferoga.migrador.model.ProjectUpload;
import pro.juferoga.migrador.model.Submission;
import pro.juferoga.migrador.repository.JobRepository;
import pro.juferoga.migrador.repository.ProjectRepository;

@ApplicationScoped
public class ProjectService {

    public static final String SUBMITTED_METRIC = "migrador.projects.submitted";
    public static final String DEFAULT_NAME = "proyecto";
    public static final int MAX_NAME = 60;

    private static final Logger LOG = Logger.getLogger(ProjectService.class);
    private static final Pattern PROJECT_ID = Pattern.compile(JobIdGenerator.PROJECT_ID_PATTERN);
    private static final Pattern PROJECT_NAME = Pattern.compile("^[A-Za-z0-9._-]{1,60}$");
    private static final Pattern SAMPLE_ID = Pattern.compile("^[A-Za-z0-9._-]{1,60}$");
    private static final Set<String> RETAIN_VALUES = Set.of("true", "false");

    private final ProjectRepository repository;
    private final CatalogService catalog;
    private final JobRepository events;
    private final OutboxPublisher outbox;
    private final CacheService cache;
    private final JobIdGenerator ids;
    private final ObjectMapper mapper;
    private final MeterRegistry registry;
    private final MigradorConfig config;
    private final Clock clock;
    private final IdempotencyService idempotency;

    public ProjectService(ProjectRepository repository, CatalogService catalog, JobRepository events,
            OutboxPublisher outbox, CacheService cache, JobIdGenerator ids, ObjectMapper mapper,
            MeterRegistry registry, MigradorConfig config, Clock clock, IdempotencyService idempotency) {
        this.repository = repository;
        this.catalog = catalog;
        this.events = events;
        this.outbox = outbox;
        this.cache = cache;
        this.ids = ids;
        this.mapper = mapper;
        this.registry = registry;
        this.config = config;
        this.clock = clock;
        this.idempotency = idempotency;
    }

    public ProjectJob create(ProjectUpload upload, String owner) {
        return submit(upload, owner, null).job();
    }

    public Submission<ProjectJob> submit(ProjectUpload upload, String owner, String idempotencyKey) {
        String key = IdempotencyService.validate(idempotencyKey);
        String display = DisplayModes.require(upload.display());
        String requestedName = validate(upload);
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        String fingerprint = IdempotencyService.fingerprint("project", upload.sourceLanguage(),
                upload.targetLanguage(), upload.projectName(), upload.fileName(),
                upload.archive() == null ? null : Hashing.sha256Hex(upload.archive()),
                upload.sampleId() == null ? null : upload.sampleId().strip(), display);
        return idempotency.create(owner, key, fingerprint, now,
                id -> repository.findById(id, owner).map(ProjectJob::withoutContents),
                () -> insertNew(upload, display, owner, requestedName, now, key, fingerprint));
    }

    private ProjectJob insertNew(ProjectUpload upload, String display, String owner, String requestedName,
            Instant now, String key, String fingerprint) {
        byte[] zip = upload.archive();
        String fallbackName = null;
        if (zip == null) {
            ProjectSamples.Sample sample = sample(upload);
            zip = sample.archive();
            fallbackName = sample.id();
        }
        ProjectArchive archive = ProjectArchiveReader.read(zip, upload.sourceLanguage());
        String projectName = requestedName != null ? requestedName
                : fallbackName != null ? fallbackName : deriveName(upload.fileName());
        String filesJson = ProjectFilesJson.write(archive.files());
        ProjectRequest info = new ProjectRequest(upload.sourceLanguage(), upload.targetLanguage(), projectName,
                archive.accepted(), archive.lines(), display);
        return enqueue(info, owner, Hashing.sha256Hex(zip), filesJson, upload.kept(), now, key, fingerprint,
                "Proyecto encolado");
    }

    public Submission<ProjectJob> remigrate(String id, String targetLanguage, String owner, boolean anyOwner,
            String idempotencyKey) {
        String key = IdempotencyService.validate(idempotencyKey);
        String target = targetLanguage == null ? null : targetLanguage.strip();
        if (!Languages.isTarget(target)) {
            throw new InvalidRequestException("La solicitud no es valida",
                    List.of("targetLanguage: debe ser " + String.join(" | ", Languages.TARGETS)));
        }
        requireId(id);
        ProjectSource original = (anyOwner ? repository.findSourceAnyOwner(id) : repository.findSource(id, owner))
                .orElseThrow(() -> new NotFoundException("No existe el proyecto"));
        if (target.equals(original.targetLanguage())) {
            throw new InvalidRequestException("La solicitud no es valida",
                    List.of("targetLanguage: el proyecto ya esta en " + target + "; elige otro destino"));
        }
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        String fingerprint = IdempotencyService.fingerprint("project-remigrate", original.id(), target);
        return idempotency.create(owner, key, fingerprint, now,
                jobId -> repository.findById(jobId, owner).map(ProjectJob::withoutContents),
                () -> {
                    List<ProjectFile> files = ProjectFilesJson.read(original.filesJson());
                    List<ProjectFile> accepted = files.stream().filter(file -> !file.isIgnored()).toList();
                    int lines = accepted.stream().mapToInt(file -> CodeStats.lines(file.content())).sum();
                    ProjectRequest info = new ProjectRequest(original.sourceLanguage(), target,
                            original.projectName(), accepted.size(), lines, original.display());
                    return enqueue(info, owner, original.archiveSha256(), original.filesJson(), original.retain(),
                            now, key, fingerprint, "Proyecto encolado desde " + original.id());
                });
    }

    private ProjectJob enqueue(ProjectRequest info, String owner, String archiveSha256, String filesJson,
            boolean retain, Instant now, String key, String fingerprint, String queuedMessage) {
        String id = ids.nextProject(now);
        IdempotencyRecord claim = idempotency.record(owner, key, fingerprint, id, OutboxMessage.PROJECT, now);
        String traceId = TraceContext.currentTraceId().orElse(null);
        Optional<CachedResult> cached = cachedResult(info, filesJson);
        ProjectJob job;
        if (cached.isPresent()) {
            job = new ProjectJob(id, now, now, now, now, JobStatus.DONE.value(), info, cached.get().metrics(),
                    cached.get().result(), null, traceId, true, null);
            repository.insert(job, owner, archiveSha256, filesJson, retain, List.of(new JobEvent(id, now,
                    null, "info", "Resultado servido desde la cache del motor", 0)), null, claim);
        } else {
            job = new ProjectJob(id, now, now, null, null, JobStatus.QUEUED.value(), info,
                    initialMetrics(info), null, null, traceId, false, null);
            repository.insert(job, owner, archiveSha256, filesJson, retain, List.of(new JobEvent(id, now,
                    null, "info", queuedMessage + " (" + info.sourceLanguage() + " -> " + info.targetLanguage()
                            + ", " + info.files() + " archivos)",
                    null)), OutboxMessage.project(id, TraceContext.currentTraceparent().orElse(null)), claim);
            outbox.wake();
        }
        registry.counter(SUBMITTED_METRIC, "source", info.sourceLanguage(), "target", info.targetLanguage())
                .increment();
        return job.withoutContents();
    }

    public Page<ProjectJob> list(String limit, String offset, String status, String owner) {
        int effective = MigrationService.parseLimit(limit);
        int skip = MigrationService.parseOffset(offset);
        String filter = MigrationService.parseStatus(status);
        List<ProjectJob> items = repository.list(effective, skip, filter, owner).stream()
                .map(ProjectJob::withoutResult).toList();
        return Page.of(items, effective, skip, () -> repository.count(filter, owner));
    }

    public Page<ProjectJob> listAllOwners(String limit, String offset, String status, String viewer) {
        int effective = MigrationService.parseLimit(limit);
        int skip = MigrationService.parseOffset(offset);
        String filter = MigrationService.parseStatus(status);
        List<ProjectJob> items = repository.listAllOwners(effective, skip, filter).stream()
                .map(job -> job.withoutResult().seenBy(viewer)).toList();
        return Page.of(items, effective, skip, () -> repository.countAllOwners(filter));
    }

    public CachedBody detail(String id, String owner) {
        requireId(id);
        return detail(id, CacheKeys.project(id, owner), () -> repository.findById(id, owner));
    }

    public CachedBody detailAnyOwner(String id, String viewer) {
        requireId(id);
        ProjectJob job = repository.findByIdAnyOwner(id)
                .orElseThrow(() -> new NotFoundException("No existe el proyecto"));
        String body = write(job.seenBy(viewer).withEvents(events.events(id)));
        return job.terminal() ? new CachedBody(body, ETags.of(body), true) : new CachedBody(body, null, false);
    }

    private CachedBody detail(String id, String key, Supplier<Optional<ProjectJob>> finder) {
        Optional<String> cached = cache.get("project", key);
        if (cached.isPresent()) {
            return new CachedBody(cached.get(), ETags.of(cached.get()), true);
        }
        ProjectJob job = finder.get().orElseThrow(() -> new NotFoundException("No existe el proyecto"));
        String body = write(job.withEvents(events.events(id)));
        if (job.terminal()) {
            cache.put(key, body, config.immutableTtl());
            return new CachedBody(body, ETags.of(body), true);
        }
        return new CachedBody(body, null, false);
    }

    public ProjectDownload download(String id, String owner) {
        requireId(id);
        return download(repository.findById(id, owner));
    }

    public ProjectDownload downloadAnyOwner(String id) {
        requireId(id);
        return download(repository.findByIdAnyOwner(id));
    }

    private ProjectDownload download(Optional<ProjectJob> found) {
        ProjectJob job = found.orElseThrow(() -> new NotFoundException("No existe el proyecto"));
        if (!JobStatus.DONE.value().equals(job.status())) {
            throw new ConflictException("El proyecto no esta terminado (estado " + job.status() + ")");
        }
        JsonNode files = job.result() == null ? null : job.result().get("files");
        if (files == null || !files.isArray()) {
            throw new ConflictException("El proyecto no tiene archivos generados");
        }
        String fileName = job.request().projectName() + "-" + job.request().targetLanguage() + ".zip";
        List<ProjectFile> uploaded = ProjectFilesJson.read(repository.uploadedFiles(job.id()).orElse(null));
        return new ProjectDownload(fileName, ProjectZipWriter.write(files, uploaded, job.finishedAt()));
    }

    static String validate(ProjectUpload upload) {
        List<String> details = new ArrayList<>();
        if (!Languages.isSource(upload.sourceLanguage())
                || !ProjectArchiveReader.EXTENSIONS.containsKey(upload.sourceLanguage())) {
            details.add("sourceLanguage: debe ser " + String.join(" | ", Languages.SOURCES));
        }
        if (!Languages.isTarget(upload.targetLanguage())) {
            details.add("targetLanguage: debe ser " + String.join(" | ", Languages.TARGETS));
        }
        String name = upload.projectName() == null ? null : upload.projectName().strip();
        if (name != null && name.isEmpty()) {
            name = null;
        }
        if (name != null && !PROJECT_NAME.matcher(name).matches()) {
            details.add("projectName: de 1 a 60 caracteres, solo letras, numeros, punto, guion y guion bajo");
        }
        String sampleId = upload.sampleId() == null ? null : upload.sampleId().strip();
        boolean hasSample = sampleId != null && !sampleId.isEmpty();
        if (upload.archive() == null && !hasSample) {
            details.add("file: es obligatorio (o sampleId)");
        } else if (upload.archive() != null && upload.sampleId() != null) {
            details.add("file y sampleId: envia solo uno de los dos");
        } else if (hasSample && !SAMPLE_ID.matcher(sampleId).matches()) {
            details.add("sampleId: de 1 a 60 caracteres, solo letras, numeros, punto, guion y guion bajo");
        }
        if (upload.retain() != null && !RETAIN_VALUES.contains(upload.retain().strip())) {
            details.add("retain: debe ser true | false");
        }
        if (!details.isEmpty()) {
            throw new InvalidRequestException("La solicitud no es valida", details);
        }
        return name;
    }

    private ProjectSamples.Sample sample(ProjectUpload upload) {
        String id = upload.sampleId().strip();
        ProjectSamples.Sample sample = ProjectSamples.find(catalog.projectSamples(), id, mapper)
                .orElseThrow(() -> new UploadRejectedException(400, "sample_not_found", "sample_not_found",
                        "El ejemplo no existe", List.of("sampleId: no hay un proyecto de ejemplo con ese id")));
        if (!sample.sourceLanguage().equals(upload.sourceLanguage())) {
            throw new InvalidRequestException("La solicitud no es valida",
                    List.of("sampleId: el ejemplo es de " + sample.sourceLanguage() + ", no de "
                            + upload.sourceLanguage()));
        }
        return sample;
    }

    static String deriveName(String fileName) {
        if (fileName == null) {
            return DEFAULT_NAME;
        }
        String base = fileName.substring(Math.max(fileName.lastIndexOf('/'), fileName.lastIndexOf('\\')) + 1);
        int dot = base.lastIndexOf('.');
        if (dot > 0) {
            base = base.substring(0, dot);
        }
        String sanitized = base.replaceAll("[^A-Za-z0-9._-]+", "-").replaceAll("-{2,}", "-");
        sanitized = trimEdges(sanitized);
        if (sanitized.length() > MAX_NAME) {
            sanitized = trimEdges(sanitized.substring(0, MAX_NAME));
        }
        return sanitized.isEmpty() ? DEFAULT_NAME : sanitized;
    }

    private static String trimEdges(String value) {
        int start = 0;
        int end = value.length();
        while (start < end && isEdge(value.charAt(start))) {
            start++;
        }
        while (end > start && isEdge(value.charAt(end - 1))) {
            end--;
        }
        return value.substring(start, end);
    }

    private static boolean isEdge(char c) {
        return c == '.' || c == '-';
    }

    private static void requireId(String id) {
        if (id == null || !PROJECT_ID.matcher(id).matches()) {
            throw new NotFoundException("No existe el proyecto");
        }
    }

    private Optional<CachedResult> cachedResult(ProjectRequest info, String filesJson) {
        Optional<String> engineVersion = cache.peek(CacheKeys.ENGINE_VERSION).map(String::strip)
                .filter(version -> !version.isEmpty());
        if (engineVersion.isEmpty()) {
            return Optional.empty();
        }
        String key = CacheKeys.projectResult(engineVersion.get(), info.sourceLanguage(), info.targetLanguage(),
                info.projectName(), filesJson, info.display());
        return cache.get("project_result", key).flatMap(this::parseCachedResult);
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
            LOG.warn("Resultado de proyecto en cache con formato invalido; se encola");
            return Optional.empty();
        }
    }

    private ObjectNode initialMetrics(ProjectRequest info) {
        ObjectNode metrics = mapper.createObjectNode();
        metrics.put("totalMs", 0);
        metrics.put("files", info.files());
        metrics.put("linesIn", info.lines());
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
