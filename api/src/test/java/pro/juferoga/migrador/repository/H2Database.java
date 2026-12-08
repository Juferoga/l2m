package pro.juferoga.migrador.repository;

import static org.mockito.Mockito.mock;
import static org.mockito.Mockito.when;

import io.agroal.api.AgroalDataSource;
import java.sql.Connection;
import java.sql.DriverManager;
import java.sql.PreparedStatement;
import java.sql.ResultSet;
import java.sql.SQLException;
import java.sql.Statement;
import java.sql.Timestamp;
import java.time.Instant;
import java.util.UUID;
import org.h2.Driver;

public final class H2Database {

    private static final String[] SCHEMA = {
        "CREATE TABLE migration_job (id VARCHAR(40) PRIMARY KEY, created_at TIMESTAMP(3) NOT NULL, "
                + "updated_at TIMESTAMP(3) NOT NULL, started_at TIMESTAMP(3), finished_at TIMESTAMP(3), "
                + "status VARCHAR(16) NOT NULL, source_language VARCHAR(16) NOT NULL, "
                + "target_language VARCHAR(16) NOT NULL, file_name VARCHAR(100), code_sha256 CHAR(64) NOT NULL, "
                + "source_code CLOB NOT NULL, metrics_json CLOB NOT NULL, result_json CLOB, error CLOB, "
                + "trace_id VARCHAR(32), cache_hit BOOLEAN DEFAULT FALSE NOT NULL, "
                + "owner VARCHAR(100) DEFAULT 'anonymous' NOT NULL, lease_owner VARCHAR(100), "
                + "lease_until TIMESTAMP(3), runs INT DEFAULT 0 NOT NULL, retain BOOLEAN DEFAULT TRUE NOT NULL, "
                + "display_mode VARCHAR(8) DEFAULT 'logger' NOT NULL)",
        "CREATE TABLE project_job (id VARCHAR(40) PRIMARY KEY, created_at TIMESTAMP(3) NOT NULL, "
                + "updated_at TIMESTAMP(3) NOT NULL, started_at TIMESTAMP(3), finished_at TIMESTAMP(3), "
                + "status VARCHAR(16) NOT NULL, source_language VARCHAR(16) NOT NULL, "
                + "target_language VARCHAR(16) NOT NULL, project_name VARCHAR(60) NOT NULL, "
                + "archive_sha256 CHAR(64) NOT NULL, files_json CLOB NOT NULL, metrics_json CLOB NOT NULL, "
                + "result_json CLOB, error CLOB, trace_id VARCHAR(32), cache_hit BOOLEAN DEFAULT FALSE NOT NULL, "
                + "owner VARCHAR(100) DEFAULT 'anonymous' NOT NULL, lease_owner VARCHAR(100), "
                + "lease_until TIMESTAMP(3), runs INT DEFAULT 0 NOT NULL, retain BOOLEAN DEFAULT TRUE NOT NULL, "
                + "display_mode VARCHAR(8) DEFAULT 'logger' NOT NULL)",
        "CREATE TABLE migration_event (id BIGINT AUTO_INCREMENT PRIMARY KEY, job_id VARCHAR(40) NOT NULL, "
                + "ts TIMESTAMP(3) NOT NULL, phase VARCHAR(16), level VARCHAR(8) NOT NULL, "
                + "message VARCHAR(2000) NOT NULL, duration_ms INT)",
        "CREATE TABLE job_outbox (id BIGINT AUTO_INCREMENT PRIMARY KEY, job_id VARCHAR(40) NOT NULL, "
                + "kind VARCHAR(16) NOT NULL, traceparent VARCHAR(64), created_at TIMESTAMP(3) NOT NULL, "
                + "available_at TIMESTAMP(3) NOT NULL, attempts INT DEFAULT 0 NOT NULL, "
                + "publications INT DEFAULT 0 NOT NULL, sent_at TIMESTAMP(3), stream_id VARCHAR(40), "
                + "last_error VARCHAR(500), CONSTRAINT uk_job_outbox_job UNIQUE (job_id))",
        "CREATE INDEX idx_job_outbox_pending ON job_outbox (sent_at, available_at)",
        "CREATE TABLE idempotency_key (owner VARCHAR(100) NOT NULL, idem_key VARCHAR(128) NOT NULL, "
                + "request_sha256 CHAR(64) NOT NULL, job_id VARCHAR(40) NOT NULL, kind VARCHAR(16) NOT NULL, "
                + "created_at TIMESTAMP(3) NOT NULL, expires_at TIMESTAMP(3) NOT NULL, PRIMARY KEY (owner, idem_key))",
        "CREATE TABLE app_user (email VARCHAR(100) PRIMARY KEY, display_name VARCHAR(100), role VARCHAR(16) NOT NULL, "
                + "created_at TIMESTAMP(3) NOT NULL, last_seen_at TIMESTAMP(3), updated_at TIMESTAMP(3) NOT NULL, "
                + "updated_by VARCHAR(100), CONSTRAINT ck_app_user_role CHECK (role IN ('admin', 'migrador', 'auditor')), "
                + "CONSTRAINT ck_app_user_email_lower CHECK (email = LOWER(email)))",
        "ALTER TABLE app_user ADD COLUMN public_id CHAR(36) NULL",
        "ALTER TABLE app_user ADD CONSTRAINT uq_app_user_public_id UNIQUE (public_id)",
        "CREATE TABLE user_journey (email VARCHAR(100) NOT NULL, kind VARCHAR(16) NOT NULL, "
                + "journey_key VARCHAR(32) NOT NULL, version SMALLINT NOT NULL, status VARCHAR(16) NOT NULL, "
                + "step_reached SMALLINT DEFAULT 0 NOT NULL, started_at TIMESTAMP(3) NOT NULL, "
                + "updated_at TIMESTAMP(3) NOT NULL, finished_at TIMESTAMP(3), PRIMARY KEY (email, kind, journey_key))",
        "CREATE TABLE journey_event (id BIGINT AUTO_INCREMENT PRIMARY KEY, kind VARCHAR(16) NOT NULL, "
                + "journey_key VARCHAR(32) NOT NULL, version SMALLINT NOT NULL, step SMALLINT NOT NULL, "
                + "action VARCHAR(16) NOT NULL, role VARCHAR(16) NOT NULL, created_at TIMESTAMP(3) NOT NULL)",
        "CREATE TABLE survey_response (id BIGINT AUTO_INCREMENT PRIMARY KEY, survey_key VARCHAR(16) NOT NULL, "
                + "version SMALLINT NOT NULL, score TINYINT NOT NULL, comment VARCHAR(500), "
                + "source_language VARCHAR(32) NOT NULL, target_language VARCHAR(32) NOT NULL, kind VARCHAR(8) NOT NULL, "
                + "cached BOOLEAN NOT NULL, duration_bucket VARCHAR(8) NOT NULL, engine_version VARCHAR(32), "
                + "created_on DATE NOT NULL)",
        "CREATE TABLE email_reveal (id BIGINT AUTO_INCREMENT PRIMARY KEY, actor VARCHAR(100) NOT NULL, "
                + "target_public_id CHAR(36) NOT NULL, revealed_at TIMESTAMP(3) NOT NULL)",
        "CREATE TABLE mail_outbox (id BIGINT AUTO_INCREMENT PRIMARY KEY, event_key VARCHAR(160) NOT NULL, "
                + "kind VARCHAR(24) NOT NULL, ref_id VARCHAR(100) NOT NULL, recipient VARCHAR(100) NOT NULL, "
                + "status VARCHAR(16) DEFAULT 'pending' NOT NULL, created_at TIMESTAMP(3) NOT NULL, "
                + "available_at TIMESTAMP(3) NOT NULL, attempts INT DEFAULT 0 NOT NULL, finished_at TIMESTAMP(3), "
                + "message_id VARCHAR(200), last_error VARCHAR(500), CONSTRAINT uk_mail_outbox_event UNIQUE (event_key), "
                + "CONSTRAINT ck_mail_outbox_status CHECK (status IN ('pending', 'sent', 'skipped', 'dropped', 'failed')))",
        "CREATE TABLE mail_state (name VARCHAR(32) PRIMARY KEY, at TIMESTAMP(3) NOT NULL)"
    };

