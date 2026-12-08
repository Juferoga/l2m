package pro.juferoga.migrador.repository;

import io.agroal.api.AgroalDataSource;
import jakarta.enterprise.context.ApplicationScoped;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.SQLIntegrityConstraintViolationException;
import java.sql.Timestamp;
import java.time.Instant;
import java.util.ArrayList;
import java.util.Collections;
import java.util.HashMap;
import java.util.List;
import java.util.Map;
import java.util.Objects;
import java.util.Optional;
import java.util.UUID;
import pro.juferoga.migrador.exception.ConflictException;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.exception.NotFoundException;
import pro.juferoga.migrador.model.AppUser;
import pro.juferoga.migrador.model.MailMessage;
import pro.juferoga.migrador.model.Role;
import pro.juferoga.migrador.model.UserActivity;

@ApplicationScoped
public class UserRepository {

    public static final String LAST_ADMIN = "last_admin";

    private static final String COLUMNS = "email, display_name, role, created_at, last_seen_at, updated_at, "
            + "updated_by, public_id";
    private static final String SEARCH = "(email LIKE ? ESCAPE '!' OR LOWER(display_name) LIKE ? ESCAPE '!') ";
    private static final String SEARCH_BY_NAME = "LOWER(display_name) LIKE ? ESCAPE '!' ";
    private static final String ACTIVITY = "SELECT owner, SUM(migrations), SUM(projects), SUM(failed), MAX(last_at) "
            + "FROM (SELECT owner, COUNT(*) AS migrations, 0 AS projects, "
            + "SUM(CASE WHEN status = 'failed' THEN 1 ELSE 0 END) AS failed, MAX(created_at) AS last_at "
            + "FROM migration_job WHERE owner IN (%1$s) GROUP BY owner "
            + "UNION ALL SELECT owner, 0, COUNT(*), SUM(CASE WHEN status = 'failed' THEN 1 ELSE 0 END), "
            + "MAX(created_at) FROM project_job WHERE owner IN (%1$s) GROUP BY owner) activity GROUP BY owner";

    private final AgroalDataSource dataSource;

    public UserRepository(AgroalDataSource dataSource) {
        this.dataSource = dataSource;
    }

