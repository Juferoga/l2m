package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.ArgumentMatchers.any;
import static org.mockito.Mockito.never;
import static org.mockito.Mockito.spy;
import static org.mockito.Mockito.times;
import static org.mockito.Mockito.verify;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.time.Clock;
import java.time.Instant;
import java.time.ZoneId;
import java.time.ZoneOffset;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.LogRecord;
import java.util.logging.Logger;
import org.jboss.logmanager.ExtLogRecord;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.model.UserView;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.UserRepository;

class UserDirectoryTest {

    static final class MovingClock extends Clock {
        Instant now = Instant.parse("2026-12-05T10:00:00Z");

        void advance(long seconds) {
            now = now.plusSeconds(seconds);
        }

        @Override
        public ZoneId getZone() {
            return ZoneOffset.UTC;
        }

        @Override
        public Clock withZone(ZoneId zone) {
            return this;
        }

        @Override
        public Instant instant() {
            return now;
        }
    }

    private final H2Database database = H2Database.create();
    private final UserRepository repository = spy(new UserRepository(database.dataSource()));
    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private final MovingClock clock = new MovingClock();
    private final UserDirectory directory = new UserDirectory(repository, registry, clock, Role.MIGRADOR,
            List.of(" Raiz@Ejemplo.test "), 15, 300);

    @Test
    void firstSightingRegistersWithTheDefaultRole() {
        assertEquals(Role.MIGRADOR, directory.resolve("ana@ejemplo.test", "Ana").role());
        assertEquals(Role.MIGRADOR, repository.find("ana@ejemplo.test").orElseThrow().role());
        assertEquals("Ana", repository.find("ana@ejemplo.test").orElseThrow().displayName());
        assertEquals(1.0, registry.counter(UserDirectory.REGISTERED_METRIC, "role", "migrador").count());
    }

    @Test
    void theDefaultRoleIsConfigurableButNeverAdmin() {
        UserDirectory auditors = new UserDirectory(repository, registry, clock, Role.AUDITOR, List.of(), 15, 300);
        assertEquals(Role.AUDITOR, auditors.resolve("luis@ejemplo.test", null).role());
        assertEquals(Role.AUDITOR, UserDirectory.defaultRole("auditor"));
        assertThrows(IllegalStateException.class, () -> UserDirectory.defaultRole("admin"));
        assertThrows(IllegalStateException.class, () -> UserDirectory.defaultRole("root"));
    }

    @Test
    void adminEmailsBootstrapAdminsOnFirstLoginAndLater() {
        assertEquals(Role.ADMIN, directory.resolve("raiz@ejemplo.test", null).role());
        assertTrue(directory.pinned("RAIZ@ejemplo.test"));

        repository.insert("jefa@ejemplo.test", null, Role.MIGRADOR, clock.instant());
        UserDirectory later = new UserDirectory(repository, registry, clock, Role.MIGRADOR,
                List.of("jefa@ejemplo.test"), 15, 300);
        assertEquals(Role.ADMIN, later.resolve("jefa@ejemplo.test", null).role());
        assertEquals(Role.ADMIN, repository.find("jefa@ejemplo.test").orElseThrow().role());
        assertEquals("ADMIN_EMAILS", repository.find("jefa@ejemplo.test").orElseThrow().updatedBy());
    }

    @Test
    void lastSeenIsWrittenAtMostEveryFiveMinutes() {
        directory.resolve("ana@ejemplo.test", null);
        for (int i = 0; i < 20; i++) {
            clock.advance(14);
            directory.resolve("ana@ejemplo.test", null);
        }
        verify(repository, never()).touch(any(), any(), any());
        clock.advance(60);
        directory.resolve("ana@ejemplo.test", null);
        clock.advance(16);
        directory.resolve("ana@ejemplo.test", null);
        verify(repository, times(1)).touch(any(), any(), any());
        assertEquals(clock.instant().minusSeconds(16), repository.find("ana@ejemplo.test").orElseThrow().lastSeenAt());
    }

    @Test
    void cachedRolesExpireWithinTheTtlAndLocalChangesApplyAtOnce() {
        repository.insert("raiz@ejemplo.test", null, Role.ADMIN, clock.instant());
        assertEquals(Role.MIGRADOR, directory.resolve("ana@ejemplo.test", null).role());

        repository.changeRole("ana@ejemplo.test", Role.AUDITOR, "otro-nodo", clock.instant());
        clock.advance(10);
        assertEquals(Role.MIGRADOR, directory.resolve("ana@ejemplo.test", null).role());
        clock.advance(6);
        assertEquals(Role.AUDITOR, directory.resolve("ana@ejemplo.test", null).role());

        UserView view = directory.changeRole("raiz@ejemplo.test", "ana@ejemplo.test", "migrador");
        assertEquals(Role.MIGRADOR, view.role());
        assertEquals(Role.MIGRADOR, directory.resolve("ana@ejemplo.test", null).role());
        assertEquals(1.0, registry.counter(UserDirectory.ROLE_CHANGES_METRIC, "from", "auditor", "to", "migrador")
                .count());
    }

