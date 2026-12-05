-- 学习记录增强：阶段上下文 + 服务端计时会话（P0）
--
-- 计时器不依赖前端 setInterval：服务端保存 started_at / accumulated_seconds /
-- last_resumed_at / state，刷新或换设备后仍可恢复；暂停期间不计入有效时长。
-- 一个用户同时只能有一个活动计时会话（owner_id 唯一约束）。

ALTER TABLE learning_sessions
    ADD COLUMN stage_id UUID;

ALTER TABLE learning_sessions
    ADD CONSTRAINT fk_learning_sessions_stage
        FOREIGN KEY (stage_id) REFERENCES stages (id) ON DELETE SET NULL;

CREATE INDEX idx_learning_sessions_stage
    ON learning_sessions (stage_id)
    WHERE stage_id IS NOT NULL;

CREATE TABLE learning_session_timers
(
    id                 UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id           UUID        NOT NULL,
    title              VARCHAR(200),
    activity_type      VARCHAR(30) NOT NULL DEFAULT 'theory',
    primary_project_id UUID,
    stage_id           UUID,
    task_id            UUID,
    state              VARCHAR(20) NOT NULL DEFAULT 'running',
    started_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    accumulated_seconds INTEGER    NOT NULL DEFAULT 0,
    last_resumed_at    TIMESTAMPTZ,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT uq_learning_session_timers_owner UNIQUE (owner_id),
    CONSTRAINT fk_learning_session_timers_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_learning_session_timers_project
        FOREIGN KEY (primary_project_id) REFERENCES learning_projects (id) ON DELETE SET NULL,
    CONSTRAINT fk_learning_session_timers_stage
        FOREIGN KEY (stage_id) REFERENCES stages (id) ON DELETE SET NULL,
    CONSTRAINT fk_learning_session_timers_task
        FOREIGN KEY (task_id) REFERENCES learning_tasks (id) ON DELETE SET NULL,
    CONSTRAINT ck_learning_session_timers_activity
        CHECK (activity_type IN ('theory', 'practice', 'review', 'mixed', 'other')),
    CONSTRAINT ck_learning_session_timers_state
        CHECK (state IN ('running', 'paused')),
    CONSTRAINT ck_learning_session_timers_seconds
        CHECK (accumulated_seconds >= 0),
    CONSTRAINT ck_learning_session_timers_title
        CHECK (title IS NULL OR length(btrim(title)) BETWEEN 1 AND 200)
);

CREATE TABLE learning_session_timer_contents
(
    timer_id   UUID NOT NULL,
    content_id UUID NOT NULL,

    PRIMARY KEY (timer_id, content_id),
    CONSTRAINT fk_learning_session_timer_contents_timer
        FOREIGN KEY (timer_id) REFERENCES learning_session_timers (id) ON DELETE CASCADE,
    CONSTRAINT fk_learning_session_timer_contents_content
        FOREIGN KEY (content_id) REFERENCES learning_contents (id) ON DELETE CASCADE
);

CREATE INDEX idx_learning_session_timer_contents_content
    ON learning_session_timer_contents (content_id);