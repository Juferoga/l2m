package pro.juferoga.migrador.repository;

import io.agroal.api.AgroalDataSource;
import jakarta.enterprise.context.ApplicationScoped;
import java.sql.Connection;
import java.sql.Date;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Timestamp;
import java.time.Instant;
import java.time.LocalDate;
import java.time.ZoneOffset;
import java.util.ArrayList;
import java.util.List;
import java.util.Map;
import java.util.Optional;
import java.util.TreeMap;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.model.SurveyComment;
import pro.juferoga.migrador.model.SurveyContext;
import pro.juferoga.migrador.model.SurveyEntry;
import pro.juferoga.migrador.model.SurveyOutcome;
import pro.juferoga.migrador.model.SurveyPair;

@ApplicationScoped
public class SurveyRepository {

    public static final String KIND = "survey";

    private static final int ATTEMPTS = 2;

    private final AgroalDataSource dataSource;

    public SurveyRepository(AgroalDataSource dataSource) {
        this.dataSource = dataSource;
    }

    public Optional<Instant> lastOffer(String email, String key) {
        try (Connection connection = dataSource.getConnection()) {
            return Optional.ofNullable(lastOffer(connection, email, key, false));
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer la encuesta", exception);
        }
    }

    public boolean offer(String email, String key, int version, SurveyOutcome outcome, SurveyEntry entry,
            Instant now, Instant since) {
        for (int attempt = 1;; attempt++) {
            try {
                return write(email, key, version, outcome, entry, now, since);
            } catch (SQLException exception) {
                if (attempt >= ATTEMPTS || !isDuplicate(exception)) {
                    throw new DataAccessException("No se pudo guardar la encuesta", exception);
                }
            }
        }
    }

    private boolean write(String email, String key, int version, SurveyOutcome outcome, SurveyEntry entry,
            Instant now, Instant since) throws SQLException {
        try (Connection connection = dataSource.getConnection()) {
            boolean autoCommit = connection.getAutoCommit();
            connection.setAutoCommit(false);
            try {
                Instant last = lastOffer(connection, email, key, true);
                if (last != null && last.isAfter(since)) {
                    connection.rollback();
                    return false;
                }
                if (last == null) {
                    insertOffer(connection, email, key, version, outcome, now);
                } else {
                    updateOffer(connection, email, key, version, outcome, now);
                }
                if (entry != null) {
                    insertResponse(connection, key, version, entry, now);
                }
                connection.commit();
                return true;
            } catch (SQLException | RuntimeException exception) {
                connection.rollback();
                throw exception;
            } finally {
                connection.setAutoCommit(autoCommit);
            }
        }
    }

