package pro.juferoga.migrador.repository;

import io.agroal.api.AgroalDataSource;
import jakarta.enterprise.context.ApplicationScoped;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Timestamp;
import java.time.Instant;
import java.util.Optional;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.exception.IdempotencyConflictException;
import pro.juferoga.migrador.model.IdempotencyRecord;

@ApplicationScoped
public class IdempotencyRepository {

    private final AgroalDataSource dataSource;

    public IdempotencyRepository(AgroalDataSource dataSource) {
        this.dataSource = dataSource;
    }

    public Optional<IdempotencyRecord> find(String owner, String key, Instant now) {
        String sql = "SELECT owner, idem_key, request_sha256, job_id, kind, created_at, expires_at FROM idempotency_key "
                + "WHERE owner = ? AND idem_key = ? AND expires_at > ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, owner);
            statement.setString(2, key);
            statement.setTimestamp(3, Timestamp.from(now));
            try (ResultSet rows = statement.executeQuery()) {
                if (!rows.next()) {
                    return Optional.empty();
                }
                return Optional.of(new IdempotencyRecord(rows.getString("owner"), rows.getString("idem_key"),
                        rows.getString("request_sha256"), rows.getString("job_id"), rows.getString("kind"),
                        rows.getTimestamp("created_at").toInstant(), rows.getTimestamp("expires_at").toInstant()));
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer la llave de idempotencia", exception);
        }
    }

    public static void claim(Connection connection, IdempotencyRecord record) throws SQLException {
        try {
            try (PreparedStatement expired = connection.prepareStatement(
                    "DELETE FROM idempotency_key WHERE owner = ? AND idem_key = ? AND expires_at <= ?")) {
                expired.setString(1, record.owner());
                expired.setString(2, record.key());
                expired.setTimestamp(3, Timestamp.from(record.createdAt()));
                expired.executeUpdate();
            }
            try (PreparedStatement insert = connection.prepareStatement("INSERT INTO idempotency_key (owner, idem_key, "
                    + "request_sha256, job_id, kind, created_at, expires_at) VALUES (?, ?, ?, ?, ?, ?, ?)")) {
                insert.setString(1, record.owner());
                insert.setString(2, record.key());
                insert.setString(3, record.requestSha256());
                insert.setString(4, record.jobId());
                insert.setString(5, record.kind());
                insert.setTimestamp(6, Timestamp.from(record.createdAt()));
                insert.setTimestamp(7, Timestamp.from(record.expiresAt()));
                insert.executeUpdate();
            }
        } catch (SQLException exception) {
            String state = exception.getSQLState();
            if (state != null && (state.startsWith("23") || state.equals("40001"))) {
                throw new IdempotencyConflictException(exception);
            }
            throw exception;
        }
    }

    public int cleanup(Instant now, int limit) throws SQLException {
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(
                        "DELETE FROM idempotency_key WHERE expires_at <= ? LIMIT ?")) {
            statement.setTimestamp(1, Timestamp.from(now));
            statement.setInt(2, limit);
            return statement.executeUpdate();
        }
    }
}
