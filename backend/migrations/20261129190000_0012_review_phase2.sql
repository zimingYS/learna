-- M07 Phase 2: review_policies + review_reschedule_histories
-- 依据 ERD V1.2 §5.4

CREATE TABLE review_policies (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    scope_type VARCHAR(20) NOT NULL,
    project_id UUID REFERENCES learning_projects(id) ON DELETE CASCADE,
    content_id UUID REFERENCES learning_contents(id) ON DELETE CASCADE,
    content_type VARCHAR(30),
    enabled BOOLEAN NOT NULL DEFAULT TRUE,
    algorithm_type VARCHAR(40) NOT NULL DEFAULT 'sm2-lite-v1',
    policy_config JSONB NOT NULL DEFAULT '{}',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    -- 作用域一致性
    CONSTRAINT ck_review_policies_scope CHECK (
        (scope_type = 'global' AND project_id IS NULL AND content_id IS NULL)
        OR (scope_type = 'project' AND project_id IS NOT NULL AND content_id IS NULL)
        OR (scope_type = 'content' AND content_id IS NOT NULL AND project_id IS NULL)
    ),
    CONSTRAINT ck_review_policies_scope_type CHECK (
        scope_type IN ('global', 'project', 'content')
    )
);

-- 同一作用域只允许一条策略
CREATE UNIQUE INDEX ux_review_policies_global
    ON review_policies (owner_id) WHERE scope_type = 'global';
CREATE UNIQUE INDEX ux_review_policies_project
    ON review_policies (owner_id, project_id) WHERE scope_type = 'project';
CREATE UNIQUE INDEX ux_review_policies_content
    ON review_policies (owner_id, content_id) WHERE scope_type = 'content';

-- 策略解析查询
CREATE INDEX ix_review_policies_owner
    ON review_policies (owner_id, scope_type);

CREATE TABLE review_reschedule_histories (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    review_item_id UUID NOT NULL REFERENCES review_items(id) ON DELETE CASCADE,
    original_next_review_at TIMESTAMPTZ NOT NULL,
    suggested_next_review_at TIMESTAMPTZ,
    confirmed_next_review_at TIMESTAMPTZ,
    postpone_reason TEXT,
    operation_source VARCHAR(20) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT ck_review_reschedule_source CHECK (
        operation_source IN ('user', 'ai', 'system')
    ),
    CONSTRAINT ck_review_reschedule_reason CHECK (
        postpone_reason IS NULL OR btrim(postpone_reason) <> ''
    )
);

-- 单条队列的延期历史
CREATE INDEX ix_review_reschedule_item
    ON review_reschedule_histories (review_item_id, created_at DESC);