    public Optional<AppUser> find(String email) {
        Objects.requireNonNull(email, "email");
        String sql = "SELECT " + COLUMNS + " FROM app_user WHERE email = ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, email);
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? Optional.of(withPublicId(connection, toUser(rows))) : Optional.empty();
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer el usuario", exception);
        }
    }

    public Optional<AppUser> findByPublicId(String publicId) {
        Objects.requireNonNull(publicId, "publicId");
        String sql = "SELECT " + COLUMNS + " FROM app_user WHERE public_id = ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, publicId);
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? Optional.of(toUser(rows)) : Optional.empty();
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer el usuario", exception);
        }
    }

    public boolean insert(String email, String displayName, Role role, Instant now) {
        return register(email, displayName, role, now, List.of());
    }

    public boolean register(String email, String displayName, Role role, Instant now, List<MailMessage> mails) {
        String sql = "INSERT INTO app_user (email, display_name, role, created_at, last_seen_at, updated_at, "
                + "updated_by, public_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?)";
        try (Connection connection = dataSource.getConnection()) {
            boolean autoCommit = connection.getAutoCommit();
            connection.setAutoCommit(false);
            try (PreparedStatement statement = connection.prepareStatement(sql)) {
                Timestamp at = Timestamp.from(now);
                statement.setString(1, email);
                statement.setString(2, displayName);
                statement.setString(3, role.value());
                statement.setTimestamp(4, at);
                statement.setTimestamp(5, at);
                statement.setTimestamp(6, at);
                statement.setString(7, "registro");
                statement.setString(8, UUID.randomUUID().toString());
                boolean inserted = statement.executeUpdate() == 1;
                for (MailMessage mail : mails) {
                    MailOutboxRepository.enqueue(connection, mail, now);
                }
                connection.commit();
                return inserted;
            } catch (SQLException | RuntimeException exception) {
                connection.rollback();
                throw exception;
            } finally {
                connection.setAutoCommit(autoCommit);
            }
        } catch (SQLIntegrityConstraintViolationException exception) {
            return false;
        } catch (SQLException exception) {
            if (isDuplicate(exception)) {
                return false;
            }
            throw new DataAccessException("No se pudo registrar el usuario", exception);
        }
    }

    public void touch(String email, String displayName, Instant now) {
        String sql = "UPDATE app_user SET last_seen_at = ?, display_name = COALESCE(?, display_name) WHERE email = ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setTimestamp(1, Timestamp.from(now));
            statement.setString(2, displayName);
            statement.setString(3, email);
            statement.executeUpdate();
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo actualizar el usuario", exception);
        }
    }

    public void promote(String email, String by, Instant now) {
        String sql = "UPDATE app_user SET role = ?, updated_at = ?, updated_by = ? WHERE email = ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, Role.ADMIN.value());
            statement.setTimestamp(2, Timestamp.from(now));
            statement.setString(3, by);
            statement.setString(4, email);
            statement.executeUpdate();
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo actualizar el rol", exception);
        }
    }

    public Role changeRole(String email, Role role, String by, Instant now) {
        try (Connection connection = dataSource.getConnection()) {
            boolean autoCommit = connection.getAutoCommit();
            connection.setAutoCommit(false);
            try {
                Role previous = changeRole(connection, email, role, by, now);
                connection.commit();
                return previous;
            } catch (SQLException | RuntimeException exception) {
                connection.rollback();
                throw exception;
            } finally {
                connection.setAutoCommit(autoCommit);
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo cambiar el rol", exception);
        }
    }

    private static Role changeRole(Connection connection, String email, Role role, String by, Instant now)
            throws SQLException {
        List<String> admins = new ArrayList<>();
        try (PreparedStatement statement = connection.prepareStatement(
                "SELECT email FROM app_user WHERE role = ? ORDER BY email FOR UPDATE")) {
            statement.setString(1, Role.ADMIN.value());
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    admins.add(rows.getString(1));
                }
            }
        }
        Role previous;
        try (PreparedStatement statement = connection.prepareStatement(
                "SELECT role FROM app_user WHERE email = ? FOR UPDATE")) {
            statement.setString(1, email);
            try (ResultSet rows = statement.executeQuery()) {
                if (!rows.next()) {
                    throw new NotFoundException("No existe el usuario");
                }
                previous = Role.parse(rows.getString(1)).orElseThrow(() -> new DataAccessException(
                        "Rol desconocido en la base", new SQLException("role")));
            }
        }
        if (previous == role) {
            return previous;
        }
        if (previous == Role.ADMIN && admins.size() <= 1) {
            throw new ConflictException(LAST_ADMIN, "No se puede quitar el rol al ultimo admin");
        }
        try (PreparedStatement statement = connection.prepareStatement(
                "UPDATE app_user SET role = ?, updated_at = ?, updated_by = ? WHERE email = ?")) {
            statement.setString(1, role.value());
            statement.setTimestamp(2, Timestamp.from(now));
            statement.setString(3, by);
            statement.setString(4, email);
            statement.executeUpdate();
        }
        return previous;
    }

    public List<AppUser> list(int limit, int offset, String query, boolean byEmail) {
        String sql = "SELECT " + COLUMNS + " FROM app_user " + where(query, byEmail)
                + "ORDER BY created_at, email LIMIT ? OFFSET ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            int index = bindSearch(statement, query, byEmail);
            statement.setInt(index++, limit);
            statement.setInt(index, offset);
            List<AppUser> users = new ArrayList<>();
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    users.add(toUser(rows));
                }
            }
            for (int row = 0; row < users.size(); row++) {
                users.set(row, withPublicId(connection, users.get(row)));
            }
            return users;
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo listar los usuarios", exception);
        }
    }

    public long count(String query, boolean byEmail) {
        String sql = "SELECT COUNT(*) FROM app_user " + where(query, byEmail);
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            bindSearch(statement, query, byEmail);
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? rows.getLong(1) : 0;
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo contar los usuarios", exception);
        }
    }

    public Map<String, UserActivity> activity(List<String> emails) {
        if (emails.isEmpty()) {
            return Map.of();
        }
        String sql = ACTIVITY.formatted(String.join(", ", Collections.nCopies(emails.size(), "?")));
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            int index = 1;
            for (int pass = 0; pass < 2; pass++) {
                for (String email : emails) {
                    statement.setString(index++, email);
                }
            }
            Map<String, UserActivity> activity = new HashMap<>();
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    Timestamp last = rows.getTimestamp(5);
                    activity.put(rows.getString(1), new UserActivity(rows.getLong(2), rows.getLong(3), rows.getLong(4),
                            last == null ? null : last.toInstant()));
                }
            }
            return activity;
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer la actividad de los usuarios", exception);
        }
    }

    public void recordReveal(String actor, String publicId, Instant now) {
        String sql = "INSERT INTO email_reveal (actor, target_public_id, revealed_at) VALUES (?, ?, ?)";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, actor);
            statement.setString(2, publicId);
            statement.setTimestamp(3, Timestamp.from(now));
            statement.executeUpdate();
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo registrar la consulta del correo", exception);
        }
    }

    private static AppUser withPublicId(Connection connection, AppUser user) throws SQLException {
        if (user.publicId() != null) {
            return user;
        }
        try (PreparedStatement statement = connection.prepareStatement(
                "UPDATE app_user SET public_id = ? WHERE email = ? AND public_id IS NULL")) {
            String id = UUID.randomUUID().toString();
            statement.setString(1, id);
            statement.setString(2, user.email());
            if (statement.executeUpdate() == 1) {
                return user.withPublicId(id);
            }
        }
        try (PreparedStatement statement = connection.prepareStatement(
                "SELECT public_id FROM app_user WHERE email = ?")) {
            statement.setString(1, user.email());
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? user.withPublicId(rows.getString(1)) : user;
            }
        }
    }

    private static String where(String query, boolean byEmail) {
        if (query == null) {
            return "";
        }
        return "WHERE " + (byEmail ? SEARCH : SEARCH_BY_NAME);
    }

    static String likePattern(String query) {
        return "%" + query.replace("!", "!!").replace("%", "!%").replace("_", "!_") + "%";
    }

    private static int bindSearch(PreparedStatement statement, String query, boolean byEmail) throws SQLException {
        if (query == null) {
            return 1;
        }
        String pattern = likePattern(query);
        statement.setString(1, pattern);
        if (!byEmail) {
            return 2;
        }
        statement.setString(2, pattern);
        return 3;
    }

    private static boolean isDuplicate(SQLException exception) {
        return "23000".equals(exception.getSQLState()) || "23505".equals(exception.getSQLState());
    }

    private static AppUser toUser(ResultSet rows) throws SQLException {
        return new AppUser(
                rows.getString("email"),
                rows.getString("display_name"),
                Role.parse(rows.getString("role")).orElseThrow(() -> new SQLException("Rol desconocido en la base")),
                instant(rows, "created_at"),
                instant(rows, "last_seen_at"),
                instant(rows, "updated_at"),
                rows.getString("updated_by"),
                rows.getString("public_id"));
    }

    private static Instant instant(ResultSet rows, String column) throws SQLException {
        Timestamp value = rows.getTimestamp(column);
        return value == null ? null : value.toInstant();
    }
}
