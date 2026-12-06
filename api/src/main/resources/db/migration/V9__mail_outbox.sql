CREATE TABLE mail_outbox (
    id BIGINT NOT NULL AUTO_INCREMENT,
    event_key VARCHAR(160) NOT NULL,
    kind VARCHAR(24) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    ref_id VARCHAR(100) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL,
    recipient VARCHAR(100) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL,
    status VARCHAR(16) CHARACTER SET ascii COLLATE ascii_bin NOT NULL DEFAULT 'pending',
    created_at DATETIME(3) NOT NULL,
    available_at DATETIME(3) NOT NULL,
    attempts INT NOT NULL DEFAULT 0,
    finished_at DATETIME(3) NULL,
    message_id VARCHAR(200) NULL,
    last_error VARCHAR(500) NULL,
    PRIMARY KEY (id),
    UNIQUE KEY uk_mail_outbox_event (event_key),
    INDEX idx_mail_outbox_pending (status, available_at),
    INDEX idx_mail_outbox_finished (status, finished_at),
    CONSTRAINT ck_mail_outbox_status CHECK (status IN ('pending', 'sent', 'skipped', 'dropped', 'failed'))
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;

CREATE TABLE mail_state (
    name VARCHAR(32) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    at DATETIME(3) NOT NULL,
    PRIMARY KEY (name)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;

INSERT INTO mail_state (name, at) VALUES ('projects_since', UTC_TIMESTAMP(3));
