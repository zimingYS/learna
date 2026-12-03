-- M02 Phase 2：项目调度配置与业务事件
--
-- 依据 ERD V1.2 §5.6；ADR-021（D-111 ~ D-118）。
-- 三张表都按 owner_id 做用户隔离；project_events 随项目级联删除，
-- 审计事件表仍未设计（ERD §12 第 12 项），不得用本表替代。

CREATE TABLE project_priority_overrides
(
    id              UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id        UUID        NOT NULL,
    project_id      UUID        NOT NULL,
    marker_type     VARCHAR(30) NOT NULL,
    effective_from  TIMESTAMPTZ NOT NULL,
    effective_until TIMESTAMPTZ,
    status          VARCHAR(20) NOT NULL DEFAULT 'active',
    note            TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_project_priority_overrides_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_project_priority_overrides_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE CASCADE,
    CONSTRAINT ck_project_priority_overrides_marker
        CHECK (marker_type IN ('this_week_focus', 'sprint', 'minimum_commitment',
                               'reduced_commitment', 'paused_commitment')),
    CONSTRAINT ck_project_priority_overrides_status
        CHECK (status IN ('active', 'expired', 'cancelled')),
    CONSTRAINT ck_project_priority_overrides_window
        CHECK (effective_until IS NULL OR effective_until > effective_from)
);

-- 同一项目同一类型同时只允许一条 active；不同 marker_type 可并存。
CREATE UNIQUE INDEX uq_project_priority_overrides_active
    ON project_priority_overrides (project_id, marker_type)
    WHERE status = 'active';

CREATE INDEX idx_project_priority_overrides_project
    ON project_priority_overrides (owner_id, project_id, status, effective_from DESC);

CREATE TABLE project_commitment_rules
(
    id              UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id        UUID        NOT NULL,
    project_id      UUID        NOT NULL,
    period_type     VARCHAR(20) NOT NULL,
    metric_type     VARCHAR(20) NOT NULL,
    target_value    INTEGER     NOT NULL,
    effective_from  DATE        NOT NULL,
    effective_until DATE,
    enabled         BOOLEAN     NOT NULL DEFAULT true,
    note            TEXT,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_project_commitment_rules_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_project_commitment_rules_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE CASCADE,
    CONSTRAINT ck_project_commitment_rules_period
        CHECK (period_type IN ('daily', 'weekly', 'monthly')),
    CONSTRAINT ck_project_commitment_rules_metric
        CHECK (metric_type IN ('learning_days', 'learning_minutes')),
    CONSTRAINT ck_project_commitment_rules_target
        CHECK (target_value > 0),
    CONSTRAINT ck_project_commitment_rules_window
        CHECK (effective_until IS NULL OR effective_until >= effective_from),
    -- learning_days 不得超过周期自然上界；learning_minutes 不设上界。
    CONSTRAINT ck_project_commitment_rules_days_bound
        CHECK (
            metric_type <> 'learning_days'
            OR (period_type = 'daily' AND target_value <= 1)
            OR (period_type = 'weekly' AND target_value <= 7)
            OR (period_type = 'monthly' AND target_value <= 31)
        )
);

CREATE INDEX idx_project_commitment_rules_project
    ON project_commitment_rules (owner_id, project_id, enabled, effective_from DESC);

CREATE TABLE project_events
(
    id          UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id    UUID        NOT NULL,
    project_id  UUID        NOT NULL,
    event_type  VARCHAR(40) NOT NULL,
    from_value  JSONB,
    to_value    JSONB,
    reason      TEXT,
    actor       VARCHAR(20) NOT NULL DEFAULT 'user',
    occurred_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_project_events_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_project_events_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE CASCADE,
    CONSTRAINT ck_project_events_type
        CHECK (event_type IN ('created', 'status_changed', 'importance_changed',
                              'deadline_changed', 'module_toggled',
                              'priority_override_changed', 'commitment_rule_changed',
                              'archived', 'reopened', 'deleted')),
    CONSTRAINT ck_project_events_actor
        CHECK (actor IN ('user', 'system', 'ai'))
);

CREATE INDEX idx_project_events_project
    ON project_events (project_id, occurred_at DESC, id DESC);

CREATE INDEX idx_project_events_owner
    ON project_events (owner_id, occurred_at DESC, id DESC);
