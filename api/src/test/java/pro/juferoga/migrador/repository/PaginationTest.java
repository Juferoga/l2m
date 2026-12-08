package pro.juferoga.migrador.repository;

import static org.junit.jupiter.api.Assertions.assertEquals;

import com.fasterxml.jackson.databind.ObjectMapper;
import java.time.Instant;
import java.util.ArrayList;
import java.util.LinkedHashSet;
import java.util.List;
import java.util.Set;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.ProjectJob;

class PaginationTest {

    private static final Instant BASE = Instant.parse("2026-12-05T12:00:00.000Z");

    private H2Database database;
    private JobRepository jobs;
    private ProjectRepository projects;

    @BeforeEach
    void setUp() {
        database = H2Database.create();
        ObjectMapper mapper = new ObjectMapper();
        jobs = new JobRepository(database.dataSource(), mapper);
        projects = new ProjectRepository(database.dataSource(), mapper);
        for (int index = 0; index < 23; index++) {
            Instant created = BASE.plusSeconds(index / 3);
            String status = index % 4 == 0 ? "failed" : "done";
            String id = String.format("20261205-%016x", index);
            database.update("INSERT INTO migration_job (id, created_at, updated_at, status, source_language, "
                    + "target_language, code_sha256, source_code, metrics_json, owner) VALUES "
                    + "(?, ?, ?, ?, 'cobol', 'java', 'x', 'x', '{}', 'ana')", id, created, created, status);
            database.update("INSERT INTO project_job (id, created_at, updated_at, status, source_language, "
                    + "target_language, project_name, archive_sha256, files_json, metrics_json, owner) VALUES "
                    + "(?, ?, ?, ?, 'cobol', 'java', 'p', 'x', '[]', '{}', 'ana')", "P" + id, created, created, status);
        }
        database.update("INSERT INTO migration_job (id, created_at, updated_at, status, source_language, "
                + "target_language, code_sha256, source_code, metrics_json, owner) VALUES "
                + "('20261205-ffffffffffffffff', ?, ?, 'done', 'cobol', 'java', 'x', 'x', '{}', 'luis')", BASE, BASE);
    }

    @Test
    void pagesNeitherRepeatNorSkipRowsEvenWithEqualTimestamps() {
        List<String> seen = new ArrayList<>();
        for (int offset = 0; offset < 30; offset += 5) {
            jobs.list(5, offset, null, "ana").forEach(job -> seen.add(job.id()));
        }
        Set<String> unique = new LinkedHashSet<>(seen);
        assertEquals(23, seen.size());
        assertEquals(23, unique.size());
        List<String> expected = new ArrayList<>();
        jobs.list(200, 0, null, "ana").forEach(job -> expected.add(job.id()));
        assertEquals(expected, seen);
        assertEquals(String.format("20261205-%016x", 22), seen.get(0));
        assertEquals(String.format("20261205-%016x", 21), seen.get(1));
    }

    @Test
    void totalFollowsTheStatusFilterAndTheOwner() {
        assertEquals(23, jobs.count(null, "ana"));
        assertEquals(6, jobs.count("failed", "ana"));
        assertEquals(17, jobs.count("done", "ana"));
        assertEquals(1, jobs.count(null, "luis"));
        List<String> failed = new ArrayList<>();
        for (int offset = 0; offset < 10; offset += 4) {
            jobs.list(4, offset, "failed", "ana").stream().map(Job::status).forEach(failed::add);
        }
        assertEquals(6, failed.size());
        assertEquals(List.of("failed"), failed.stream().distinct().toList());
    }

    @Test
    void projectPagesUseTheSameOrder() {
        List<String> seen = new ArrayList<>();
        for (int offset = 0; offset < 25; offset += 7) {
            projects.list(7, offset, "done", "ana").stream().map(ProjectJob::id).forEach(seen::add);
        }
        assertEquals(17, seen.size());
        assertEquals(17, new LinkedHashSet<>(seen).size());
        assertEquals(17, projects.count("done", "ana"));
        assertEquals(0, projects.count(null, "luis"));
    }

