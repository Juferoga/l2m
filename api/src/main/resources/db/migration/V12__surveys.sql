CREATE TABLE survey_response (
    id BIGINT NOT NULL AUTO_INCREMENT,
    survey_key VARCHAR(16) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    version SMALLINT NOT NULL,
    score TINYINT NOT NULL,
    comment VARCHAR(500) CHARACTER SET utf8mb4 COLLATE utf8mb4_0900_ai_ci NULL,
    source_language VARCHAR(32) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    target_language VARCHAR(32) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    kind VARCHAR(8) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    cached BOOLEAN NOT NULL,
    duration_bucket VARCHAR(8) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    engine_version VARCHAR(32) CHARACTER SET ascii COLLATE ascii_bin NULL,
    created_on DATE NOT NULL,
    PRIMARY KEY (id),
    INDEX idx_survey_response_created (survey_key, version, created_on)
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;
