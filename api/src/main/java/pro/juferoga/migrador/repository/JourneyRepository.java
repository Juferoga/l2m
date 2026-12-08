package pro.juferoga.migrador.repository;

import io.agroal.api.AgroalDataSource;
import jakarta.enterprise.context.ApplicationScoped;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Timestamp;
import java.time.Instant;
import java.time.temporal.ChronoUnit;
import java.util.Collections;
import java.util.EnumMap;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.Optional;
import java.util.TreeMap;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.model.JourneyActivation;
import pro.juferoga.migrador.model.JourneyBatch;
import pro.juferoga.migrador.model.JourneyEvent;
import pro.juferoga.migrador.model.JourneyStatus;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.model.UserJourney;

@ApplicationScoped
public class JourneyRepository {

    public static final String NO_JOURNEY = "none";

    private static final int ATTEMPTS = 2;
    private static final String COLUMNS = "version, status, step_reached, started_at, updated_at, finished_at";
    private static final String SUCCEEDED = "EXISTS (SELECT 1 FROM migration_job m WHERE m.owner = u.email "
            + "AND m.status = 'done') OR EXISTS (SELECT 1 FROM project_job p WHERE p.owner = u.email "
            + "AND p.status = 'done')";
    private static final String GROUP = "COALESCE(j.status, '" + NO_JOURNEY + "')";

    private final AgroalDataSource dataSource;

    public JourneyRepository(AgroalDataSource dataSource) {
        this.dataSource = dataSource;
    }

    public Optional<UserJourney> find(String email, String kind, String key) {
        try (Connection connection = dataSource.getConnection()) {
            return Optional.ofNullable(read(connection, email, kind, key, false));
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer el recorrido", exception);
        }
    }

