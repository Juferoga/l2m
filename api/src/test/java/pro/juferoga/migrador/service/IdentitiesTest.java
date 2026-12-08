package pro.juferoga.migrador.service;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import io.micrometer.core.instrument.simple.SimpleMeterRegistry;
import java.time.Clock;
import java.time.Instant;
import java.time.ZoneOffset;
import java.util.List;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.ForbiddenException;
import pro.juferoga.migrador.exception.InvalidRequestException;
import pro.juferoga.migrador.exception.UnauthenticatedException;
import pro.juferoga.migrador.model.Identity;
import pro.juferoga.migrador.model.ReadScope;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.repository.H2Database;
import pro.juferoga.migrador.repository.UserRepository;

class IdentitiesTest {

    private static final String PROXY = "172.28.10.10";

    private final H2Database database = H2Database.create();
    private final UserRepository repository = new UserRepository(database.dataSource());
    private final UserDirectory directory = new UserDirectory(repository, new SimpleMeterRegistry(),
            Clock.fixed(Instant.parse("2026-12-05T10:00:00Z"), ZoneOffset.UTC), Role.MIGRADOR,
            List.of("raiz@ejemplo.test"), 15, 300);
    private final Owners owners = new Owners(new TrustedProxies(List.of(PROXY)));
    private final Identities optional = new Identities(owners, directory, false, Role.MIGRADOR);
    private final Identities required = new Identities(owners, directory, true, Role.MIGRADOR);

    @Test
    void trustedIdentityIsNormalizedAndRegistered() {
        Identity identity = optional.resolve(PROXY, " Ana@Ejemplo.TEST ", "Ana\u0007 Ficticia");
        assertEquals("ana@ejemplo.test", identity.user());
        assertEquals(Role.MIGRADOR, identity.role());
        assertTrue(identity.authenticated());
        assertEquals("Ana Ficticia", identity.displayName());
        assertTrue(repository.find("ana@ejemplo.test").isPresent());
        assertEquals(Role.ADMIN, optional.resolve(PROXY, "raiz@ejemplo.test", null).role());
    }

    @Test
    void forgedHeaderFromAnUntrustedPeerIsAnonymousAndNeverRegistered() {
        Identity identity = optional.resolve("203.0.113.7", "raiz@ejemplo.test", "Raiz");
        assertEquals(Owners.ANONYMOUS, identity.user());
        assertFalse(identity.authenticated());
        assertEquals(Role.MIGRADOR, identity.role());
        assertEquals(0, repository.count(null, true));
        assertThrows(UnauthenticatedException.class, () -> required.resolve("203.0.113.7", "raiz@ejemplo.test", null));
    }

    @Test
    void authRequiredRejectsMissingIdentityAndAnonymousRoleIsConfigurable() {
        assertThrows(UnauthenticatedException.class, () -> required.resolve(PROXY, null, null));
        assertThrows(UnauthenticatedException.class, () -> required.resolve(PROXY, "Anonymous", null));
        assertEquals("ana@ejemplo.test", required.resolve(PROXY, "ana@ejemplo.test", null).user());
        Identities auditing = new Identities(owners, directory, false, Role.AUDITOR);
        assertEquals(Role.AUDITOR, auditing.resolve(null, null, null).role());
        assertEquals(Role.MIGRADOR, Identities.anonymousRole("migrador"));
        assertThrows(IllegalStateException.class, () -> Identities.anonymousRole("nadie"));
    }

    @Test
    void scopeAllIsOnlyForAuditorsAndAdmins() {
        Identity migrador = new Identity("a@x.test", Role.MIGRADOR, true, null);
        Identity auditor = new Identity("b@x.test", Role.AUDITOR, true, null);
        Identity admin = new Identity("c@x.test", Role.ADMIN, true, null);
        assertEquals(ReadScope.OWN, Identities.scope(null, migrador));
        assertEquals(ReadScope.OWN, Identities.scope("mine", auditor));
        assertThrows(ForbiddenException.class, () -> Identities.scope("all", migrador));
        assertEquals(ReadScope.ALL, Identities.scope("all", auditor));
        assertEquals(ReadScope.ALL, Identities.scope("all", admin));
        assertThrows(InvalidRequestException.class, () -> Identities.scope("todo", admin));
    }

    @Test
    void writeAndAdminChecks() {
        assertThrows(ForbiddenException.class,
                () -> Identities.requireWriter(new Identity("b@x.test", Role.AUDITOR, true, null)));
        Identities.requireWriter(new Identity("a@x.test", Role.MIGRADOR, true, null));
        Identities.requireWriter(new Identity("c@x.test", Role.ADMIN, true, null));
        assertThrows(ForbiddenException.class,
                () -> Identities.requireAdmin(new Identity("a@x.test", Role.MIGRADOR, true, null)));
        assertThrows(ForbiddenException.class,
                () -> Identities.requireAdmin(new Identity("b@x.test", Role.AUDITOR, true, null)));
    }

    @Test
    void displayNamesAreCleanedAndBounded() {
        assertNull(Identities.displayName("   "));
        assertNull(Identities.displayName(null));
        assertEquals(Identities.MAX_NAME, Identities.displayName("n".repeat(500)).length());
    }
}
