-- M07 Phase 3: review_shares
-- 依据 ERD V1.2 §5.4，默认只共享证据不改目标项目复习状态

CREATE TABLE review_shares (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    source_review_record_id UUID NOT NULL REFERENCES review_records(id) ON DELETE CASCADE,
    target_project_content_id UUID NOT NULL REFERENCES project_contents(id) ON DELETE CASCADE,
    share_type VARCHAR(30) NOT NULL DEFAULT 'evidence_only',
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    accepted_at TIMESTAMPTZ,

    CONSTRAINT ck_review_shares_type CHECK (
        share_type IN ('evidence_only', 'propose_schedule_update')
    )
);

-- 按目标查共享记录
CREATE INDEX ix_review_shares_target
    ON review_shares (target_project_content_id, created_at DESC);

-- 按来源查共享记录
CREATE INDEX ix_review_shares_source
    ON review_shares (source_review_record_id);