    public Map<String, UserJourney> find(List<String> emails, String kind, String key) {
        if (emails.isEmpty()) {
            return Map.of();
        }
        String sql = "SELECT email, " + COLUMNS + " FROM user_journey WHERE kind = ? AND journey_key = ? AND email IN ("
                + String.join(", ", Collections.nCopies(emails.size(), "?")) + ")";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, kind);
            statement.setString(2, key);
            int index = 3;
            for (String email : emails) {
                statement.setString(index++, email);
            }
            Map<String, UserJourney> journeys = new HashMap<>();
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    journeys.put(rows.getString("email"), toJourney(rows));
                }
            }
            return journeys;
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer los recorridos", exception);
        }
    }

    public UserJourney record(String email, Role role, String kind, String key, JourneyBatch batch, Instant now) {
        for (int attempt = 1;; attempt++) {
            try {
                return write(email, role, kind, key, batch, now);
            } catch (SQLException exception) {
                if (attempt >= ATTEMPTS || !isDuplicate(exception)) {
                    throw new DataAccessException("No se pudo guardar el recorrido", exception);
                }
            }
        }
    }

    private UserJourney write(String email, Role role, String kind, String key, JourneyBatch batch, Instant now)
            throws SQLException {
        try (Connection connection = dataSource.getConnection()) {
            boolean autoCommit = connection.getAutoCommit();
            connection.setAutoCommit(false);
            try {
                if (batch.measured()) {
                    insertEvents(connection, role, kind, key, batch, now);
                }
                UserJourney current = read(connection, email, kind, key, true);
                UserJourney next = current;
                for (JourneyEvent event : batch.events()) {
                    next = UserJourney.apply(next, batch.version(), event, now);
                }
                if (current == null && next != null) {
                    insertState(connection, email, kind, key, next);
                } else if (!Objects.equals(current, next)) {
                    updateState(connection, email, kind, key, next);
                }
                connection.commit();
                return next;
            } catch (SQLException | RuntimeException exception) {
                connection.rollback();
                throw exception;
            } finally {
                connection.setAutoCommit(autoCommit);
            }
        }
    }

    private static void insertEvents(Connection connection, Role role, String kind, String key, JourneyBatch batch,
            Instant now) throws SQLException {
        try (PreparedStatement statement = connection.prepareStatement("INSERT INTO journey_event "
                + "(kind, journey_key, version, step, action, role, created_at) VALUES (?, ?, ?, ?, ?, ?, ?)")) {
            for (JourneyEvent event : batch.events()) {
                statement.setString(1, kind);
                statement.setString(2, key);
                statement.setInt(3, batch.version());
                statement.setInt(4, event.step());
                statement.setString(5, event.action());
                statement.setString(6, role.value());
                statement.setTimestamp(7, Timestamp.from(now.truncatedTo(ChronoUnit.HOURS)));
                statement.addBatch();
            }
            statement.executeBatch();
        }
    }

    private static UserJourney read(Connection connection, String email, String kind, String key, boolean lock)
            throws SQLException {
        String sql = "SELECT " + COLUMNS + " FROM user_journey WHERE email = ? AND kind = ? AND journey_key = ?"
                + (lock ? " FOR UPDATE" : "");
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, email);
            statement.setString(2, kind);
            statement.setString(3, key);
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? toJourney(rows) : null;
            }
        }
    }

    private static void insertState(Connection connection, String email, String kind, String key, UserJourney journey)
            throws SQLException {
        try (PreparedStatement statement = connection.prepareStatement("INSERT INTO user_journey "
                + "(version, status, step_reached, started_at, updated_at, finished_at, email, kind, journey_key) "
                + "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")) {
            bindState(statement, email, kind, key, journey);
            statement.executeUpdate();
        }
    }

    private static void updateState(Connection connection, String email, String kind, String key, UserJourney journey)
            throws SQLException {
        try (PreparedStatement statement = connection.prepareStatement("UPDATE user_journey SET version = ?, "
                + "status = ?, step_reached = ?, started_at = ?, updated_at = ?, finished_at = ? "
                + "WHERE email = ? AND kind = ? AND journey_key = ?")) {
            bindState(statement, email, kind, key, journey);
            statement.executeUpdate();
        }
    }

    private static void bindState(PreparedStatement statement, String email, String kind, String key,
            UserJourney journey) throws SQLException {
        statement.setInt(1, journey.version());
        statement.setString(2, journey.status().value());
        statement.setInt(3, journey.stepReached());
        statement.setTimestamp(4, Timestamp.from(journey.startedAt()));
        statement.setTimestamp(5, Timestamp.from(journey.updatedAt()));
        statement.setTimestamp(6, journey.finishedAt() == null ? null : Timestamp.from(journey.finishedAt()));
        statement.setString(7, email);
        statement.setString(8, kind);
        statement.setString(9, key);
    }

    public int latestVersion(String kind, String key) {
        String sql = "SELECT MAX(version) FROM user_journey WHERE kind = ? AND journey_key = ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, kind);
            statement.setString(2, key);
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? rows.getInt(1) : 0;
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer la version del recorrido", exception);
        }
    }

    public Map<JourneyStatus, Long> statuses(String kind, String key, int version) {
        String sql = "SELECT status, COUNT(*) FROM user_journey WHERE kind = ? AND journey_key = ? AND version = ? "
                + "GROUP BY status";
        Map<JourneyStatus, Long> counts = new EnumMap<>(JourneyStatus.class);
        query(sql, kind, key, version, rows -> counts.put(JourneyStatus.of(rows.getString(1)), rows.getLong(2)));
        return counts;
    }

    public Map<Integer, Long> stepsReached(String kind, String key, int version) {
        String sql = "SELECT step_reached, COUNT(*) FROM user_journey WHERE kind = ? AND journey_key = ? "
                + "AND version = ? GROUP BY step_reached";
        Map<Integer, Long> counts = new TreeMap<>();
        query(sql, kind, key, version, rows -> counts.put(rows.getInt(1), rows.getLong(2)));
        return counts;
    }

    public Map<String, JourneyActivation> activation(String kind, String key, int version) {
        String sql = "SELECT " + GROUP + ", COUNT(*), SUM(CASE WHEN " + SUCCEEDED + " THEN 1 ELSE 0 END) "
                + "FROM app_user u LEFT JOIN user_journey j ON j.email = u.email AND j.kind = ? "
                + "AND j.journey_key = ? AND j.version = ? GROUP BY " + GROUP;
        Map<String, JourneyActivation> groups = new HashMap<>();
        query(sql, kind, key, version, rows -> groups.put(rows.getString(1),
                new JourneyActivation(rows.getString(1), rows.getLong(2), rows.getLong(3))));
        return groups;
    }

    private void query(String sql, String kind, String key, int version, RowReader reader) {
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, kind);
            statement.setString(2, key);
            statement.setInt(3, version);
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    reader.read(rows);
                }
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo resumir el recorrido", exception);
        }
    }

    @FunctionalInterface
    private interface RowReader {
        void read(ResultSet rows) throws SQLException;
    }

    private static boolean isDuplicate(SQLException exception) {
        return "23000".equals(exception.getSQLState()) || "23505".equals(exception.getSQLState());
    }

    private static UserJourney toJourney(ResultSet rows) throws SQLException {
        Timestamp finished = rows.getTimestamp("finished_at");
        return new UserJourney(
                rows.getInt("version"),
                JourneyStatus.of(rows.getString("status")),
                rows.getInt("step_reached"),
                rows.getTimestamp("started_at").toInstant(),
                rows.getTimestamp("updated_at").toInstant(),
                finished == null ? null : finished.toInstant());
    }
}
