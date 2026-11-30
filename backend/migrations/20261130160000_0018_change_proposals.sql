-- M12 Phase 1：AI 提案
--
-- 依据 ERD V1.2 §5.5；ADR-020（D-101 ~ D-110）。
-- 说明：Phase 1 只产生 schedule_change / roadmap_change 两类提案；
-- expired 状态保留在 CHECK 中（ERD 五值），但代码不写入，过期只由 created_at + 7d 计算。
-- scheduled_activities.proposal_id 为 ADR-017 预留列，本次补齐。

CREATE TABLE change_proposals
(
    id              UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id        UUID        NOT NULL,
    proposal_type   VARCHAR(40) NOT NULL,
    target_type     VARCHAR(40) NOT NULL,
    target_id       UUID,
    payload         JSONB       NOT NULL,
    reason          TEXT        NOT NULL,
    status          VARCHAR(20) NOT NULL DEFAULT 'pending',
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    reviewed_at     TIMESTAMPTZ,
    applied_at      TIMESTAMPTZ,

    CONSTRAINT fk_change_proposals_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_change_proposals_type
        CHECK (proposal_type IN
               ('content_create', 'roadmap_change', 'schedule_change', 'mastery_change')),
    CONSTRAINT ck_change_proposals_status
        CHECK (status IN ('pending', 'accepted', 'rejected', 'expired', 'applied')),
    CONSTRAINT ck_change_proposals_reason
        CHECK (length(btrim(reason)) BETWEEN 1 AND 500),
    CONSTRAINT ck_change_proposals_target_type
        CHECK (target_type IN
               ('scheduled_activity', 'learning_task', 'learning_content',
                'project_content', 'roadmap', 'stage'))
);

CREATE INDEX idx_change_proposals_owner_status_created
    ON change_proposals (owner_id, status, created_at DESC);

ALTER TABLE scheduled_activities
    ADD COLUMN proposal_id UUID;

ALTER TABLE scheduled_activities
    ADD CONSTRAINT fk_scheduled_activities_proposal
        FOREIGN KEY (proposal_id) REFERENCES change_proposals (id) ON DELETE SET NULL;
