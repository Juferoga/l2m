CREATE TABLE job_outbox (
    id BIGINT NOT NULL AUTO_INCREMENT,
    job_id VARCHAR(40) NOT NULL,
    kind VARCHAR(16) NOT NULL,
    traceparent VARCHAR(64) NULL,
    created_at DATETIME(3) NOT NULL,
    available_at DATETIME(3) NOT NULL,
    attempts INT NOT NULL DEFAULT 0,
    publications INT NOT NULL DEFAULT 0,
    sent_at DATETIME(3) NULL,
    stream_id VARCHAR(40) NULL,
    last_error VARCHAR(500) NULL,
    PRIMARY KEY (id),
    UNIQUE KEY uk_job_outbox_job (job_id),
    INDEX idx_job_outbox_pending (sent_at, available_at)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;
