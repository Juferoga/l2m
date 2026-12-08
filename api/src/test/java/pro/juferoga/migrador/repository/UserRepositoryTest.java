package pro.juferoga.migrador.repository;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertNotNull;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.time.Instant;
import java.util.List;
import java.util.Map;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.AppUser;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.model.UserActivity;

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
        assertEquals(3, repository.count(null, true));
        assertEquals(List.of("ana@ejemplo.test", "luis@ejemplo.test"),
                repository.list(2, 0, null, true).stream().map(AppUser::email).toList());
        assertEquals(List.of("l_s@ejemplo.test"),
                repository.list(10, 2, null, true).stream().map(AppUser::email).toList());
        assertEquals(List.of("ana@ejemplo.test"),
                repository.list(10, 0, "ficticia", true).stream().map(AppUser::email).toList());
        assertEquals(1, repository.count("l_s", true));
        assertEquals(0, repository.count("100%", true));
        assertEquals("%a!%b!_c!!%", UserRepository.likePattern("a%b_c!"));
    }

    @Test
    void withoutRevealTheSearchOnlyLooksAtTheName() {
        repository.insert("ana@ejemplo.test", "Ana Ficticia", Role.MIGRADOR, NOW);
        repository.insert("luis@ejemplo.test", "Luis", Role.AUDITOR, NOW.plusSeconds(1));
        assertEquals(2, repository.count("ejemplo", true));
        assertEquals(0, repository.count("ejemplo", false));
        assertEquals(List.of("luis@ejemplo.test"),
                repository.list(10, 0, "luis", false).stream().map(AppUser::email).toList());
        assertEquals(1, repository.count("ficti", false));
    }

    @Test
    void registrationAssignsAPublicIdAndItResolvesBack() {
        repository.insert("ana@ejemplo.test", "Ana", Role.MIGRADOR, NOW);
        String id = repository.find("ana@ejemplo.test").orElseThrow().publicId();
        assertTrue(id.matches("[0-9a-f-]{36}"), id);
        assertEquals("ana@ejemplo.test", repository.findByPublicId(id).orElseThrow().email());
        assertTrue(repository.findByPublicId("00000000-0000-0000-0000-000000000000").isEmpty());
    }

    @Test
    void rowsWrittenByThePreviousVersionGetAPublicIdOnFirstRead() {
        database.update("INSERT INTO app_user (email, role, created_at, updated_at) VALUES (?, ?, ?, ?)",
                "vieja@ejemplo.test", "migrador", NOW, NOW);
        database.update("INSERT INTO app_user (email, role, created_at, updated_at) VALUES (?, ?, ?, ?)",
                "otra@ejemplo.test", "auditor", NOW.plusSeconds(1), NOW);
        String id = repository.find("vieja@ejemplo.test").orElseThrow().publicId();
        assertNotNull(id);
        assertEquals(id, repository.find("vieja@ejemplo.test").orElseThrow().publicId());
        List<AppUser> listed = repository.list(10, 0, null, true);
        assertEquals(id, listed.get(0).publicId());
        assertNotNull(listed.get(1).publicId());
        assertEquals(0, database.count("SELECT COUNT(*) FROM app_user WHERE public_id IS NULL"));
    }

    @Test
    void activityIsAggregatedPerOwnerInOneQuery() {
        database.job("migration_job", "m1", "ana@ejemplo.test", "done", NOW);
        database.job("migration_job", "m2", "ana@ejemplo.test", "failed", NOW.plusSeconds(5));
        database.job("project_job", "p1", "ana@ejemplo.test", "failed", NOW.plusSeconds(9));
        database.job("migration_job", "m3", "luis@ejemplo.test", "done", NOW);
        database.job("migration_job", "m4", "anonymous", "done", NOW);
        Map<String, UserActivity> activity = repository.activity(
                List.of("ana@ejemplo.test", "luis@ejemplo.test", "eva@ejemplo.test"));
        assertEquals(new UserActivity(2, 1, 2, NOW.plusSeconds(9)), activity.get("ana@ejemplo.test"));
        assertEquals(new UserActivity(1, 0, 0, NOW), activity.get("luis@ejemplo.test"));
        assertFalse(activity.containsKey("eva@ejemplo.test"));
        assertEquals(Map.of(), repository.activity(List.of()));
    }

    @Test
    void revealsAreStoredWithActorAndTarget() {
        repository.recordReveal("raiz@ejemplo.test", "0b8f6c1e-3d2a-4f5b-9c7e-1a2b3c4d5e6f", NOW);
        assertEquals("raiz@ejemplo.test", database.text("SELECT actor FROM email_reveal"));
        assertEquals("0b8f6c1e-3d2a-4f5b-9c7e-1a2b3c4d5e6f", database.text("SELECT target_public_id FROM email_reveal"));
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
