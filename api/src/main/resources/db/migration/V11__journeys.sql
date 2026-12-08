ALTER TABLE app_user
    ADD COLUMN public_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NULL;

UPDATE app_user SET public_id = UUID() WHERE public_id IS NULL;

ALTER TABLE app_user
    ADD UNIQUE INDEX uq_app_user_public_id (public_id);

CREATE TABLE user_journey (
    email VARCHAR(100) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL,
    kind VARCHAR(16) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    journey_key VARCHAR(32) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    version SMALLINT NOT NULL,
    status VARCHAR(16) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    step_reached SMALLINT NOT NULL DEFAULT 0,
    started_at DATETIME(3) NOT NULL,
    updated_at DATETIME(3) NOT NULL,
    finished_at DATETIME(3) NULL,
    PRIMARY KEY (email, kind, journey_key),
    INDEX idx_user_journey_status (kind, journey_key, version, status)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;

CREATE TABLE journey_event (
    id BIGINT NOT NULL AUTO_INCREMENT,
    kind VARCHAR(16) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    journey_key VARCHAR(32) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    version SMALLINT NOT NULL,
    step SMALLINT NOT NULL,
    action VARCHAR(16) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    role VARCHAR(16) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    created_at DATETIME(3) NOT NULL,
    PRIMARY KEY (id),
    INDEX idx_journey_event_funnel (kind, journey_key, version, action, step),
    INDEX idx_journey_event_created (created_at)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;

CREATE TABLE email_reveal (
    id BIGINT NOT NULL AUTO_INCREMENT,
    actor VARCHAR(100) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL,
    target_public_id CHAR(36) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    revealed_at DATETIME(3) NOT NULL,
    PRIMARY KEY (id),
    INDEX idx_email_reveal_target (target_public_id, revealed_at),
    INDEX idx_email_reveal_at (revealed_at)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;
