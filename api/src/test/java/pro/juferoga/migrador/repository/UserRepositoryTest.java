package pro.juferoga.migrador.repository;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.time.Instant;
import java.util.List;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.AppUser;
import pro.juferoga.migrador.model.Role;

class UserRepositoryTest {

    private static final Instant NOW = Instant.parse("2026-12-05T10:00:00Z");

    private final H2Database database = H2Database.create();
    private final UserRepository repository = new UserRepository(database.dataSource());

    @Test
    void insertsOnceAndReadsBack() {
        assertTrue(repository.insert("ana@ejemplo.test", "Ana", Role.MIGRADOR, NOW));
        assertFalse(repository.insert("ana@ejemplo.test", "Otra", Role.ADMIN, NOW));
        AppUser user = repository.find("ana@ejemplo.test").orElseThrow();
        assertEquals(Role.MIGRADOR, user.role());
        assertEquals("Ana", user.displayName());
        assertEquals(NOW, user.createdAt());
        assertEquals(NOW, user.lastSeenAt());
        assertEquals("registro", user.updatedBy());
    }

    @Test
    void theLastAdminCannotBeDemoted() {
        repository.insert("raiz@ejemplo.test", null, Role.ADMIN, NOW);
        repository.insert("ana@ejemplo.test", null, Role.MIGRADOR, NOW);
        ConflictException conflict = assertThrows(ConflictException.class,
                () -> repository.changeRole("raiz@ejemplo.test", Role.AUDITOR, "raiz@ejemplo.test", NOW));
        assertEquals(UserRepository.LAST_ADMIN, conflict.code());
        assertEquals(Role.ADMIN, repository.find("raiz@ejemplo.test").orElseThrow().role());

        assertEquals(Role.MIGRADOR, repository.changeRole("ana@ejemplo.test", Role.ADMIN, "raiz@ejemplo.test", NOW));
        assertEquals(Role.ADMIN, repository.changeRole("raiz@ejemplo.test", Role.AUDITOR, "ana@ejemplo.test", NOW));
        AppUser demoted = repository.find("raiz@ejemplo.test").orElseThrow();
        assertEquals(Role.AUDITOR, demoted.role());
        assertEquals("ana@ejemplo.test", demoted.updatedBy());
        assertThrows(ConflictException.class,
                () -> repository.changeRole("ana@ejemplo.test", Role.MIGRADOR, "ana@ejemplo.test", NOW));
    }

    @Test
    void changingTheRoleOfAMissingUserIsNotFound() {
        assertThrows(NotFoundException.class,
                () -> repository.changeRole("nadie@ejemplo.test", Role.AUDITOR, "raiz@ejemplo.test", NOW));
    }

    @Test
    void sameRoleIsANoOp() {
        repository.insert("raiz@ejemplo.test", null, Role.ADMIN, NOW);
        assertEquals(Role.ADMIN, repository.changeRole("raiz@ejemplo.test", Role.ADMIN, "x", NOW));
        assertEquals("registro", repository.find("raiz@ejemplo.test").orElseThrow().updatedBy());
    }

    @Test
    void listsWithSearchPaginationAndEscapedWildcards() {
        repository.insert("ana@ejemplo.test", "Ana Ficticia", Role.MIGRADOR, NOW);
        repository.insert("luis@ejemplo.test", null, Role.AUDITOR, NOW.plusSeconds(1));
        repository.insert("l_s@ejemplo.test", null, Role.AUDITOR, NOW.plusSeconds(2));
        assertEquals(3, repository.count(null));
        assertEquals(List.of("ana@ejemplo.test", "luis@ejemplo.test"),
                repository.list(2, 0, null).stream().map(AppUser::email).toList());
        assertEquals(List.of("l_s@ejemplo.test"), repository.list(10, 2, null).stream().map(AppUser::email).toList());
        assertEquals(List.of("ana@ejemplo.test"),
                repository.list(10, 0, "ficticia").stream().map(AppUser::email).toList());
        assertEquals(1, repository.count("l_s"));
        assertEquals(0, repository.count("100%"));
        assertEquals("%a!%b!_c!!%", UserRepository.likePattern("a%b_c!"));
    }

    @Test
    void touchKeepsTheNameWhenNoneArrives() {
        repository.insert("ana@ejemplo.test", "Ana", Role.MIGRADOR, NOW);
        repository.touch("ana@ejemplo.test", null, NOW.plusSeconds(600));
        AppUser user = repository.find("ana@ejemplo.test").orElseThrow();
        assertEquals("Ana", user.displayName());
        assertEquals(NOW.plusSeconds(600), user.lastSeenAt());
    }
}
