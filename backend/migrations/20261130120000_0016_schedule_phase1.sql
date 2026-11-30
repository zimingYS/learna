-- M04 调度 Phase 1：每日学习目标 + 计划活动
--
-- 依据 ERD V1.2 §5.5；ADR-017（D-79 ~ D-86）。
-- 说明：M04 文档曾误称 Migration 0004 已建这两张表，实际未建；本迁移补齐。
-- scheduled_activities.proposal_id 故意不建：change_proposals 属 M12 且尚无迁移，
-- 待 M12 落地时再加列与外键（不建空列）。

CREATE TABLE daily_learning_goals
(
    id             UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id       UUID        NOT NULL,
    goal_date      DATE        NOT NULL,
    target_minutes INTEGER     NOT NULL,
    note           TEXT,
    created_at     TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at     TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_daily_learning_goals_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_daily_learning_goals_target
        CHECK (target_minutes >= 0),
    CONSTRAINT uq_daily_learning_goals_owner_date
        UNIQUE (owner_id, goal_date)
);

CREATE TABLE scheduled_activities
(
    id              UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id        UUID        NOT NULL,
    scheduled_date  DATE        NOT NULL,
    starts_at       TIMESTAMPTZ,
    ends_at         TIMESTAMPTZ,
    planned_minutes INTEGER     NOT NULL,
    activity_type   VARCHAR(30) NOT NULL,
    task_id         UUID,
    review_item_id  UUID,
    content_id      UUID,
    status          VARCHAR(20) NOT NULL DEFAULT 'scheduled',
    source          VARCHAR(20) NOT NULL DEFAULT 'user',

    CONSTRAINT fk_scheduled_activities_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_scheduled_activities_task
        FOREIGN KEY (task_id) REFERENCES learning_tasks (id) ON DELETE SET NULL,
    CONSTRAINT fk_scheduled_activities_review
        FOREIGN KEY (review_item_id) REFERENCES review_items (id) ON DELETE SET NULL,
    CONSTRAINT fk_scheduled_activities_content
        FOREIGN KEY (content_id) REFERENCES learning_contents (id) ON DELETE SET NULL,
    CONSTRAINT ck_scheduled_activities_minutes
        CHECK (planned_minutes >= 0),
    CONSTRAINT ck_scheduled_activities_type
        CHECK (activity_type IN ('task', 'review', 'free_learning')),
    CONSTRAINT ck_scheduled_activities_status
        CHECK (status IN ('proposed', 'scheduled', 'completed', 'skipped', 'cancelled')),
    CONSTRAINT ck_scheduled_activities_source
        CHECK (source IN ('user', 'ai')),
    CONSTRAINT ck_scheduled_activities_interval
        CHECK (starts_at IS NULL OR ends_at IS NULL OR ends_at >= starts_at)
);

CREATE INDEX idx_scheduled_activities_owner_date
    ON scheduled_activities (owner_id, scheduled_date, starts_at);
CREATE INDEX idx_scheduled_activities_owner_status
    ON scheduled_activities (owner_id, status, scheduled_date);