    @Test
    void ownerScopedReadsFailClosedOnNull() {
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> jobs.list(5, 0, null, null));
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> jobs.count(null, null));
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class,
                () -> jobs.findById("20261205-ffffffffffffffff", null));
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> projects.list(5, 0, null, null));
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> projects.count(null, null));
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class,
                () -> projects.findById("P20261205-0000000000000000", null));
    }

    @Test
    void projectSourcesRespectTheOwnerUnlessAllOwnersIsExplicit() {
        String id = "P20261205-0000000000000001";
        var mine = projects.findSource(id, "ana").orElseThrow();
        assertEquals(id, mine.id());
        assertEquals("cobol", mine.sourceLanguage());
        assertEquals("java", mine.targetLanguage());
        assertEquals("p", mine.projectName());
        assertEquals("[]", mine.filesJson());
        assertEquals(true, mine.retain());
        assertEquals(true, projects.findSource(id, "luis").isEmpty());
        assertEquals(mine, projects.findSourceAnyOwner(id).orElseThrow());
        org.junit.jupiter.api.Assertions.assertThrows(NullPointerException.class, () -> projects.findSource(id, null));
    }

    @Test
    void uploadedFilesReadsTheStoredFilesJson() {
        database.update("UPDATE project_job SET files_json = ? WHERE id = ?",
                "[{\"path\":\"d.csv\",\"ignored\":true,\"content\":\"1\"}]", "P20261205-0000000000000001");
        assertEquals("d.csv", projects.uploadedFiles("P20261205-0000000000000001").orElseThrow().get(0)
                .get("path").asText());
        assertEquals(0, projects.uploadedFiles("P20261205-0000000000000000").orElseThrow().size());
        assertEquals(true, projects.uploadedFiles("P20261205-ffffffffffffffff").isEmpty());
    }

    @Test
    void allOwnersReadsCarryTheOwnersNameWhenItIsKnown() {
        database.update("INSERT INTO app_user (email, display_name, role, created_at, updated_at) "
                + "VALUES ('luis', 'Luis', 'auditor', ?, ?)", BASE, BASE);
        assertEquals("Luis", jobs.findByIdAnyOwner("20261205-ffffffffffffffff").orElseThrow().ownerName());
        assertEquals(null, projects.findByIdAnyOwner("P20261205-0000000000000000").orElseThrow().ownerName());
        assertEquals(null, jobs.findById("20261205-ffffffffffffffff", "luis").orElseThrow().ownerName());
    }

    @Test
    void allOwnersReadsAreExplicitAndCarryTheOwner() throws Exception {
        assertEquals(24, jobs.countAllOwners(null));
        assertEquals(18, jobs.countAllOwners("done"));
        List<Job> all = jobs.listAllOwners(200, 0, null);
        assertEquals(24, all.size());
        assertEquals(Set.of("ana", "luis"), all.stream().map(Job::owner).collect(java.util.stream.Collectors.toSet()));
        jobs.list(200, 0, null, "ana").forEach(job -> assertEquals(null, job.owner()));
        assertEquals("luis", jobs.findByIdAnyOwner("20261205-ffffffffffffffff").orElseThrow().owner());
        assertEquals(null, jobs.findById("20261205-ffffffffffffffff", "luis").orElseThrow().owner());
        assertEquals(true, jobs.findById("20261205-ffffffffffffffff", "ana").isEmpty());

        assertEquals(23, projects.countAllOwners(null));
        assertEquals("ana", projects.listAllOwners(1, 0, "failed").get(0).owner());
        assertEquals("ana", projects.findByIdAnyOwner("P20261205-0000000000000000").orElseThrow().owner());
        assertEquals(null, projects.list(1, 0, null, "ana").get(0).owner());

        ObjectMapper mapper = new ObjectMapper().findAndRegisterModules()
                .setSerializationInclusion(com.fasterxml.jackson.annotation.JsonInclude.Include.NON_NULL);
        String mine = mapper.writeValueAsString(jobs.list(1, 0, null, "ana").get(0));
        String everyone = mapper.writeValueAsString(jobs.findByIdAnyOwner("20261205-ffffffffffffffff").orElseThrow());
        assertEquals(false, mine.contains("\"owner\""));
        assertEquals(true, everyone.contains("\"owner\":\"luis\""));
    }
}
