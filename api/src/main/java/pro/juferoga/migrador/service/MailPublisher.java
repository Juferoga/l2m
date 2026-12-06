package pro.juferoga.migrador.service;

import io.micrometer.core.instrument.MeterRegistry;
import io.quarkus.runtime.ShutdownEvent;
import io.quarkus.runtime.StartupEvent;
import jakarta.enterprise.context.ApplicationScoped;
import jakarta.enterprise.event.Observes;
import jakarta.inject.Inject;
import java.io.IOException;
import java.nio.file.Files;
import java.nio.file.Path;
import java.sql.Connection;
import java.sql.SQLException;
import java.time.Clock;
import java.time.Duration;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.Optional;
import java.util.concurrent.atomic.AtomicLong;
import org.jboss.logging.Logger;
import pro.juferoga.migrador.config.MailConfig;
import pro.juferoga.migrador.config.MigradorConfig;
import pro.juferoga.migrador.model.MailMessage;
import pro.juferoga.migrador.model.MailProject;
import pro.juferoga.migrador.model.MailRow;
import pro.juferoga.migrador.model.MailUser;
import pro.juferoga.migrador.model.RenderedMail;
import pro.juferoga.migrador.repository.MailOutboxRepository;

@ApplicationScoped
public class MailPublisher {

    public static final String SENT_METRIC = "migrador.mail.sent";
    public static final String FAILED_METRIC = "migrador.mail.failed";
    public static final String DROPPED_METRIC = "migrador.mail.dropped";
    public static final String ENQUEUED_METRIC = "migrador.mail.enqueued";
    public static final String PENDING_METRIC = "migrador.mail.pending";
    public static final String DAILY_CAP = "daily_cap";
    public static final String DISABLED = "disabled";
    public static final String MISSING_SOURCE = "missing_source";
    public static final String INVALID_RECIPIENT = "invalid_recipient";

    private static final Logger LOG = Logger.getLogger(MailPublisher.class);
    private static final int RELAY_BATCH = 200;
    private static final int CLEANUP_BATCH = 1000;
    private static final long HOUSEKEEPING_MS = 60_000;

    private final MailOutboxRepository repository;
    private final MailRenderer renderer;
    private final MailSender sender;
    private final MailSettings settings;
    private final MeterRegistry registry;
    private final Clock clock;
    private final boolean runThread;
    private final AtomicLong pending = new AtomicLong();
    private volatile boolean running;
    private volatile Thread thread;
    private int failures;
    private Instant lastHousekeeping = Instant.EPOCH;

    @Inject
    public MailPublisher(MailOutboxRepository repository, MailtrapClient sender, MailConfig mail,
            MigradorConfig config, MeterRegistry registry, Clock clock) {
        this(repository, sender, MailSettings.of(mail), registry, clock, config.outboxEnabled());
    }

    public MailPublisher(MailOutboxRepository repository, MailSender sender, MailSettings settings,
            MeterRegistry registry, Clock clock, boolean runThread) {
        this.repository = repository;
        this.sender = sender;
        this.settings = settings;
        this.renderer = new MailRenderer(settings);
        this.registry = registry;
        this.clock = clock;
        this.runThread = runThread;
        registry.gauge(PENDING_METRIC, pending);
    }

    void start(@Observes StartupEvent event) {
        if (!runThread) {
            return;
        }
        if (!settings.active()) {
            LOG.infof("Correos apagados (MAIL_ENABLED=%s, token %s); se registran sin enviar%s", settings.enabled(),
                    settings.apiToken().isBlank() ? "ausente" : "presente",
                    settings.previewDir() == null ? "" : " y se escriben en MAIL_PREVIEW_DIR");
        }
        running = true;
        thread = Thread.ofPlatform().name("migrador-mail").daemon(true).start(this::loop);
    }

    void stop(@Observes ShutdownEvent event) {
        running = false;
        Thread current = thread;
        if (current != null) {
            current.interrupt();
        }
    }

    public MailRenderer renderer() {
        return renderer;
    }

    int failures() {
        return failures;
    }

    private void loop() {
        while (running) {
            try {
                relayProjects();
                drain();
                housekeepingIfDue();
            } catch (RuntimeException exception) {
                LOG.warnf("Publicador de correos: %s", exception.getClass().getSimpleName());
            }
            long pause = failures == 0 ? settings.pollMs() : settings.backoffMs(failures);
            try {
                Thread.sleep(Math.max(100, Math.min(pause, settings.maxBackoffMs())));
            } catch (InterruptedException exception) {
                Thread.currentThread().interrupt();
                return;
            }
        }
    }

    public int relayProjects() {
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        try {
            Instant floor = now.minus(settings.projectLookback());
            Instant since = repository.projectsSince().filter(at -> at.isAfter(floor)).orElse(floor);
            int added = repository.enqueueFinishedProjects(since, now, RELAY_BATCH);
            if (added > 0) {
                registry.counter(ENQUEUED_METRIC, "kind", MailMessage.PROJECT_RESULT).increment(added);
            }
            return added;
        } catch (SQLException exception) {
            if (exception.getErrorCode() != 1062 && !"23505".equals(exception.getSQLState())) {
                LOG.warnf("No se pudieron encolar correos de proyectos: %s", exception.getSQLState());
            }
            return 0;
        }
    }

