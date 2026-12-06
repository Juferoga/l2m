package pro.juferoga.migrador.repository;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertInstanceOf;
import static org.junit.jupiter.api.Assertions.assertNotEquals;
import static org.junit.jupiter.api.Assertions.assertTrue;
import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

import io.agroal.api.AgroalDataSource;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.PreparedStatement;
import java.sql.SQLException;
import java.sql.Statement;
import java.sql.Timestamp;
import java.time.Instant;
import java.util.List;
import java.util.UUID;
import java.util.concurrent.CompletableFuture;
import java.util.concurrent.TimeUnit;
import org.junit.jupiter.api.Assumptions;
import org.junit.jupiter.api.Test;
import pro.juferoga.migrador.exception.IdempotencyConflictException;
import pro.juferoga.migrador.model.IdempotencyRecord;
import pro.juferoga.migrador.model.OutboxRow;

class OutboxMysqlTest {

    @Test
    void skipLockedHandsDisjointBatchesToConcurrentPublishers() throws Exception {
        String url = System.getenv("TEST_MYSQL_URL");
        Assumptions.assumeTrue(url != null && !url.isBlank(), "TEST_MYSQL_URL no definido");
        String user = System.getenv().getOrDefault("TEST_MYSQL_USER", "migrador");
        String password = System.getenv().getOrDefault("TEST_MYSQL_PASSWORD", "migrador");
        AgroalDataSource dataSource = mock(AgroalDataSource.class);
        when(dataSource.getConnection()).thenAnswer(invocation -> DriverManager.getConnection(url, user, password));
        OutboxRepository repository = new OutboxRepository(dataSource);
        String prefix = "T" + UUID.randomUUID().toString().substring(0, 8);
        Instant now = Instant.now();
        try (Connection setup = dataSource.getConnection()) {
            for (int index = 0; index < 6; index++) {
                try (PreparedStatement insert = setup.prepareStatement("INSERT INTO job_outbox (job_id, kind, "
                        + "created_at, available_at) VALUES (?, 'file', ?, ?)")) {
                    insert.setString(1, prefix + "-" + index);
                    insert.setTimestamp(2, Timestamp.from(now.minusSeconds(3600)));
                    insert.setTimestamp(3, Timestamp.from(now.minusSeconds(3600)));
                    insert.executeUpdate();
                }
            }
        }
        try (Connection first = dataSource.getConnection(); Connection second = dataSource.getConnection()) {
            first.setTransactionIsolation(Connection.TRANSACTION_READ_COMMITTED);
            second.setTransactionIsolation(Connection.TRANSACTION_READ_COMMITTED);
            first.setAutoCommit(false);
            second.setAutoCommit(false);
            List<OutboxRow> mine = repository.lockPending(first, now, 3);
            long started = System.nanoTime();
            List<OutboxRow> theirs = repository.lockPending(second, now, 3);
            long waitedMs = (System.nanoTime() - started) / 1_000_000;
            assertEquals(3, mine.size());
            assertTrue(theirs.size() <= 3);
            assertTrue(waitedMs < 1000, "SKIP LOCKED no debe esperar: " + waitedMs + " ms");
            for (OutboxRow row : mine) {
                for (OutboxRow other : theirs) {
                    assertNotEquals(row.id(), other.id());
                }
            }
            first.rollback();
            second.rollback();
        } finally {
            cleanup(dataSource, prefix);
        }
    }

    @Test
    void anOpenPublisherTransactionDoesNotBlockNewJobs() throws Exception {
        String url = System.getenv("TEST_MYSQL_URL");
        Assumptions.assumeTrue(url != null && !url.isBlank(), "TEST_MYSQL_URL no definido");
        String user = System.getenv().getOrDefault("TEST_MYSQL_USER", "migrador");
        String password = System.getenv().getOrDefault("TEST_MYSQL_PASSWORD", "migrador");
        AgroalDataSource dataSource = mock(AgroalDataSource.class);
        when(dataSource.getConnection()).thenAnswer(invocation -> DriverManager.getConnection(url, user, password));
        OutboxRepository repository = new OutboxRepository(dataSource);
        String prefix = "U" + UUID.randomUUID().toString().substring(0, 8);
        Instant now = Instant.now();
        try (Connection publisher = dataSource.getConnection(); Connection api = dataSource.getConnection()) {
            try (PreparedStatement insert = api.prepareStatement("INSERT INTO job_outbox (job_id, kind, "
                    + "created_at, available_at) VALUES (?, 'file', ?, ?)")) {
                insert.setString(1, prefix + "-0");
                insert.setTimestamp(2, Timestamp.from(now.minusSeconds(60)));
                insert.setTimestamp(3, Timestamp.from(now.minusSeconds(60)));
                insert.executeUpdate();
            }
            publisher.setTransactionIsolation(Connection.TRANSACTION_READ_COMMITTED);
            publisher.setAutoCommit(false);
            assertTrue(repository.lockPending(publisher, now, 100).size() >= 1);
            try (Statement statement = api.createStatement()) {
                statement.execute("SET SESSION innodb_lock_wait_timeout = 1");
            }
            long started = System.nanoTime();
            OutboxRepository.insert(api, new pro.juferoga.migrador.model.OutboxMessage(prefix + "-1", "file", null),
                    now);
            long waitedMs = (System.nanoTime() - started) / 1_000_000;
            assertTrue(waitedMs < 500, "el INSERT esperó " + waitedMs + " ms");
            publisher.rollback();
        } finally {
            cleanup(dataSource, prefix);
        }
    }

    @Test
    void theSecondClaimOfAKeyWaitsForTheFirstAndThenConflicts() throws Exception {
        String url = System.getenv("TEST_MYSQL_URL");
        Assumptions.assumeTrue(url != null && !url.isBlank(), "TEST_MYSQL_URL no definido");
        String user = System.getenv().getOrDefault("TEST_MYSQL_USER", "migrador");
        String password = System.getenv().getOrDefault("TEST_MYSQL_PASSWORD", "migrador");
        String owner = "T" + UUID.randomUUID().toString().substring(0, 8);
        Instant now = Instant.now();
        IdempotencyRecord record = new IdempotencyRecord(owner, "k", "0".repeat(64), "J1", "file", now,
                now.plusSeconds(60));
        try (Connection first = DriverManager.getConnection(url, user, password);
                Connection second = DriverManager.getConnection(url, user, password)) {
            for (Connection connection : List.of(first, second)) {
                connection.setTransactionIsolation(Connection.TRANSACTION_READ_COMMITTED);
                connection.setAutoCommit(false);
            }
            IdempotencyRepository.claim(first, record);
            CompletableFuture<Throwable> loser = CompletableFuture.supplyAsync(() -> {
                try {
                    IdempotencyRepository.claim(second, record);
                    return null;
                } catch (Throwable error) {
                    return error;
                }
            });
            Thread.sleep(300);
            assertFalse(loser.isDone(), "el segundo debe esperar al primero");
            first.commit();
            assertInstanceOf(IdempotencyConflictException.class, loser.get(10, TimeUnit.SECONDS));
            second.rollback();
        } finally {
            try (Connection connection = DriverManager.getConnection(url, user, password);
                    Statement statement = connection.createStatement()) {
                statement.executeUpdate("DELETE FROM idempotency_key WHERE owner = '" + owner + "'");
            }
        }
    }

    private static void cleanup(AgroalDataSource dataSource, String prefix) throws SQLException {
        try (Connection connection = dataSource.getConnection(); Statement statement = connection.createStatement()) {
            statement.executeUpdate("DELETE FROM job_outbox WHERE job_id LIKE '" + prefix + "-%'");
        }
    }
}
