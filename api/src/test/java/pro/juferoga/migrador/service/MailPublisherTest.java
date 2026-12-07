package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.ArgumentMatchers.eq;
import static org.mockito.Mockito.doThrow;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.times;
import static org.mockito.Mockito.verify;
import static org.mockito.Mockito.when;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.nio.file.Files;
import java.nio.file.Path;
import java.time.Duration;
import java.time.Instant;
import java.util.List;
import java.util.stream.Stream;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.junit.jupiter.api.io.TempDir;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.model.MailMessage;
import pro.juferoga.migrador.model.RenderedMail;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.MailOutboxRepository;
import pro.juferoga.migrador.repository.UserRepository;

class MailPublisherTest {

    private static final Instant START = Instant.parse("2026-12-05T12:00:00.000Z");
    private static final String ADMIN = "raiz@ejemplo.test";
    private static final String OTHER_ADMIN = "jefa@ejemplo.test";

    private final RateLimiterTest.MutableClock clock = new RateLimiterTest.MutableClock(START);
    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private H2Database database;
    private MailOutboxRepository repository;
    private UserRepository users;
    private MailSender sender;

    @TempDir
    Path previews;

    @BeforeEach
    void setUp() {
        database = H2Database.create();
        repository = new MailOutboxRepository(database.dataSource());
        users = new UserRepository(database.dataSource());
        sender = mock(MailSender.class);
        when(sender.send(any(), any())).thenReturn("msg-1");
        database.update("INSERT INTO mail_state (name, at) VALUES ('projects_since', ?)", START.minusSeconds(3600));
    }

    private MailPublisher publisher(MailSettings settings) {
        return new MailPublisher(repository, sender, settings, registry, clock, false);
    }

    private UserDirectory directory(List<String> admins) {
        return new UserDirectory(users, registry, clock, Role.MIGRADOR, admins, 15, 300);
    }