    public int drain() {
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        Instant dayStart = now.truncatedTo(ChronoUnit.DAYS);
        int sent = 0;
        try (Connection connection = repository.connection()) {
            connection.setTransactionIsolation(Connection.TRANSACTION_READ_COMMITTED);
            connection.setAutoCommit(false);
            try {
                List<MailRow> rows = repository.lockPending(connection, now, settings.batchSize());
                long today = rows.isEmpty() ? 0 : repository.sentSince(connection, dayStart);
                for (MailRow row : rows) {
                    Outcome outcome = process(connection, row, today, now);
                    if (outcome == Outcome.SENT) {
                        sent++;
                        today++;
                    } else if (outcome == Outcome.RETRY) {
                        break;
                    }
                }
                connection.commit();
            } catch (SQLException | RuntimeException exception) {
                connection.rollback();
                throw exception;
            }
        } catch (SQLException exception) {
            failures++;
            LOG.warnf("Correos sin base de datos: %s", exception.getSQLState());
            return sent;
        }
        if (sent > 0) {
            failures = 0;
        }
        return sent;
    }

    private enum Outcome {
        SENT, FINISHED, RETRY
    }

    private Outcome process(Connection connection, MailRow row, long today, Instant now) throws SQLException {
        MailMessage message = row.message();
        if (!MailText.email(message.recipient())) {
            return drop(connection, row, INVALID_RECIPIENT, now);
        }
        Optional<RenderedMail> rendered = render(connection, message);
        if (rendered.isEmpty()) {
            return drop(connection, row, MISSING_SOURCE, now);
        }
        if (!settings.active()) {
            preview(message, rendered.get());
            LOG.infof("Correo no enviado (envio apagado) kind=%s evento=%s", message.kind(), message.eventTag());
            repository.markFinished(connection, row.id(), MailOutboxRepository.SKIPPED, DISABLED, now);
            registry.counter(DROPPED_METRIC, "reason", DISABLED).increment();
            return Outcome.FINISHED;
        }
        if (today >= settings.dailyCap()) {
            LOG.warnf("Tope diario de correos alcanzado (%d); se descarta kind=%s evento=%s", settings.dailyCap(),
                    message.kind(), message.eventTag());
            return drop(connection, row, DAILY_CAP, now);
        }
        try {
            String messageId = sender.send(message.recipient(), rendered.get());
            repository.markSent(connection, row.id(), messageId, now);
            registry.counter(SENT_METRIC, "kind", message.kind()).increment();
            LOG.infof("Correo enviado kind=%s evento=%s", message.kind(), message.eventTag());
            return Outcome.SENT;
        } catch (MailSender.MailSendException exception) {
            int attempt = row.attempts() + 1;
            if (!exception.retryable() || attempt >= settings.maxAttempts()) {
                repository.markRetry(connection, row.id(), now, exception.getMessage());
                repository.markFinished(connection, row.id(), MailOutboxRepository.FAILED, exception.getMessage(),
                        now);
                registry.counter(FAILED_METRIC, "kind", message.kind(), "outcome", "gave_up").increment();
                LOG.warnf("Correo descartado tras %d intentos kind=%s evento=%s: %s", attempt, message.kind(),
                        message.eventTag(), exception.getMessage());
                return Outcome.FINISHED;
            }
            repository.markRetry(connection, row.id(), now.plusMillis(settings.backoffMs(attempt)),
                    exception.getMessage());
            registry.counter(FAILED_METRIC, "kind", message.kind(), "outcome", "retry").increment();
            failures++;
            LOG.warnf("Correo pendiente de reintento %d kind=%s evento=%s: %s", attempt, message.kind(),
                    message.eventTag(), exception.getMessage());
            return Outcome.RETRY;
        }
    }

    private Outcome drop(Connection connection, MailRow row, String reason, Instant now) throws SQLException {
        repository.markFinished(connection, row.id(), MailOutboxRepository.DROPPED, reason, now);
        registry.counter(DROPPED_METRIC, "reason", reason).increment();
        return Outcome.FINISHED;
    }

    Optional<RenderedMail> render(Connection connection, MailMessage message) throws SQLException {
        if (MailMessage.USER_REGISTERED.equals(message.kind())) {
            Optional<MailUser> user = repository.loadUser(connection, message.refId());
            return user.map(renderer::userRegistered);
        }
        if (MailMessage.PROJECT_RESULT.equals(message.kind())) {
            Optional<MailProject> project = repository.loadProject(connection, message.refId())
                    .filter(found -> MailText.id(found.id()))
                    .filter(found -> "done".equals(found.status()) || "failed".equals(found.status()))
                    .filter(found -> message.recipient().equals(found.owner()));
            return project.map(renderer::projectResult);
        }
        return Optional.empty();
    }

    private void preview(MailMessage message, RenderedMail mail) {
        Path dir = settings.previewDir();
        if (dir == null) {
            return;
        }
        String base = message.kind() + "-" + message.eventTag();
        try {
            Files.createDirectories(dir);
            Files.writeString(dir.resolve(base + ".html"), MailRenderer.forBrowser(mail.html()));
            Files.write(dir.resolve(MailRenderer.LOGO_FILE), MailRenderer.logoBytes());
            Files.writeString(dir.resolve(base + ".txt"), mail.subject() + "\n\n" + mail.text());
        } catch (IOException exception) {
            LOG.warnf("No se pudo escribir la vista previa %s: %s", base, exception.getClass().getSimpleName());
        }
    }

    private void housekeepingIfDue() {
        Instant now = clock.instant();
        if (Duration.between(lastHousekeeping, now).toMillis() < HOUSEKEEPING_MS) {
            return;
        }
        lastHousekeeping = now;
        housekeeping();
    }

    public void housekeeping() {
        Instant now = clock.instant().truncatedTo(ChronoUnit.MILLIS);
        try {
            pending.set(repository.pending());
            repository.cleanup(now.minus(settings.retention()), CLEANUP_BATCH);
        } catch (SQLException exception) {
            LOG.warnf("Mantenimiento de correos fallido: %s", exception.getSQLState());
        }
    }
}
