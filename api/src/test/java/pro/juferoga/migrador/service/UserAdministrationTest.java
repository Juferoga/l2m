package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.nio.charset.StandardCharsets;
import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.LogRecord;
import java.util.logging.Logger;
import org.jboss.logmanager.ExtLogRecord;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.ForbiddenException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.JourneyBatch;
import pro.juferoga.migrador.model.JourneyEvent;
import pro.juferoga.migrador.model.JourneyState;
import pro.juferoga.migrador.model.JourneyStatus;
import pro.juferoga.migrador.model.Page;
import pro.juferoga.migrador.model.RevealedEmail;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.model.UserActivity;
import pro.juferoga.migrador.model.UserView;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.JourneyRepository;
import pro.juferoga.migrador.repository.UserRepository;

class UserAdministrationTest {

    private static final String RAIZ = "raiz@ejemplo.test";
    private static final String JEFA = "jefa@ejemplo.test";
    private static final String ANA = "ana@ejemplo.test";

    private final H2Database database = H2Database.create();
    private final UserRepository users = new UserRepository(database.dataSource());
    private final SimpleMeterRegistry registry = new SimpleMeterRegistry();
    private final UserDirectoryTest.MovingClock clock = new UserDirectoryTest.MovingClock();
    private final AuditHasher audit = new AuditHasher("clave-de-prueba-con-32-caracteres!".getBytes(
            StandardCharsets.UTF_8));
    private final UserDirectory directory = new UserDirectory(users, registry, clock, Role.MIGRADOR, List.of(RAIZ), 15,
            300, audit);
    private final JourneyService journeys = new JourneyService(new JourneyRepository(database.dataSource()), registry,
            clock);
    private final UserAdministration administration = new UserAdministration(directory, users, journeys, registry,
            clock, audit);
    private final Identity raiz = identity(RAIZ, null);
    private final Identity jefa = identity(JEFA, null);

    private Identity identity(String email, String name) {
        return new Identity(email, directory.resolve(email, name).role(), true, directory.resolve(email, name)
                .displayName());
    }

    private Identity promoted(Identity who) {
        directory.changeRole(RAIZ, who.user(), "admin");
        return new Identity(who.user(), Role.ADMIN, true, who.displayName());
    }

    private String idOf(String email) {
        return users.find(email).orElseThrow().publicId();
    }

    @Test
    void theListMasksEmailsAndAddsActivityTourAndSelf() {
        clock.advance(1);
        Identity ana = identity(ANA, "Ana");
        database.job("migration_job", "m1", ANA, "done", clock.instant());
        database.job("project_job", "p1", ANA, "failed", clock.instant());
        journeys.record(ana, "principal", new JourneyBatch(1, List.of(new JourneyEvent(4, "completed"))));

        Page<UserView> page = administration.list(raiz, "10", "0", "  ");
        assertEquals(3, page.total());
        UserView first = page.items().stream().filter(UserView::self).findFirst().orElseThrow();
        assertEquals("ra•••@ej•••.test", first.email());
        assertTrue(first.self());
        assertTrue(first.pinned());
        assertEquals(idOf(RAIZ), first.id());
        assertEquals(UserActivity.NONE, first.activity());
        assertNull(first.tour());
        UserView row = page.items().stream().filter(view -> "Ana".equals(view.displayName())).findFirst()
                .orElseThrow();
        assertFalse(row.self());
        assertFalse(row.pinned());
        assertEquals(new UserActivity(1, 1, 1, clock.instant()), row.activity());
        assertEquals(new JourneyState(null, 1, JourneyStatus.COMPLETED, 4), row.tour());
        assertTrue(page.items().stream().noneMatch(view -> view.email().contains("ejemplo")));
    }

    @Test
    void onlyARevealingAdminCanSearchByEmail() {
        identity(ANA, "Ana");
        Identity admin = promoted(jefa);
        assertEquals(1, administration.list(raiz, null, null, "ANA@").total());
        assertEquals(0, administration.list(admin, null, null, "ana@").total());
        assertEquals(1, administration.list(admin, null, null, "Ana").total());
        assertThrows(InvalidRequestException.class, () -> administration.list(raiz, null, null, "x".repeat(101)));
    }

    @Test
    void rolesChangeByPublicId() {
        identity(ANA, null);
        UserView changed = administration.changeRole(raiz, idOf(ANA).toUpperCase(), "auditor");
        assertEquals(Role.AUDITOR, changed.role());
        assertEquals(idOf(ANA), changed.id());
        assertEquals("an•••@ej•••.test", changed.email());
        assertEquals(Role.AUDITOR, users.find(ANA).orElseThrow().role());
        assertEquals(Role.MIGRADOR, administration.changeRole(raiz, " Ana@Ejemplo.test ", "migrador").role());
        assertThrows(NotFoundException.class, () -> administration.changeRole(raiz, "nadie@ejemplo.test", "auditor"));
        assertThrows(NotFoundException.class, () -> administration.changeRole(raiz, "ana", "auditor"));
        assertThrows(NotFoundException.class,
                () -> administration.changeRole(raiz, "00000000-0000-0000-0000-000000000000", "auditor"));
        assertThrows(NotFoundException.class, () -> administration.changeRole(raiz, null, "auditor"));
        assertThrows(ConflictException.class, () -> administration.changeRole(raiz, idOf(RAIZ), "migrador"));
    }

    @Test
    void onlyPinnedAdminsRevealAndEachRevealIsAudited() {
        identity(ANA, null);
        Identity admin = promoted(jefa);
        ForbiddenException forbidden = assertThrows(ForbiddenException.class,
                () -> administration.reveal(admin, idOf(ANA)));
        assertEquals(UserAdministration.REVEAL_FORBIDDEN, forbidden.code());
        assertThrows(NotFoundException.class, () -> administration.reveal(raiz, "no-es-un-id"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM email_reveal"));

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
        Logger logger = Logger.getLogger(UserAdministration.class.getName());
        logger.addHandler(handler);
        RevealedEmail revealed;
        try {
            revealed = administration.reveal(raiz, idOf(ANA));
        } finally {
            logger.removeHandler(handler);
        }
        assertEquals(new RevealedEmail(idOf(ANA), ANA), revealed);
        assertEquals(1, database.count("SELECT COUNT(*) FROM email_reveal WHERE actor = '" + RAIZ + "'"));
        assertEquals(1.0, registry.counter(UserAdministration.REVEALED_METRIC).count());
        assertEquals(List.of("audit email_revealed actor=" + audit.subject(RAIZ) + " user=" + audit.subject(ANA)),
                lines);
    }
}
