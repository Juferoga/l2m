ALTER TABLE migration_job
    ADD COLUMN retain BOOLEAN NOT NULL DEFAULT TRUE,
    ADD INDEX idx_migration_job_status_finished (status, finished_at);

ALTER TABLE project_job
    ADD COLUMN retain BOOLEAN NOT NULL DEFAULT TRUE,
    ADD INDEX idx_project_job_status_finished (status, finished_at);

ALTER TABLE idempotency_key
    ADD INDEX idx_idempotency_job (job_id);
