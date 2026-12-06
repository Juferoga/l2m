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
import pro.juferoga.migrador.model.MailMessage;
import pro.juferoga.migrador.model.MailProject;
import pro.juferoga.migrador.model.MailRow;
import pro.juferoga.migrador.model.MailUser;

@ApplicationScoped
public class MailOutboxRepository {

    public static final String PENDING = "pending";
    public static final String SENT = "sent";
    public static final String SKIPPED = "skipped";
    public static final String DROPPED = "dropped";
    public static final String FAILED = "failed";
    public static final String PROJECTS_SINCE = "projects_since";

    private static final int MAX_ERROR = 500;
    private static final int MAX_MESSAGE_ID = 200;

    private final AgroalDataSource dataSource;

    public MailOutboxRepository(AgroalDataSource dataSource) {
        this.dataSource = dataSource;
    }

    public Connection connection() throws SQLException {
        return dataSource.getConnection();
    }

    public static boolean enqueue(Connection connection, MailMessage message, Instant now) throws SQLException {
        String sql = "INSERT INTO mail_outbox (event_key, kind, ref_id, recipient, status, created_at, available_at) "
                + "VALUES (?, ?, ?, ?, 'pending', ?, ?)";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, message.eventKey());
            statement.setString(2, message.kind());
            statement.setString(3, message.refId());
            statement.setString(4, message.recipient());
            statement.setTimestamp(5, Timestamp.from(now));
            statement.setTimestamp(6, Timestamp.from(now));
            return statement.executeUpdate() == 1;
        } catch (SQLException exception) {
            if (duplicateKey(exception)) {
                return false;
            }
            throw exception;
        }
    }

    static boolean duplicateKey(SQLException exception) {
        return exception.getErrorCode() == 1062 || "23505".equals(exception.getSQLState());
    }

    public Optional<Instant> projectsSince() throws SQLException {
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(
                        "SELECT at FROM mail_state WHERE name = ?")) {
            statement.setString(1, PROJECTS_SINCE);
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? Optional.of(rows.getTimestamp(1).toInstant()) : Optional.empty();
            }
        }
    }

    public int enqueueFinishedProjects(Instant createdSince, Instant now, int limit) throws SQLException {
        String sql = "INSERT INTO mail_outbox (event_key, kind, ref_id, recipient, status, created_at, available_at) "
                + "SELECT CONCAT('" + MailMessage.PROJECT_KEY_PREFIX + "', p.id), '" + MailMessage.PROJECT_RESULT
                + "', p.id, p.owner, 'pending', ?, ? FROM project_job p "
                + "WHERE p.status IN ('done', 'failed') AND p.created_at >= ? "
                + "AND p.owner <> 'anonymous' AND p.owner LIKE '%_@_%' "
                + "AND NOT EXISTS (SELECT 1 FROM mail_outbox m WHERE m.event_key = CONCAT('"
                + MailMessage.PROJECT_KEY_PREFIX + "', p.id)) ORDER BY p.created_at, p.id LIMIT ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(now));
            statement.setTimestamp(2, Timestamp.from(now));
            statement.setTimestamp(3, Timestamp.from(createdSince));
            statement.setInt(4, limit);
            return statement.executeUpdate();
        }
    }

    public List<MailRow> lockPending(Connection connection, Instant now, int limit) throws SQLException {
        String sql = "SELECT id, event_key, kind, ref_id, recipient, attempts FROM mail_outbox "
                + "WHERE status = 'pending' AND available_at <= ? ORDER BY available_at, id LIMIT ? "
                + "FOR UPDATE SKIP LOCKED";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(now));
            statement.setInt(2, limit);
            List<MailRow> rows = new ArrayList<>();
            try (ResultSet result = statement.executeQuery()) {
                while (result.next()) {
                    rows.add(new MailRow(result.getLong("id"), new MailMessage(result.getString("event_key"),
                            result.getString("kind"), result.getString("ref_id"), result.getString("recipient")),
                            result.getInt("attempts")));
                }
            }
            return rows;
        }
    }

    public long sentSince(Connection connection, Instant since) throws SQLException {
        try (PreparedStatement statement = connection.prepareStatement(
                "SELECT COUNT(*) FROM mail_outbox WHERE status = 'sent' AND finished_at >= ?")) {
            statement.setTimestamp(1, Timestamp.from(since));
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? rows.getLong(1) : 0;
            }
        }
    }

    public void markSent(Connection connection, long id, String messageId, Instant now) throws SQLException {
        String sql = "UPDATE mail_outbox SET status = 'sent', attempts = attempts + 1, finished_at = ?, "
                + "message_id = ?, last_error = NULL WHERE id = ?";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(now));
            statement.setString(2, truncate(messageId, MAX_MESSAGE_ID));
            statement.setLong(3, id);
            statement.executeUpdate();
        }
    }

    public void markRetry(Connection connection, long id, Instant availableAt, String error) throws SQLException {
        String sql = "UPDATE mail_outbox SET attempts = attempts + 1, available_at = ?, last_error = ? WHERE id = ?";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(availableAt));
            statement.setString(2, truncate(error, MAX_ERROR));
            statement.setLong(3, id);
            statement.executeUpdate();
        }
    }

    public void markFinished(Connection connection, long id, String status, String reason, Instant now)
            throws SQLException {
        String sql = "UPDATE mail_outbox SET status = ?, finished_at = ?, last_error = ? WHERE id = ?";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, status);
            statement.setTimestamp(2, Timestamp.from(now));
            statement.setString(3, truncate(reason, MAX_ERROR));
            statement.setLong(4, id);
            statement.executeUpdate();
        }
    }

    public Optional<MailUser> loadUser(Connection connection, String email) throws SQLException {
        try (PreparedStatement statement = connection.prepareStatement(
                "SELECT email, display_name, role, created_at FROM app_user WHERE email = ?")) {
            statement.setString(1, email);
            try (ResultSet rows = statement.executeQuery()) {
                if (!rows.next()) {
                    return Optional.empty();
                }
                return Optional.of(new MailUser(rows.getString("email"), rows.getString("display_name"),
                        rows.getString("role"), rows.getTimestamp("created_at").toInstant()));
            }
        }
    }

    public Optional<MailProject> loadProject(Connection connection, String id) throws SQLException {
        try (PreparedStatement statement = connection.prepareStatement(
                "SELECT id, project_name, source_language, target_language, status, owner, metrics_json "
                        + "FROM project_job WHERE id = ?")) {
            statement.setString(1, id);
            try (ResultSet rows = statement.executeQuery()) {
                if (!rows.next()) {
                    return Optional.empty();
                }
                return Optional.of(new MailProject(rows.getString("id"), rows.getString("project_name"),
                        rows.getString("source_language"), rows.getString("target_language"),
                        rows.getString("status"), rows.getString("owner"), rows.getString("metrics_json")));
            }
        }
    }

    public long pending() throws SQLException {
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(
                        "SELECT COUNT(*) FROM mail_outbox WHERE status = 'pending'");
                ResultSet rows = statement.executeQuery()) {
            return rows.next() ? rows.getLong(1) : 0;
        }
    }

    public int cleanup(Instant finishedBefore, int limit) throws SQLException {
        String sql = "DELETE FROM mail_outbox WHERE status <> 'pending' AND finished_at < ? LIMIT ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(finishedBefore));
            statement.setInt(2, limit);
            return statement.executeUpdate();
        }
    }

    private static String truncate(String value, int max) {
        return value == null ? null : value.substring(0, Math.min(value.length(), max));
    }
}