    private static Instant lastOffer(Connection connection, String email, String key, boolean lock)
            throws SQLException {
        String sql = "SELECT updated_at FROM user_journey WHERE email = ? AND kind = ? AND journey_key = ?"
                + (lock ? " FOR UPDATE" : "");
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, email);
            statement.setString(2, KIND);
            statement.setString(3, key);
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? rows.getTimestamp(1).toInstant() : null;
            }
        }
    }

    private static void insertOffer(Connection connection, String email, String key, int version,
            SurveyOutcome outcome, Instant now) throws SQLException {
        try (PreparedStatement statement = connection.prepareStatement("INSERT INTO user_journey "
                + "(version, status, updated_at, finished_at, started_at, email, kind, journey_key) "
                + "VALUES (?, ?, ?, ?, ?, ?, ?, ?)")) {
            bindOffer(statement, version, outcome, now);
            statement.setTimestamp(5, Timestamp.from(now));
            statement.setString(6, email);
            statement.setString(7, KIND);
            statement.setString(8, key);
            statement.executeUpdate();
        }
    }

    private static void updateOffer(Connection connection, String email, String key, int version,
            SurveyOutcome outcome, Instant now) throws SQLException {
        try (PreparedStatement statement = connection.prepareStatement("UPDATE user_journey SET version = ?, "
                + "status = ?, updated_at = ?, finished_at = ? WHERE email = ? AND kind = ? AND journey_key = ?")) {
            bindOffer(statement, version, outcome, now);
            statement.setString(5, email);
            statement.setString(6, KIND);
            statement.setString(7, key);
            statement.executeUpdate();
        }
    }

    private static void bindOffer(PreparedStatement statement, int version, SurveyOutcome outcome, Instant now)
            throws SQLException {
        statement.setInt(1, version);
        statement.setString(2, outcome.value());
        statement.setTimestamp(3, Timestamp.from(now));
        statement.setTimestamp(4, Timestamp.from(now));
    }

    private static void insertResponse(Connection connection, String key, int version, SurveyEntry entry,
            Instant now) throws SQLException {
        SurveyContext context = entry.context();
        try (PreparedStatement statement = connection.prepareStatement("INSERT INTO survey_response "
                + "(survey_key, version, score, comment, source_language, target_language, kind, cached, "
                + "duration_bucket, engine_version, created_on) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)")) {
            statement.setString(1, key);
            statement.setInt(2, version);
            statement.setInt(3, entry.score());
            statement.setString(4, entry.comment());
            statement.setString(5, context.sourceLanguage());
            statement.setString(6, context.targetLanguage());
            statement.setString(7, context.kind());
            statement.setBoolean(8, context.cached());
            statement.setString(9, context.durationBucket());
            statement.setString(10, context.engineVersion());
            statement.setDate(11, Date.valueOf(LocalDate.ofInstant(now, ZoneOffset.UTC)));
            statement.executeUpdate();
        }
    }

    public Map<Integer, Long> distribution(String key, int version) {
        Map<Integer, Long> counts = new TreeMap<>();
        query("SELECT score, COUNT(*) FROM survey_response WHERE survey_key = ? AND version = ? GROUP BY score",
                key, version, rows -> counts.put(rows.getInt(1), rows.getLong(2)));
        return counts;
    }

    public long dismissed(String key, int version) {
        long[] count = {0};
        query("SELECT COUNT(*) FROM user_journey WHERE journey_key = ? AND version = ? AND kind = '" + KIND
                + "' AND status = '" + SurveyOutcome.DISMISSED.value() + "'", key, version,
                rows -> count[0] = rows.getLong(1));
        return count[0];
    }

    public List<SurveyPair> pairs(String key, int version, int minimum) {
        List<SurveyPair> pairs = new ArrayList<>();
        query("SELECT source_language, target_language, COUNT(*), AVG(score) FROM survey_response "
                + "WHERE survey_key = ? AND version = ? GROUP BY source_language, target_language "
                + "HAVING COUNT(*) >= " + minimum + " ORDER BY COUNT(*) DESC, source_language, target_language",
                key, version, rows -> pairs.add(new SurveyPair(rows.getString(1), rows.getString(2),
                        rows.getLong(3), rows.getDouble(4))));
        return pairs;
    }

    public List<SurveyComment> comments(String key, int version, int limit) {
        List<SurveyComment> comments = new ArrayList<>();
        query("SELECT created_on, score, comment FROM survey_response WHERE survey_key = ? AND version = ? "
                + "AND comment IS NOT NULL ORDER BY created_on DESC, id DESC LIMIT " + limit, key, version,
                rows -> comments.add(new SurveyComment(rows.getDate(1).toLocalDate(), rows.getInt(2),
                        rows.getString(3))));
        return comments;
    }

    private void query(String sql, String key, int version, RowReader reader) {
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, key);
            statement.setInt(2, version);
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    reader.read(rows);
                }
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo resumir la encuesta", exception);
        }
    }

    @FunctionalInterface
    private interface RowReader {
        void read(ResultSet rows) throws SQLException;
    }

    private static boolean isDuplicate(SQLException exception) {
        return "23000".equals(exception.getSQLState()) || "23505".equals(exception.getSQLState());
    }
}
