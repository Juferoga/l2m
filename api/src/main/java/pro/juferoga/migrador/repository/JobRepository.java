package pro.juferoga.migrador.repository;

import com.fasterxml.jackson.core.JsonProcessingException;
import com.fasterxml.jackson.databind.JsonNode;
import com.fasterxml.jackson.databind.ObjectMapper;
import io.agroal.api.AgroalDataSource;
import jakarta.enterprise.context.ApplicationScoped;
import java.sql.Connection;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Timestamp;
import java.sql.Types;
import java.time.Instant;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;
import java.util.Optional;
import pro.juferoga.migrador.exception.DataAccessException;
import pro.juferoga.migrador.model.CodeStats;
import pro.juferoga.migrador.model.Job;
import pro.juferoga.migrador.model.IdempotencyRecord;
import pro.juferoga.migrador.model.JobEvent;
import pro.juferoga.migrador.model.OutboxMessage;
import pro.juferoga.migrador.model.JobRequest;
import pro.juferoga.migrador.model.JobSummaryRow;

@ApplicationScoped
public class JobRepository {

    private static final String LIST_COLUMNS = "id, created_at, updated_at, started_at, finished_at, status, "
            + "source_language, target_language, file_name, code_sha256, metrics_json, result_json, error, trace_id, "
            + "cache_hit, display_mode";
    private static final String OWNER_COLUMNS = ", owner, (SELECT display_name FROM app_user "
            + "WHERE app_user.email = migration_job.owner) AS owner_name";
    private static final String DETAIL_COLUMNS = LIST_COLUMNS + ", source_code";

    private final AgroalDataSource dataSource;
    private final ObjectMapper mapper;

    public JobRepository(AgroalDataSource dataSource, ObjectMapper mapper) {
        this.dataSource = dataSource;
        this.mapper = mapper;
    }

    public void insert(Job job, String owner, boolean retain, List<JobEvent> events, OutboxMessage outbox,
            IdempotencyRecord idempotency) {
        String sql = "INSERT INTO migration_job (id, created_at, updated_at, started_at, finished_at, status, "
                + "source_language, target_language, file_name, code_sha256, source_code, metrics_json, result_json, "
                + "error, trace_id, cache_hit, owner, retain, display_mode) "
                + "VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)";
        try (Connection connection = dataSource.getConnection()) {
            connection.setTransactionIsolation(Connection.TRANSACTION_READ_COMMITTED);
            connection.setAutoCommit(false);
            try (PreparedStatement statement = connection.prepareStatement(sql)) {
                if (idempotency != null) {
                    IdempotencyRepository.claim(connection, idempotency);
                }
                JobRequest request = job.request();
                statement.setString(1, job.id());
                statement.setTimestamp(2, timestamp(job.createdAt()));
                statement.setTimestamp(3, timestamp(job.updatedAt()));
                statement.setTimestamp(4, timestamp(job.startedAt()));
                statement.setTimestamp(5, timestamp(job.finishedAt()));
                statement.setString(6, job.status());
                statement.setString(7, request.sourceLanguage());
                statement.setString(8, request.targetLanguage());
                statement.setString(9, request.fileName());
                statement.setString(10, request.codeSha256());
                statement.setString(11, job.sourceCode());
                statement.setString(12, write(job.metrics()));
                statement.setString(13, job.result() == null ? null : write(job.result()));
                statement.setString(14, job.error());
                statement.setString(15, job.traceId());
                statement.setBoolean(16, job.cacheHit());
                statement.setString(17, owner);
                statement.setBoolean(18, retain);
                statement.setString(19, request.display());
                statement.executeUpdate();
                for (JobEvent event : events) {
                    insertEvent(connection, event);
                }
                if (outbox != null) {
                    OutboxRepository.insert(connection, outbox, job.createdAt());
                }
                connection.commit();
            } catch (SQLException | RuntimeException exception) {
                connection.rollback();
                throw exception;
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo crear la migracion", exception);
        }
    }

    public Optional<Job> findById(String id, String owner) {
        Objects.requireNonNull(owner, "owner");
        return findOne("id = ? AND owner = ?", List.of(id, owner), false);
    }

    public Optional<Job> findByIdAnyOwner(String id) {
        return findOne("id = ?", List.of(id), true);
    }

    private Optional<Job> findOne(String where, List<String> params, boolean withOwner) {
        String sql = "SELECT " + DETAIL_COLUMNS + (withOwner ? OWNER_COLUMNS : "") + " FROM migration_job "
                + "WHERE " + where;
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            bind(statement, params);
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? Optional.of(owned(toJob(rows, true), rows, withOwner)) : Optional.empty();
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer la migracion", exception);
        }
    }

    public List<Job> list(int limit, int offset, String status, String owner) {
        Objects.requireNonNull(owner, "owner");
        return listWhere(ownerWhere(status), ownerParams(owner, status), limit, offset, false);
    }

    public List<Job> listAllOwners(int limit, int offset, String status) {
        return listWhere(allWhere(status), allParams(status), limit, offset, true);
    }

