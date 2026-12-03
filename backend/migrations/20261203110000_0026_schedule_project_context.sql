-- P4-03 计划活动项目上下文 + 计划-学习关联
-- 依据：ADR-034 D-185 ~ D-186；ADR-035 D-191 ~ D-192
-- 可空列不回填历史：旧数据保持 NULL，展示为「未归属」；自由学习允许无项目。

ALTER TABLE scheduled_activities
    ADD COLUMN project_id UUID;

ALTER TABLE scheduled_activities
    ADD CONSTRAINT fk_scheduled_activities_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE SET NULL;

CREATE INDEX idx_scheduled_activities_owner_project_date
    ON scheduled_activities (owner_id, project_id, scheduled_date, starts_at);

-- 计划与学习记录多对多：计划可拆多次学习，一次学习可覆盖多个计划；链接不代表计划完成
CREATE TABLE scheduled_activity_sessions
(
    scheduled_activity_id UUID        NOT NULL,
    learning_session_id   UUID        NOT NULL,
    linked_at             TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT pk_scheduled_activity_sessions
        PRIMARY KEY (scheduled_activity_id, learning_session_id),
    CONSTRAINT fk_scheduled_activity_sessions_activity
        FOREIGN KEY (scheduled_activity_id) REFERENCES scheduled_activities (id) ON DELETE CASCADE,
    CONSTRAINT fk_scheduled_activity_sessions_session
        FOREIGN KEY (learning_session_id) REFERENCES learning_sessions (id) ON DELETE CASCADE
);

-- 反向查询：「这次学习关联了哪些计划」
CREATE INDEX idx_scheduled_activity_sessions_session
    ON scheduled_activity_sessions (learning_session_id);
