-- M07 Phase 1: review_items + review_records
-- 依据 ERD V1.2 §5.4，ReviewPolicy / ReviewRescheduleHistory / ReviewShare 留待 Phase 2/3

CREATE TABLE review_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_content_id UUID REFERENCES project_contents(id) ON DELETE CASCADE,
    content_id UUID NOT NULL REFERENCES learning_contents(id) ON DELETE CASCADE,
    scope_type VARCHAR(30) NOT NULL,
    review_type VARCHAR(30) NOT NULL,
    status VARCHAR(20) NOT NULL DEFAULT 'active',
    next_review_at TIMESTAMPTZ,
    interval_seconds BIGINT NOT NULL DEFAULT 0 CHECK (interval_seconds >= 0),
    ease_factor NUMERIC(6,3),
    algorithm_version VARCHAR(40) NOT NULL,
    auto_review_enabled BOOLEAN NOT NULL DEFAULT TRUE,
    repetition_count INTEGER NOT NULL DEFAULT 0 CHECK (repetition_count >= 0),
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    -- scope_type=project_content → project_content_id 非空；personal_content → 为空
    CONSTRAINT ck_review_items_scope CHECK (
        (scope_type = 'project_content' AND project_content_id IS NOT NULL)
        OR (scope_type = 'personal_content' AND project_content_id IS NULL)
    ),
    CONSTRAINT ck_review_items_status CHECK (
        status IN ('active', 'paused', 'completed', 'disabled')
    ),
    CONSTRAINT ck_review_items_type CHECK (
        review_type IN ('spaced_repetition', 'wrong_question', 'manual')
    ),
    CONSTRAINT ck_review_items_scope_type CHECK (
        scope_type IN ('project_content', 'personal_content')
    ),
    CONSTRAINT ck_review_items_algorithm CHECK (
        btrim(algorithm_version) <> '' AND length(algorithm_version) <= 40
    )
);

-- 每个 scope+content+review_type 只允许一个有效项（active/paused）
CREATE UNIQUE INDEX ux_review_items_active
    ON review_items (owner_id, scope_type, COALESCE(project_content_id, '00000000-0000-0000-0000-000000000000'::uuid), content_id, review_type)
    WHERE status IN ('active', 'paused');

-- 到期复习队列查询
CREATE INDEX ix_review_items_due
    ON review_items (owner_id, status, next_review_at);

CREATE TABLE review_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    review_item_id UUID NOT NULL REFERENCES review_items(id) ON DELETE CASCADE,
    learning_session_id UUID REFERENCES learning_sessions(id) ON DELETE SET NULL,
    reviewed_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    performance VARCHAR(20) NOT NULL,
    user_feedback TEXT,
    error_count INTEGER CHECK (error_count >= 0),
    duration_minutes INTEGER CHECK (duration_minutes >= 0),
    resulting_level SMALLINT CHECK (resulting_level IS NULL OR (resulting_level >= 0 AND resulting_level <= 4)),
    scheduler_snapshot JSONB NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT ck_review_records_performance CHECK (
        performance IN ('again', 'hard', 'good', 'easy')
    ),
    CONSTRAINT ck_review_records_feedback CHECK (
        user_feedback IS NULL OR btrim(user_feedback) <> ''
    )
);

-- 复习历史查询
CREATE INDEX ix_review_records_item
    ON review_records (review_item_id, reviewed_at DESC);