    private final String url;
    private final AgroalDataSource dataSource;

    private H2Database(String url, AgroalDataSource dataSource) {
        this.url = url;
        this.dataSource = dataSource;
    }

    public static H2Database create() {
        String url = "jdbc:h2:mem:l2m" + UUID.randomUUID().toString().replace("-", "")
                + ";MODE=MySQL;DATABASE_TO_LOWER=TRUE;DB_CLOSE_DELAY=-1;LOCK_TIMEOUT=2000";
        Driver.load();
        AgroalDataSource dataSource = mock(AgroalDataSource.class);
        try {
            when(dataSource.getConnection()).thenAnswer(invocation -> DriverManager.getConnection(url));
        } catch (SQLException exception) {
            throw new IllegalStateException(exception);
        }
        H2Database database = new H2Database(url, dataSource);
        for (String statement : SCHEMA) {
            database.execute(statement);
        }
        return database;
    }

    public AgroalDataSource dataSource() {
        return dataSource;
    }

    public Connection connect() throws SQLException {
        return DriverManager.getConnection(url);
    }

    public void execute(String sql) {
        try (Connection connection = connect(); Statement statement = connection.createStatement()) {
            statement.execute(sql);
        } catch (SQLException exception) {
            throw new IllegalStateException(exception);
        }
    }

    public void update(String sql, Object... values) {
        try (Connection connection = connect(); PreparedStatement statement = connection.prepareStatement(sql)) {
            for (int index = 0; index < values.length; index++) {
                Object value = values[index];
                if (value instanceof Instant instant) {
                    statement.setTimestamp(index + 1, Timestamp.from(instant));
                } else {
                    statement.setObject(index + 1, value);
                }
            }
            statement.executeUpdate();
        } catch (SQLException exception) {
            throw new IllegalStateException(exception);
        }
    }

    public void job(String table, String id, String owner, String status, Instant at) {
        boolean migration = table.equals("migration_job");
        String extra = migration ? "code_sha256, source_code" : "project_name, archive_sha256, files_json";
        String values = migration ? "'x', 'x'" : "'p', 'x', '[]'";
        update("INSERT INTO " + table + " (id, created_at, updated_at, status, source_language, target_language, "
                + "metrics_json, owner, " + extra + ") VALUES (?, ?, ?, ?, 'cobol', 'java', '{}', ?, " + values + ")",
                id, at, at, status, owner);
    }

    public long count(String sql) {
        try (Connection connection = connect(); Statement statement = connection.createStatement();
                ResultSet rows = statement.executeQuery(sql)) {
            rows.next();
            return rows.getLong(1);
        } catch (SQLException exception) {
            throw new IllegalStateException(exception);
        }
    }

    public String text(String sql) {
        try (Connection connection = connect(); Statement statement = connection.createStatement();
                ResultSet rows = statement.executeQuery(sql)) {
            return rows.next() ? rows.getString(1) : null;
        } catch (SQLException exception) {
            throw new IllegalStateException(exception);
        }
    }
}