    private List<Job> listWhere(String where, List<String> params, int limit, int offset, boolean withOwner) {
        String sql = "SELECT " + LIST_COLUMNS + (withOwner ? OWNER_COLUMNS : "") + " FROM migration_job WHERE " + where
                + "ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            int index = bind(statement, params);
            statement.setInt(index++, limit);
            statement.setInt(index, offset);
            List<Job> jobs = new ArrayList<>();
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    jobs.add(owned(toJob(rows, false), rows, withOwner));
                }
            }
            return jobs;
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo listar las migraciones", exception);
        }
    }

    public List<JobEvent> events(String jobId) {
        String sql = "SELECT job_id, ts, phase, level, message, duration_ms FROM migration_event WHERE job_id = ? ORDER BY id";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, jobId);
            List<JobEvent> events = new ArrayList<>();
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    int duration = rows.getInt("duration_ms");
                    events.add(new JobEvent(
                            rows.getString("job_id"),
                            instant(rows, "ts"),
                            rows.getString("phase"),
                            rows.getString("level"),
                            rows.getString("message"),
                            rows.wasNull() ? null : duration));
                }
            }
            return events;
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo leer la bitacora", exception);
        }
    }

    public long count(String status, String owner) {
        Objects.requireNonNull(owner, "owner");
        return countWhere(ownerWhere(status), ownerParams(owner, status));
    }

    public long countAllOwners(String status) {
        return countWhere(allWhere(status), allParams(status));
    }

    private long countWhere(String where, List<String> params) {
        String sql = "SELECT COUNT(*) FROM migration_job WHERE " + where;
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            bind(statement, params);
            try (ResultSet rows = statement.executeQuery()) {
                return rows.next() ? rows.getLong(1) : 0;
            }
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo contar las migraciones", exception);
        }
    }

    public List<JobSummaryRow> recentForSummary(int window, String owner) {
        String sql = "SELECT status, created_at, source_language, target_language, metrics_json, "
                + "JSON_EXTRACT(result_json, '$.report') AS report_json, cache_hit FROM migration_job "
                + "WHERE owner = ? ORDER BY created_at DESC LIMIT ?";
        try (Connection connection = dataSource.getConnection();
                PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, owner);
            statement.setInt(2, window);
            List<JobSummaryRow> result = new ArrayList<>();
            try (ResultSet rows = statement.executeQuery()) {
                while (rows.next()) {
                    result.add(new JobSummaryRow(
                            rows.getString("status"),
                            instant(rows, "created_at"),
                            rows.getString("source_language"),
                            rows.getString("target_language"),
                            read(rows.getString("metrics_json")),
                            read(rows.getString("report_json")),
                            rows.getBoolean("cache_hit")));
                }
            }
            return result;
        } catch (SQLException exception) {
            throw new DataAccessException("No se pudo calcular el resumen", exception);
        }
    }

    public boolean ping() {
        try (Connection connection = dataSource.getConnection()) {
            return connection.isValid(2);
        } catch (SQLException exception) {
            return false;
        }
    }

    private void insertEvent(Connection connection, JobEvent event) throws SQLException {
        String sql = "INSERT INTO migration_event (job_id, ts, phase, level, message, duration_ms) VALUES (?, ?, ?, ?, ?, ?)";
        try (PreparedStatement statement = connection.prepareStatement(sql)) {
            statement.setString(1, event.jobId());
            statement.setTimestamp(2, timestamp(event.ts()));
            statement.setString(3, event.phase());
            statement.setString(4, event.level());
            statement.setString(5, event.message());
            if (event.durationMs() == null) {
                statement.setNull(6, Types.INTEGER);
            } else {
                statement.setInt(6, event.durationMs());
            }
            statement.executeUpdate();
        }
    }

    private Job toJob(ResultSet rows, boolean detail) throws SQLException {
        JsonNode metrics = read(rows.getString("metrics_json"));
        String sourceCode = detail ? rows.getString("source_code") : null;
        int lines = detail ? CodeStats.lines(sourceCode) : metrics == null ? 0 : metrics.path("linesIn").asInt(0);
        JobRequest request = new JobRequest(
                rows.getString("source_language"),
                rows.getString("target_language"),
                rows.getString("file_name"),
                rows.getString("code_sha256"),
                lines,
                rows.getString("display_mode"));
        return new Job(
                rows.getString("id"),
                instant(rows, "created_at"),
                instant(rows, "updated_at"),
                instant(rows, "started_at"),
                instant(rows, "finished_at"),
                rows.getString("status"),
                request,
                sourceCode,
                metrics,
                read(rows.getString("result_json")),
                rows.getString("error"),
                rows.getString("trace_id"),
                rows.getBoolean("cache_hit"),
                null);
    }

    private static Timestamp timestamp(Instant value) {
        return value == null ? null : Timestamp.from(value);
    }

    private static Instant instant(ResultSet rows, String column) throws SQLException {
        Timestamp value = rows.getTimestamp(column);
        return value == null ? null : value.toInstant();
    }

    private JsonNode read(String json) {
        if (json == null) {
            return null;
        }
        try {
            return mapper.readTree(json);
        } catch (JsonProcessingException exception) {
            throw new DataAccessException("JSON corrupto en la base", exception);
        }
    }

    private String write(JsonNode node) {
        try {
            return mapper.writeValueAsString(node);
        } catch (JsonProcessingException exception) {
            throw new DataAccessException("No se pudo serializar", exception);
        }
    }

    private static String ownerWhere(String status) {
        return "owner = ? " + (status == null ? "" : "AND status = ? ");
    }

    private static List<String> ownerParams(String owner, String status) {
        return status == null ? List.of(owner) : List.of(owner, status);
    }

    private static String allWhere(String status) {
        return status == null ? "1 = 1 " : "status = ? ";
    }

    private static List<String> allParams(String status) {
        return status == null ? List.of() : List.of(status);
    }

    private static int bind(PreparedStatement statement, List<String> params) throws SQLException {
        int index = 1;
        for (String param : params) {
            statement.setString(index++, param);
        }
        return index;
    }

    private static Job owned(Job job, ResultSet rows, boolean withOwner) throws SQLException {
        return withOwner ? job.withOwner(rows.getString("owner")).withOwnerName(rows.getString("owner_name")) : job;
    }
}
