-- 项目初始化进度：服务端持久化，刷新/换设备后可恢复
CREATE TABLE project_setup_progress
(
    project_id      UUID PRIMARY KEY,
    current_step    VARCHAR(30) NOT NULL DEFAULT 'outcome',
    completed_steps JSONB       NOT NULL DEFAULT '[]'::jsonb,
    skipped_steps   JSONB       NOT NULL DEFAULT '[]'::jsonb,
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_project_setup_progress_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE CASCADE,
    CONSTRAINT ck_project_setup_progress_step
        CHECK (current_step IN ('outcome', 'planning', 'stage-goals', 'tasks', 'first-schedule', 'completed'))
);
