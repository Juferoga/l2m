package pro.juferoga.migrador.repository;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import com.fasterxml.jackson.databind.ObjectMapper;
import java.time.Instant;
import java.util.List;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.JobEvent;
import pro.juferoga.migrador.model.JobRequest;
import pro.juferoga.migrador.model.OutboxMessage;
import pro.juferoga.migrador.model.ProjectJob;
import pro.juferoga.migrador.model.ProjectRequest;

class OutboxTransactionTest {

    private static final Instant NOW = Instant.parse("2026-12-05T12:00:00.000Z");

    private final ObjectMapper mapper = new ObjectMapper();
    private H2Database database;
    private JobRepository jobs;
    private ProjectRepository projects;

    @BeforeEach
    void setUp() {
        database = H2Database.create();
        jobs = new JobRepository(database.dataSource(), mapper);
        projects = new ProjectRepository(database.dataSource(), mapper);
    }

    @Test
    void jobEventAndOutboxRowAreCommittedTogether() {
        jobs.insert(job("20261205-00000000000000a1"), "ana", true, List.of(event("20261205-00000000000000a1")),
                OutboxMessage.file("20261205-00000000000000a1", "00-abc-def-01"), null);

        assertEquals(1, database.count("SELECT COUNT(*) FROM migration_job"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM migration_event"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM job_outbox WHERE sent_at IS NULL AND kind = 'file' "
                + "AND traceparent = '00-abc-def-01' AND job_id = '20261205-00000000000000a1'"));
    }

    @Test
    void retainFlagIsPersisted() {
        jobs.insert(job("20261205-00000000000000e5"), "ana", false, List.of(), null, null);
        projects.insert(project("P20261205-00000000000000f6"), "ana", "0".repeat(64), "[]", true, List.of(), null,
                null);

        assertEquals(1, database.count("SELECT COUNT(*) FROM migration_job WHERE retain = FALSE"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM project_job WHERE retain = TRUE"));
    }

    @Test
    void failingOutboxInsertLeavesNoJobAndNoEvents() {
        database.execute("INSERT INTO job_outbox (job_id, kind, created_at, available_at) "
                + "VALUES ('20261205-00000000000000b2', 'file', NOW(), NOW())");

        assertThrows(DataAccessException.class, () -> jobs.insert(job("20261205-00000000000000b2"), "ana", true,
                List.of(event("20261205-00000000000000b2")), OutboxMessage.file("20261205-00000000000000b2", null), null));

        assertEquals(0, database.count("SELECT COUNT(*) FROM migration_job"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM migration_event"));
        assertEquals(1, database.count("SELECT COUNT(*) FROM job_outbox"));
    }

    @Test
    void missingOutboxTableRollsBackTheProject() {
        database.execute("DROP TABLE job_outbox");

        assertThrows(DataAccessException.class, () -> projects.insert(project("P20261205-00000000000000c3"), "ana",
                "0".repeat(64), "[]", true, List.of(event("P20261205-00000000000000c3")),
                OutboxMessage.project("P20261205-00000000000000c3", null), null));

        assertEquals(0, database.count("SELECT COUNT(*) FROM project_job"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM migration_event"));
    }

    @Test
    void cacheHitsAreStoredWithoutOutboxRow() {
        projects.insert(project("P20261205-00000000000000d4"), "ana", "0".repeat(64), "[]", true,
                List.of(event("P20261205-00000000000000d4")), null, null);

        assertEquals(1, database.count("SELECT COUNT(*) FROM project_job"));
        assertEquals(0, database.count("SELECT COUNT(*) FROM job_outbox"));
    }

    private Job job(String id) {
        return new Job(id, NOW, NOW, null, null, "queued",
                new JobRequest("cobol", "java", "A.cbl", "0".repeat(64), 1), "DISPLAY 1.",
                mapper.createObjectNode().put("linesIn", 1), null, null, null, false, null);
    }

    private ProjectJob project(String id) {
        return new ProjectJob(id, NOW, NOW, null, null, "queued", new ProjectRequest("cobol", "java", "demo", 1, 1),
                mapper.createObjectNode().put("files", 1), null, null, null, false, null);
    }

    private static JobEvent event(String id) {
        return new JobEvent(id, NOW, null, "info", "encolado", null);
    }
}
