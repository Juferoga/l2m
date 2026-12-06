CREATE TABLE app_user (
    email VARCHAR(100) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NOT NULL,
    display_name VARCHAR(100) NULL,
    role VARCHAR(16) CHARACTER SET ascii COLLATE ascii_bin NOT NULL,
    created_at DATETIME(3) NOT NULL,
    last_seen_at DATETIME(3) NULL,
    updated_at DATETIME(3) NOT NULL,
    updated_by VARCHAR(100) CHARACTER SET utf8mb4 COLLATE utf8mb4_bin NULL,
    PRIMARY KEY (email),
    INDEX idx_app_user_role (role),
    INDEX idx_app_user_created (created_at),
    CONSTRAINT ck_app_user_role CHECK (role IN ('admin', 'migrador', 'auditor')),
    CONSTRAINT ck_app_user_email_lower CHECK (email = LOWER(email))
) ENGINE = InnoDB DEFAULT CHARSET = utf8mb4 COLLATE = utf8mb4_0900_ai_ci;
