package pro.juferoga.migrador.repository;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

import io.agroal.api.AgroalDataSource;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Timestamp;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.List;
import java.util.UUID;
import org.junit.jupiter.api.Assumptions;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.model.MailMessage;
import pro.juferoga.migrador.model.MailRow;
import pro.juferoga.migrador.model.Role;

class MailOutboxMysqlTest {

    private AgroalDataSource dataSource;
    private MailOutboxRepository repository;
    private String prefix;

    @BeforeEach
    void setUp() throws Exception {
        String url = System.getenv("TEST_MYSQL_URL");
        Assumptions.assumeTrue(url != null && !url.isBlank(), "TEST_MYSQL_URL no definido");
        String user = System.getenv().getOrDefault("TEST_MYSQL_USER", "migrador");
        String password = System.getenv().getOrDefault("TEST_MYSQL_PASSWORD", "migrador");
        dataSource = mock(AgroalDataSource.class);
        when(dataSource.getConnection()).thenAnswer(invocation -> DriverManager.getConnection(url, user, password));
        repository = new MailOutboxRepository(dataSource);
        prefix = "m" + UUID.randomUUID().toString().substring(0, 8);
    }

    @Test
    void relayRunsOnMysqlCollationsAndIsIdempotent() throws Exception {
        Instant now = Instant.now().truncatedTo(ChronoUnit.MILLIS);
        String owner = prefix + "@ejemplo.test";
        try {
            project(prefix + "-a1", "done", owner, now);
            project(prefix + "-a2", "done", "anonymous", now);
            project(prefix + "-a3", "queued", owner, now);

            assertEquals(1, repository.enqueueFinishedProjects(now.minusSeconds(60), now, 100));
            assertEquals(0, repository.enqueueFinishedProjects(now.minusSeconds(60), now, 100));
            assertTrue(repository.projectsSince().isPresent());

            try (Connection connection = dataSource.getConnection()) {
                connection.setTransactionIsolation(Connection.TRANSACTION_READ_COMMITTED);
                connection.setAutoCommit(false);
                List<MailRow> rows = repository.lockPending(connection, now.plusSeconds(1), 100);
                MailRow mine = rows.stream().filter(row -> row.message().refId().equals(prefix + "-a1")).findFirst()
                        .orElseThrow();
                assertEquals(owner, mine.message().recipient());
                assertFalse(MailOutboxRepository.enqueue(connection, mine.message(), now));
                repository.markSent(connection, mine.id(), "msg-1", now);
                assertTrue(repository.sentSince(connection, now.truncatedTo(ChronoUnit.DAYS)) >= 1);
                connection.commit();
            }
        } finally {
            cleanup();
        }
    }

    @Test
    void registrationAndItsMailCommitTogether() throws Exception {
        UserRepository users = new UserRepository(dataSource);
        String email = prefix + "@ejemplo.test";
        try {
            assertTrue(users.register(email, "Ana", Role.MIGRADOR, Instant.now().truncatedTo(ChronoUnit.MILLIS),
                    List.of(MailMessage.userRegistered(email, "raiz@ejemplo.test"))));
            assertEquals(1, count("SELECT COUNT(*) FROM mail_outbox WHERE ref_id = '" + email + "'"));
            assertFalse(users.register(email, "Ana", Role.MIGRADOR, Instant.now().truncatedTo(ChronoUnit.MILLIS),
                    List.of(MailMessage.userRegistered(email, "jefa@ejemplo.test"))));
            assertEquals(1, count("SELECT COUNT(*) FROM mail_outbox WHERE ref_id = '" + email + "'"));
        } finally {
            cleanup();
        }
    }

    private void project(String id, String status, String owner, Instant createdAt) throws SQLException {
        try (Connection connection = dataSource.getConnection(); PreparedStatement statement = connection.prepareStatement(
                "INSERT INTO project_job (id, created_at, updated_at, status, source_language, target_language, "
                        + "project_name, archive_sha256, files_json, metrics_json, owner) "
                        + "VALUES (?, ?, ?, ?, 'cobol', 'java', 'p', ?, '[]', '{}', ?)")) {
            statement.setString(1, id);
            statement.setTimestamp(2, Timestamp.from(createdAt));
            statement.setTimestamp(3, Timestamp.from(createdAt));
            statement.setString(4, status);
            statement.setString(5, "0".repeat(64));
            statement.setString(6, owner);
            statement.executeUpdate();
        }
    }

    private long count(String sql) throws SQLException {
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql);
                ResultSet rows = statement.executeQuery()) {
            rows.next();
            return rows.getLong(1);
        }
    }

    private void cleanup() throws SQLException {
        try (Connection connection = dataSource.getConnection()) {
            for (String sql : new String[] {"DELETE FROM mail_outbox WHERE ref_id LIKE ?",
                "DELETE FROM project_job WHERE id LIKE ?", "DELETE FROM app_user WHERE email LIKE ?"}) {
                try (PreparedStatement statement = connection.prepareStatement(sql)) {
                    statement.setString(1, prefix + "%");
                    statement.executeUpdate();
                }
            }
        }
    }
}
