-- V0.3: privacy, AI memory/change review, reminders/vacations, reports and metric snapshots.

-- Account-level AI switches. A missing row means both are allowed.
CREATE TABLE account_ai_settings (
    user_id uuid PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    allow_internal_ai boolean NOT NULL DEFAULT TRUE,
    allow_external_ai boolean NOT NULL DEFAULT TRUE,
    updated_at timestamptz NOT NULL DEFAULT now()
);

-- Project privacy level; a missing row means P2.
CREATE TABLE project_privacy (
    project_id uuid PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    level text NOT NULL DEFAULT 'p2' CHECK (level IN ('p0', 'p1', 'p2')),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX project_privacy_user_idx ON project_privacy(user_id);

-- Explicit project-level P1 grants for AI purposes (internal/external).
CREATE TABLE privacy_grants (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    purpose text NOT NULL CHECK (purpose IN ('internal_ai', 'external_ai')),
    field_scope text NOT NULL DEFAULT 'all',
    granted_at timestamptz NOT NULL DEFAULT now(),
    revoked_at timestamptz
);
CREATE UNIQUE INDEX privacy_grants_active_uniq
    ON privacy_grants(project_id, user_id, purpose) WHERE revoked_at IS NULL;

CREATE TABLE ai_audit_log (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id uuid NULL REFERENCES projects(id) ON DELETE SET NULL,
    action text NOT NULL,
    object_type text NULL,
    object_id uuid NULL,
    actor text NOT NULL DEFAULT 'user',
    detail jsonb NOT NULL DEFAULT '{}',
    created_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ai_audit_log_user_created_idx ON ai_audit_log(user_id, created_at DESC);

-- Account-level chat sessions (project_id is now optional), summaries and memories.
ALTER TABLE ai_chat_sessions ALTER COLUMN project_id DROP NOT NULL;
CREATE INDEX ai_chat_sessions_user_idx ON ai_chat_sessions(user_id, updated_at DESC);

CREATE TABLE ai_chat_summaries (
    session_id uuid PRIMARY KEY REFERENCES ai_chat_sessions(id) ON DELETE CASCADE,
    summary text NOT NULL,
    covered_count integer NOT NULL DEFAULT 0,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE ai_memories (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id uuid NULL REFERENCES projects(id) ON DELETE CASCADE,
    content text NOT NULL CHECK (char_length(content) BETWEEN 1 AND 500),
    source_session_id uuid NULL REFERENCES ai_chat_sessions(id) ON DELETE SET NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);
CREATE INDEX ai_memories_user_idx ON ai_memories(user_id, updated_at DESC);

-- Structured AI change sets. C-class batches start pending; B-class preauth runs are applied.
CREATE TABLE ai_change_sets (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    session_id uuid NULL REFERENCES ai_chat_sessions(id) ON DELETE SET NULL,
    change_type text NOT NULL,
    risk_level text NOT NULL CHECK (risk_level IN ('A', 'B', 'C')),
    status text NOT NULL CHECK (status IN ('pending', 'applied', 'rejected', 'expired', 'failed', 'undone')),
    payload jsonb NOT NULL DEFAULT '[]',
    result jsonb NULL,
    error text NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    applied_at timestamptz NULL,
    rejected_at timestamptz NULL,
    undone_at timestamptz NULL,
    expires_at timestamptz NOT NULL
);
CREATE INDEX ai_change_sets_project_idx ON ai_change_sets(project_id, created_at DESC);
CREATE INDEX ai_change_sets_user_status_idx ON ai_change_sets(user_id, status);

-- B-class low-risk preauthorization switches.
CREATE TABLE ai_preauthorizations (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    action_type text NOT NULL CHECK (action_type IN ('b1_planning', 'b2_tagging', 'b3_goal_progress')),
    enabled boolean NOT NULL DEFAULT FALSE,
    config jsonb NOT NULL DEFAULT '{}',
    last_run_at timestamptz NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (user_id, project_id, action_type)
);

-- In-app reminder settings, vacations and notifications.
CREATE TABLE reminder_settings (
    user_id uuid PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    daily_brief_enabled boolean NOT NULL DEFAULT TRUE,
    daily_brief_time text NOT NULL DEFAULT '08:00'
        CHECK (daily_brief_time ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'),
    task_reminders_enabled boolean NOT NULL DEFAULT FALSE,
    task_reminder_lead_minutes integer NOT NULL DEFAULT 10 CHECK (task_reminder_lead_minutes BETWEEN 0 AND 1440),
    deadline_t24 boolean NOT NULL DEFAULT TRUE,
    deadline_t2 boolean NOT NULL DEFAULT TRUE,
    quiet_start text NOT NULL DEFAULT '22:00'
        CHECK (quiet_start ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'),
    quiet_end text NOT NULL DEFAULT '08:00'
        CHECK (quiet_end ~ '^([01][0-9]|2[0-3]):[0-5][0-9]$'),
    hard_deadline_during_quiet boolean NOT NULL DEFAULT FALSE,
    hard_deadline_during_vacation boolean NOT NULL DEFAULT FALSE,
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE vacations (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    start_date date NOT NULL,
    end_date date NULL,
    note text NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CHECK (end_date IS NULL OR end_date >= start_date)
);
CREATE INDEX vacations_user_start_idx ON vacations(user_id, start_date);

CREATE TABLE notifications (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id uuid NULL REFERENCES projects(id) ON DELETE SET NULL,
    kind text NOT NULL,
    title text NOT NULL,
    body text NOT NULL,
    related_type text NULL,
    related_id uuid NULL,
    dedupe_key text NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    read_at timestamptz NULL,
    dismissed_at timestamptz NULL
);
CREATE UNIQUE INDEX notifications_dedupe_uniq ON notifications(user_id, dedupe_key)
    WHERE dedupe_key IS NOT NULL;
CREATE INDEX notifications_user_created_idx ON notifications(user_id, created_at DESC);

-- Reports and per-project weekly report switch.
CREATE TABLE project_report_settings (
    project_id uuid PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    weekly_enabled boolean NOT NULL DEFAULT FALSE,
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE analysis_reports (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    report_type text NOT NULL CHECK (report_type IN ('weekly', 'monthly', 'stage', 'project')),
    stage_id uuid NULL REFERENCES stages(id) ON DELETE SET NULL,
    period_start date NOT NULL,
    period_end date NOT NULL,
    title text NOT NULL,
    content_md text NOT NULL,
    citations jsonb NOT NULL DEFAULT '[]',
    risks jsonb NOT NULL DEFAULT '[]',
    ai_generated boolean NOT NULL DEFAULT FALSE,
    model text NULL,
    kb_document_id uuid NULL REFERENCES kb_documents(id) ON DELETE SET NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CHECK (period_end >= period_start)
);
CREATE UNIQUE INDEX analysis_reports_period_uniq ON analysis_reports
    (project_id, report_type, period_start, period_end,
     COALESCE(stage_id, '00000000-0000-0000-0000-000000000000'::uuid));

-- Daily metric snapshots.
CREATE TABLE metric_snapshots (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    snapshot_date date NOT NULL,
    data jsonb NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    UNIQUE (user_id, snapshot_date)
);

-- Track AI-originated plan items so B-class runs can be undone within 30 days.
ALTER TABLE plan_items ADD COLUMN source text NOT NULL DEFAULT 'manual'
    CHECK (source IN ('manual', 'ai_change', 'ai_preauth'));
ALTER TABLE plan_items ADD COLUMN source_ref uuid NULL;
CREATE INDEX plan_items_source_ref_idx ON plan_items(source_ref);
