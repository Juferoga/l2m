ALTER TABLE migration_job
    ADD COLUMN display_mode VARCHAR(8) CHARACTER SET ascii COLLATE ascii_bin NOT NULL DEFAULT 'logger';

ALTER TABLE project_job
    ADD COLUMN display_mode VARCHAR(8) CHARACTER SET ascii COLLATE ascii_bin NOT NULL DEFAULT 'logger';
