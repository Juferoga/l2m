CREATE TABLE migration_job (
    id VARCHAR(40) NOT NULL,
    created_at DATETIME(3) NOT NULL,
    updated_at DATETIME(3) NOT NULL,
    started_at DATETIME(3) NULL,
    finished_at DATETIME(3) NULL,
    status VARCHAR(16) NOT NULL,
    source_language VARCHAR(16) NOT NULL,
    target_language VARCHAR(16) NOT NULL,
    file_name VARCHAR(100) NULL,
    code_sha256 CHAR(64) NOT NULL,
    source_code MEDIUMTEXT NOT NULL,
    metrics_json JSON NOT NULL,
    result_json JSON NULL,
    error TEXT NULL,
    trace_id VARCHAR(32) NULL,
    cache_hit BOOLEAN NOT NULL DEFAULT FALSE,
    PRIMARY KEY (id),
    INDEX idx_migration_job_created (created_at),
    INDEX idx_migration_job_status_created (status, created_at)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;

CREATE TABLE migration_event (
    id BIGINT NOT NULL AUTO_INCREMENT,
    job_id VARCHAR(40) NOT NULL,
    ts DATETIME(3) NOT NULL,
    phase VARCHAR(16) NULL,
    level VARCHAR(8) NOT NULL,
    message VARCHAR(2000) NOT NULL,
    duration_ms INT NULL,
    PRIMARY KEY (id),
    INDEX idx_migration_event_job (job_id, id)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;
