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
import java.util.Optional;
import pro.juferoga.migrador.model.OutboxCandidate;
import pro.juferoga.migrador.model.OutboxMessage;
import pro.juferoga.migrador.model.OutboxRow;

@ApplicationScoped
public class OutboxRepository {

    private static final int MAX_ERROR = 500;

    private final AgroalDataSource dataSource;

    public OutboxRepository(AgroalDataSource dataSource) {
        this.dataSource = dataSource;
    }

    public Connection connection() throws SQLException {
        return dataSource.getConnection();
    }

    public static void insert(Connection connection, OutboxMessage message, Instant now) throws SQLException {
        String sql = "INSERT INTO job_outbox (job_id, kind, traceparent, created_at, available_at) "
                + "VALUES (?, ?, ?, ?, ?)";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, message.jobId());
            statement.setString(2, message.kind());
            statement.setString(3, message.traceparent());
            statement.setTimestamp(4, Timestamp.from(now));
            statement.setTimestamp(5, Timestamp.from(now));
            statement.executeUpdate();
        }
    }

    public List<OutboxRow> lockPending(Connection connection, Instant now, int limit) throws SQLException {
        String sql = "SELECT id, job_id, kind, traceparent, attempts FROM job_outbox "
                + "WHERE sent_at IS NULL AND available_at <= ? ORDER BY available_at, id LIMIT ? "
                + "FOR UPDATE SKIP LOCKED";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(now));
            statement.setInt(2, limit);
            List<OutboxRow> rows = new ArrayList<>();
            try (ResultSet result = statement.executeQuery()) {
                while (result.next()) {
                    rows.add(new OutboxRow(result.getLong("id"),
                            new OutboxMessage(result.getString("job_id"), result.getString("kind"),
                                    result.getString("traceparent")),
                            result.getInt("attempts")));
                }
            }
            return rows;
        }
    }

    public void markSent(Connection connection, long id, String streamId, Instant now) throws SQLException {
        String sql = "UPDATE job_outbox SET sent_at = ?, stream_id = ?, publications = publications + 1, "
                + "last_error = NULL WHERE id = ?";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(now));
            statement.setString(2, streamId);
            statement.setLong(3, id);
            statement.executeUpdate();
        }
    }

    public void markRetry(Connection connection, long id, Instant availableAt, String error) throws SQLException {
        String sql = "UPDATE job_outbox SET attempts = attempts + 1, available_at = ?, last_error = ? WHERE id = ?";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(availableAt));
            statement.setString(2, error == null ? null : error.substring(0, Math.min(error.length(), MAX_ERROR)));
            statement.setLong(3, id);
            statement.executeUpdate();
        }
    }

    public long pending() throws SQLException {
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(
                        "SELECT COUNT(*) FROM job_outbox WHERE sent_at IS NULL");
                ResultSet result = statement.executeQuery()) {
            return result.next() ? result.getLong(1) : 0;
        }
    }

    public Optional<Instant> oldestPending() throws SQLException {
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(
                        "SELECT MIN(created_at) FROM job_outbox WHERE sent_at IS NULL");
                ResultSet result = statement.executeQuery()) {
            if (!result.next()) {
                return Optional.empty();
            }
            Timestamp value = result.getTimestamp(1);
            return value == null ? Optional.empty() : Optional.of(value.toInstant());
        }
    }

    public int cleanup(Instant sentBefore, int limit) throws SQLException {
        String sql = "DELETE FROM job_outbox WHERE sent_at IS NOT NULL AND sent_at < ? LIMIT ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(sentBefore));
            statement.setInt(2, limit);
            return statement.executeUpdate();
        }
    }

    public List<OutboxCandidate> stale(Instant sentBefore, Instant now, int limit) throws SQLException {
        List<OutboxCandidate> found = new ArrayList<>();
        try (Connection connection = dataSource.getConnection()) {
            collectStale(connection, "migration_job", OutboxMessage.FILE, sentBefore, now, limit, found);
            if (found.size() < limit) {
                collectStale(connection, "project_job", OutboxMessage.PROJECT, sentBefore, now,
                        limit - found.size(), found);
            }
        }
        return found;
    }

    public boolean requeue(long id, Instant sentBefore, Instant now) throws SQLException {
        String sql = "UPDATE job_outbox SET sent_at = NULL, stream_id = NULL, available_at = ?, attempts = 0 "
                + "WHERE id = ? AND sent_at IS NOT NULL AND sent_at < ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(now));
            statement.setLong(2, id);
            statement.setTimestamp(3, Timestamp.from(sentBefore));
            return statement.executeUpdate() == 1;
        }
    }

    private static void collectStale(Connection connection, String table, String kind, Instant sentBefore,
            Instant now, int limit, List<OutboxCandidate> found) throws SQLException {
        String sql = "SELECT o.id, o.job_id, o.stream_id FROM " + table + " j JOIN job_outbox o ON o.job_id = j.id "
                + "WHERE j.status IN ('queued', 'running') "
                + "AND (j.status = 'queued' OR j.lease_until IS NULL OR j.lease_until < ?) "
                + "AND o.kind = ? AND o.sent_at IS NOT NULL AND o.sent_at < ? ORDER BY o.id LIMIT ?";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(now));
            statement.setString(2, kind);
            statement.setTimestamp(3, Timestamp.from(sentBefore));
            statement.setInt(4, limit);
            try (ResultSet result = statement.executeQuery()) {
                while (result.next()) {
                    found.add(new OutboxCandidate(result.getLong("id"), result.getString("job_id"),
                            result.getString("stream_id")));
                }
            }
        }
    }
}
