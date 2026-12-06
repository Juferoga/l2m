ALTER TABLE migration_job
    ADD COLUMN owner VARCHAR(100) NOT NULL DEFAULT 'anonymous',
    ADD INDEX idx_migration_job_owner_created (owner, created_at),
    ADD INDEX idx_migration_job_owner_status_created (owner, status, created_at);

ALTER TABLE project_job
    ADD COLUMN owner VARCHAR(100) NOT NULL DEFAULT 'anonymous',
    ADD INDEX idx_project_job_owner_created (owner, created_at),
    ADD INDEX idx_project_job_owner_status_created (owner, status, created_at);
