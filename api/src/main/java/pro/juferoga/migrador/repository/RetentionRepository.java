package pro.juferoga.migrador.repository;

import io.agroal.api.AgroalDataSource;
import jakarta.enterprise.context.ApplicationScoped;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Timestamp;
import java.time.Instant;
import java.util.ArrayList;
import java.util.List;
import pro.juferoga.migrador.model.OutboxMessage;
import pro.juferoga.migrador.model.PurgedJob;

@ApplicationScoped
public class RetentionRepository {

    public enum Table {
        FILES(OutboxMessage.FILE,
                "SELECT id, owner FROM migration_job WHERE status IN ('done', 'failed') "
                        + "AND (finished_at < ? OR (retain = FALSE AND finished_at < ?)) "
                        + "ORDER BY finished_at, id LIMIT ? FOR UPDATE SKIP LOCKED",
                "DELETE FROM migration_job WHERE id = ? AND status IN ('done', 'failed')"),
        PROJECTS(OutboxMessage.PROJECT,
                "SELECT id, owner FROM project_job WHERE status IN ('done', 'failed') "
                        + "AND (finished_at < ? OR (retain = FALSE AND finished_at < ?)) "
                        + "ORDER BY finished_at, id LIMIT ? FOR UPDATE SKIP LOCKED",
                "DELETE FROM project_job WHERE id = ? AND status IN ('done', 'failed')");

        private final String kind;
        private final String select;
        private final String delete;

        Table(String kind, String select, String delete) {
            this.kind = kind;
            this.select = select;
            this.delete = delete;
        }

        public String kind() {
            return kind;
        }
    }

    private static final List<String> DEPENDENTS = List.of(
            "DELETE FROM migration_event WHERE job_id = ?",
            "DELETE FROM job_outbox WHERE job_id = ?",
            "DELETE FROM idempotency_key WHERE job_id = ?");

    private final AgroalDataSource dataSource;

    public RetentionRepository(AgroalDataSource dataSource) {
        this.dataSource = dataSource;
    }

    public Batch purge(Table table, Instant finishedBefore, Instant ephemeralBefore, int limit)
            throws SQLException {
        try (Connection connection = dataSource.getConnection()) {
            connection.setTransactionIsolation(Connection.TRANSACTION_READ_COMMITTED);
            connection.setAutoCommit(false);
            try {
                List<PurgedJob> candidates = lock(connection, table, finishedBefore, ephemeralBefore, limit);
                List<PurgedJob> purged = delete(connection, table, candidates);
                connection.commit();
                return new Batch(candidates.size(), purged);
            } catch (SQLException | RuntimeException exception) {
                connection.rollback();
                throw exception;
            }
        }
    }

    public record Batch(int scanned, List<PurgedJob> purged) {
    }

    private static List<PurgedJob> lock(Connection connection, Table table, Instant finishedBefore,
            Instant ephemeralBefore, int limit) throws SQLException {
        try (PreparedStatement statement = connection.prepareStatement(table.select)) {
            statement.setTimestamp(1, Timestamp.from(finishedBefore));
            statement.setTimestamp(2, Timestamp.from(ephemeralBefore));
            statement.setInt(3, limit);
            List<PurgedJob> jobs = new ArrayList<>();
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    jobs.add(new PurgedJob(rows.getString("id"), rows.getString("owner")));
                }
            }
            return jobs;
        }
    }

    private static List<PurgedJob> delete(Connection connection, Table table, List<PurgedJob> candidates)
            throws SQLException {
        if (candidates.isEmpty()) {
            return List.of();
        }
        List<PurgedJob> purged = new ArrayList<>();
        try (PreparedStatement statement = connection.prepareStatement(table.delete)) {
            for (PurgedJob job : candidates) {
                statement.setString(1, job.id());
                statement.addBatch();
            }
            int[] counts = statement.executeBatch();
            for (int index = 0; index < counts.length; index++) {
                if (counts[index] > 0) {
                    purged.add(candidates.get(index));
                }
            }
        }
        for (String sql : DEPENDENTS) {
            try (PreparedStatement statement = connection.prepareStatement(sql)) {
                for (PurgedJob job : purged) {
                    statement.setString(1, job.id());
                    statement.addBatch();
                }
                statement.executeBatch();
            }
        }
        return purged;
    }
}