    @Test
    void theCacheTtlIsCappedAtThirtySeconds() {
        UserDirectory slow = new UserDirectory(repository, registry, clock, Role.MIGRADOR, List.of(), 3600, 300);
        slow.resolve("ana@ejemplo.test", null);
        repository.insert("raiz@ejemplo.test", null, Role.ADMIN, clock.instant());
        repository.changeRole("ana@ejemplo.test", Role.AUDITOR, "otro-nodo", clock.instant());
        clock.advance(31);
        assertEquals(Role.AUDITOR, slow.resolve("ana@ejemplo.test", null).role());
    }

    @Test
    void pinnedAdminsCannotBeDemoted() {
        directory.resolve("raiz@ejemplo.test", null);
        directory.resolve("ana@ejemplo.test", null);
        directory.changeRole("raiz@ejemplo.test", "ana@ejemplo.test", "admin");
        ConflictException conflict = assertThrows(ConflictException.class,
                () -> directory.changeRole("ana@ejemplo.test", "raiz@ejemplo.test", "auditor"));
        assertEquals(UserDirectory.ADMIN_PINNED, conflict.code());
        assertEquals(Role.ADMIN, directory.changeRole("ana@ejemplo.test", "RAIZ@ejemplo.test", "admin").role());
    }

    @Test
    void theLastAdminIsProtected() {
        UserDirectory open = new UserDirectory(repository, registry, clock, Role.MIGRADOR, List.of(), 15, 300);
        repository.insert("unica@ejemplo.test", null, Role.ADMIN, clock.instant());
        ConflictException conflict = assertThrows(ConflictException.class,
                () -> open.changeRole("unica@ejemplo.test", "unica@ejemplo.test", "migrador"));
        assertEquals(UserRepository.LAST_ADMIN, conflict.code());
    }

    @Test
    void rejectsUnknownUsersAndRoles() {
        assertThrows(NotFoundException.class, () -> directory.changeRole("raiz@ejemplo.test", "nadie@x.test", "auditor"));
        assertThrows(NotFoundException.class, () -> directory.changeRole("raiz@ejemplo.test", "a b", "auditor"));
        assertThrows(InvalidRequestException.class, () -> directory.changeRole("raiz@ejemplo.test", "a@x.test", "root"));
        assertThrows(InvalidRequestException.class, () -> directory.list(null, null, "x".repeat(101)));
    }

    @Test
    void listMarksPinnedUsersAndOmitsNothingRequired() {
        directory.resolve("raiz@ejemplo.test", null);
        clock.advance(1);
        directory.resolve("ana@ejemplo.test", "Ana");
        Page<UserView> page = directory.list("10", "0", "  ");
        assertEquals(2, page.total());
        UserView raiz = page.items().get(0);
        assertEquals("raiz@ejemplo.test", raiz.email());
        assertTrue(raiz.pinned());
        assertNull(raiz.displayName());
        assertFalse(page.items().get(1).pinned());
        assertEquals(1, directory.list(null, null, "ANA").total());
    }

    @Test
    void auditLinesCarryAKeyedHashInsteadOfTheEmail() {
        AuditHasher audit = new AuditHasher("clave-de-prueba-con-32-caracteres!".getBytes(StandardCharsets.UTF_8));
        UserDirectory audited = new UserDirectory(repository, registry, clock, Role.MIGRADOR,
                List.of("raiz@ejemplo.test"), 15, 300, audit);
        List<String> lines = new ArrayList<>();
        Handler handler = new Handler() {
            @Override
            public void publish(LogRecord record) {
                lines.add(record instanceof ExtLogRecord ext ? ext.getFormattedMessage() : record.getMessage());
            }

            @Override
            public void flush() {
            }

            @Override
            public void close() {
            }
        };
        Logger logger = Logger.getLogger(UserDirectory.class.getName());
        logger.addHandler(handler);
        try {
            audited.resolve("raiz@ejemplo.test", "Raiz");
            audited.resolve("ana@ejemplo.test", "Ana");
            audited.changeRole("raiz@ejemplo.test", "ana@ejemplo.test", "auditor");
        } finally {
            logger.removeHandler(handler);
        }
        String ana = audit.subject("ana@ejemplo.test");
        String raiz = audit.subject("raiz@ejemplo.test");
        List<String> auditLines = lines.stream().filter(line -> line.startsWith("audit ")).toList();
        assertEquals(3, auditLines.size(), lines.toString());
        assertTrue(auditLines.contains("audit user_registered user=" + ana + " role=migrador"), lines.toString());
        assertTrue(auditLines.contains("audit role_changed actor=" + raiz + " user=" + ana + " from=migrador to=auditor"),
                lines.toString());
        assertTrue(auditLines.stream().noneMatch(line -> line.contains("@")), lines.toString());
    }
}