    @Test
    void registrationEnqueuesOneMailPerAdminInTheSameTransaction() {
        directory(List.of(ADMIN, OTHER_ADMIN)).resolve("ana@ejemplo.test", "Ana");

        assertEquals(1, database.count("SELECT COUNT(*) FROM app_user"));
        assertEquals(2, database.count("SELECT COUNT(*) FROM mail_outbox WHERE kind = 'user_registered' "
                + "AND ref_id = 'ana@ejemplo.test' AND status = 'pending'"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM mail_outbox WHERE recipient = '" + ADMIN + "'"));
    }

    @Test
    void aFailingMailInsertRollsBackTheNewUser() {
        database.execute("DROP TABLE mail_outbox");

        assertThrows(DataAccessException.class,
                () -> directory(List.of(ADMIN)).resolve("ana@ejemplo.test", "Ana"));

        assertEquals(0, database.count("SELECT COUNT(*) FROM app_user"));
    }

    @Test
    void returningUsersAndTheAdminItselfDoNotTriggerMails() {
        UserDirectory directory = directory(List.of(ADMIN));
        directory.resolve(ADMIN, "Raiz");
        directory.resolve("ana@ejemplo.test", "Ana");
        clock.advance(Duration.ofMinutes(10));
        directory.resolve("ana@ejemplo.test", "Ana");

        assertEquals(1, database.count("SELECT COUNT(*) FROM mail_outbox"));
        assertEquals("ana@ejemplo.test", database.text("SELECT ref_id FROM mail_outbox"));
    }

    @Test
    void finishedProjectsOfAuthenticatedOwnersAreRelayedOnce() {
        project("20261205-00000000000000a1", "done", "ana@ejemplo.test", START.minusSeconds(60));
        project("20261205-00000000000000a2", "failed", "ana@ejemplo.test", START.minusSeconds(50));
        project("20261205-00000000000000a3", "done", "anonymous", START.minusSeconds(40));
        project("20261205-00000000000000a4", "running", "ana@ejemplo.test", START.minusSeconds(30));
        project("20261205-00000000000000a5", "done", "ana@ejemplo.test", START.minusSeconds(7200));
        job("20261205-00000000000000b1", "ana@ejemplo.test");
        MailPublisher publisher = publisher(MailFixtures.settings());

        assertEquals(2, publisher.relayProjects());
        assertEquals(0, publisher.relayProjects());

        assertEquals(2, database.count("SELECT COUNT(*) FROM mail_outbox WHERE kind = 'project_result'"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM mail_outbox WHERE recipient = 'anonymous'"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM mail_outbox WHERE ref_id LIKE '%b1'"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM mail_outbox WHERE event_key = "
                + "'project:20261205-00000000000000a1'"));
    }

    @Test
    void anonymousRecipientIsNeverSentEvenIfARowSneaksIn() {
        project("20261205-00000000000000a1", "done", "anonymous", START.minusSeconds(60));
        enqueue(MailMessage.projectResult("20261205-00000000000000a1", "anonymous"));

        publisher(MailFixtures.settings()).drain();

        verify(sender, never()).send(any(), any());
        assertEquals("dropped", database.text("SELECT status FROM mail_outbox"));
        assertEquals(1.0, registry.counter(MailPublisher.DROPPED_METRIC, "reason", "invalid_recipient").count());
    }

    @Test
    void mailtrapDownKeepsTheMailPendingAndRetriesWithBackoff() {
        users.insert("ana@ejemplo.test", "Ana", Role.MIGRADOR, START);
        enqueue(MailMessage.userRegistered("ana@ejemplo.test", ADMIN));
        when(sender.send(any(), any()))
                .thenThrow(new MailSender.MailSendException("Mailtrap respondio HTTP 503", true))
                .thenReturn("msg-ok");
        MailPublisher publisher = publisher(MailFixtures.settings());

        assertEquals(0, publisher.drain());
        assertEquals("pending", database.text("SELECT status FROM mail_outbox"));
        assertEquals("1", database.text("SELECT attempts FROM mail_outbox"));
        assertEquals("Mailtrap respondio HTTP 503", database.text("SELECT last_error FROM mail_outbox"));
        assertEquals(1, publisher.failures());

        assertEquals(0, publisher.drain());
        verify(sender, times(1)).send(any(), any());

        clock.advance(Duration.ofMillis(1000));
        assertEquals(1, publisher.drain());
        assertEquals("sent", database.text("SELECT status FROM mail_outbox"));
        assertEquals("msg-ok", database.text("SELECT message_id FROM mail_outbox"));
        assertEquals(0, publisher.failures());
        assertEquals(1.0, registry.counter(MailPublisher.FAILED_METRIC, "kind", "user_registered", "outcome",
                "retry").count());
        assertEquals(1.0, registry.counter(MailPublisher.SENT_METRIC, "kind", "user_registered").count());
    }

    @Test
    void retriesStopAfterMaxAttemptsAndPermanentErrorsAreNotRetried() {
        users.insert("ana@ejemplo.test", "Ana", Role.MIGRADOR, START);
        users.insert("beto@ejemplo.test", "Beto", Role.MIGRADOR, START);
        enqueue(MailMessage.userRegistered("ana@ejemplo.test", ADMIN));
        when(sender.send(any(), any())).thenThrow(new MailSender.MailSendException("HTTP 503", true));
        MailPublisher publisher = publisher(MailFixtures.settings());

        for (int round = 0; round < 3; round++) {
            publisher.drain();
            clock.advance(Duration.ofMinutes(5));
        }
        assertEquals("failed", database.text("SELECT status FROM mail_outbox"));
        assertEquals("3", database.text("SELECT attempts FROM mail_outbox"));

        enqueue(MailMessage.userRegistered("beto@ejemplo.test", ADMIN));
        doThrow(new MailSender.MailSendException("HTTP 401", false)).when(sender).send(any(), any());
        publisher.drain();
        assertEquals(2, database.count("SELECT COUNT(*) FROM mail_outbox WHERE status = 'failed'"));
        assertEquals(2.0, registry.counter(MailPublisher.FAILED_METRIC, "kind", "user_registered", "outcome",
                "gave_up").count());
    }

    @Test
    void theSameEventIsEnqueuedAndSentOnlyOnce() throws Exception {
        users.insert("ana@ejemplo.test", "Ana", Role.MIGRADOR, START);
        MailMessage message = MailMessage.userRegistered("ana@ejemplo.test", ADMIN);
        assertTrue(enqueue(message));
        assertFalse(enqueue(message));
        MailPublisher publisher = publisher(MailFixtures.settings());

        assertEquals(1, publisher.drain());
        assertEquals(0, publisher.drain());
        clock.advance(Duration.ofHours(1));
        assertEquals(0, publisher.drain());
        assertFalse(enqueue(message));

        verify(sender, times(1)).send(eq(ADMIN), any(RenderedMail.class));
        assertEquals(1, database.count("SELECT COUNT(*) FROM mail_outbox"));
    }

    @Test
    void dailyCapDropsTheRestAndCountsThem() {
        for (String name : List.of("ana", "beto", "carla")) {
            users.insert(name + "@ejemplo.test", name, Role.MIGRADOR, START);
            enqueue(MailMessage.userRegistered(name + "@ejemplo.test", ADMIN));
        }
        MailPublisher publisher = publisher(MailFixtures.settings(true, "token", 2, null));

        assertEquals(2, publisher.drain());

        verify(sender, times(2)).send(any(), any());
        assertEquals(2, database.count("SELECT COUNT(*) FROM mail_outbox WHERE status = 'sent'"));
        assertEquals("daily_cap", database.text("SELECT last_error FROM mail_outbox WHERE status = 'dropped'"));
        assertEquals(1.0, registry.counter(MailPublisher.DROPPED_METRIC, "reason", "daily_cap").count());

        clock.advance(Duration.ofDays(1));
        users.insert("dora@ejemplo.test", "Dora", Role.MIGRADOR, clock.instant());
        enqueue(MailMessage.userRegistered("dora@ejemplo.test", ADMIN));
        assertEquals(1, publisher.drain());
    }

    @Test
    void disabledMailIsNotSentButCanBePreviewed() throws Exception {
        users.insert("ana@ejemplo.test", "Ana", Role.MIGRADOR, START);
        enqueue(MailMessage.userRegistered("ana@ejemplo.test", ADMIN));
        project("20261205-00000000000000a1", "done", "ana@ejemplo.test", START.minusSeconds(60));
        MailPublisher publisher = publisher(MailFixtures.settings(false, "token", 100, previews));

        publisher.relayProjects();
        assertEquals(0, publisher.drain());

        verify(sender, never()).send(any(), any());
        assertEquals(2, database.count("SELECT COUNT(*) FROM mail_outbox WHERE status = 'skipped'"));
        assertEquals(2.0, registry.counter(MailPublisher.DROPPED_METRIC, "reason", "disabled").count());
        try (Stream<Path> files = Files.list(previews)) {
            List<String> names = files.map(path -> path.getFileName().toString()).sorted().toList();
            assertEquals(5, names.size());
            assertTrue(names.contains("isotipo@2x.png"));
            assertTrue(names.stream().noneMatch(name -> name.contains("ana")));
        }
    }

    @Test
    void missingTokenBehavesLikeDisabled() {
        users.insert("ana@ejemplo.test", "Ana", Role.MIGRADOR, START);
        enqueue(MailMessage.userRegistered("ana@ejemplo.test", ADMIN));
        MailSettings settings = MailFixtures.settings(true, " ", 100, null);

        assertFalse(settings.active());
        publisher(settings).drain();

        verify(sender, never()).send(any(), any());
        assertEquals("skipped", database.text("SELECT status FROM mail_outbox"));
    }

    @Test
    void projectMailGoesToTheOwnerWithTheProjectSummary() {
        project("20261205-00000000000000a1", "done", "ana@ejemplo.test", START.minusSeconds(60));
        MailPublisher publisher = publisher(MailFixtures.settings());
        publisher.relayProjects();

        assertEquals(1, publisher.drain());

        verify(sender).send(eq("ana@ejemplo.test"), any(RenderedMail.class));
        assertEquals("sent", database.text("SELECT status FROM mail_outbox"));
    }

    @Test
    void vanishedSourcesAreDropped() {
        enqueue(MailMessage.userRegistered("nadie@ejemplo.test", ADMIN));

        publisher(MailFixtures.settings()).drain();

        verify(sender, never()).send(any(), any());
        assertEquals("missing_source", database.text("SELECT last_error FROM mail_outbox"));
    }

    @Test
    void housekeepingRemovesOldFinishedRows() {
        users.insert("ana@ejemplo.test", "Ana", Role.MIGRADOR, START);
        enqueue(MailMessage.userRegistered("ana@ejemplo.test", ADMIN));
        MailPublisher publisher = publisher(MailFixtures.settings());
        publisher.drain();

        clock.advance(Duration.ofDays(31));
        publisher.housekeeping();

        assertEquals(0, database.count("SELECT COUNT(*) FROM mail_outbox"));
    }

    private boolean enqueue(MailMessage message) {
        try (var connection = database.connect()) {
            return MailOutboxRepository.enqueue(connection, message, clock.instant());
        } catch (java.sql.SQLException exception) {
            throw new IllegalStateException(exception);
        }
    }

    private void project(String id, String status, String owner, Instant createdAt) {
        database.update("INSERT INTO project_job (id, created_at, updated_at, finished_at, status, source_language, "
                + "target_language, project_name, archive_sha256, files_json, metrics_json, owner) "
                + "VALUES (?, ?, ?, ?, ?, 'cobol', 'java', 'Cartera', ?, '[]', ?, ?)", id, createdAt, createdAt,
                createdAt, status, "0".repeat(64), MailFixtures.METRICS, owner);
    }

    private void job(String id, String owner) {
        database.update("INSERT INTO migration_job (id, created_at, updated_at, status, source_language, "
                + "target_language, code_sha256, source_code, metrics_json, owner) "
                + "VALUES (?, ?, ?, 'done', 'cobol', 'java', ?, 'x', '{}', ?)", id, START, START, "0".repeat(64),
                owner);
    }
}
