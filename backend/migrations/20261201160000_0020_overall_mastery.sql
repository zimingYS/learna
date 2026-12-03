-- M06 Phase 3：个人总体掌握（跨项目聚合）
--
-- 依据 ERD V1.2 §5.4；ADR-022（D-119 ~ D-124）。
-- overall_mastery_assessments = 只追加的评估历史；
-- overall_mastery = 当前快照，由重算端点在同一事务内 UPSERT。

CREATE TABLE overall_mastery_assessments
(
    id                 UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id           UUID        NOT NULL,
    content_id         UUID        NOT NULL,
    system_level       SMALLINT    NOT NULL,
    confidence         NUMERIC(4, 3) NOT NULL,
    assessment_method  VARCHAR(80) NOT NULL,
    evidence_cutoff_at TIMESTAMPTZ NOT NULL,
    explanation        TEXT,
    evaluated_at       TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_overall_mastery_assessments_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_overall_mastery_assessments_content
        FOREIGN KEY (content_id) REFERENCES learning_contents (id) ON DELETE CASCADE,
    CONSTRAINT ck_overall_mastery_assessments_level
        CHECK (system_level BETWEEN 0 AND 4),
    CONSTRAINT ck_overall_mastery_assessments_confidence
        CHECK (confidence >= 0 AND confidence <= 1)
);

CREATE INDEX idx_overall_mastery_assessments_content
    ON overall_mastery_assessments (owner_id, content_id, evaluated_at DESC, id DESC);

CREATE TABLE overall_mastery
(
    owner_id             UUID        NOT NULL,
    content_id           UUID        NOT NULL,
    latest_assessment_id UUID        NOT NULL,
    current_level        SMALLINT    NOT NULL,
    confidence           NUMERIC(4, 3) NOT NULL,
    evaluated_at         TIMESTAMPTZ NOT NULL,

    PRIMARY KEY (owner_id, content_id),
    CONSTRAINT fk_overall_mastery_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_overall_mastery_content
        FOREIGN KEY (content_id) REFERENCES learning_contents (id) ON DELETE CASCADE,
    CONSTRAINT fk_overall_mastery_latest_assessment
        FOREIGN KEY (latest_assessment_id) REFERENCES overall_mastery_assessments (id) ON DELETE CASCADE,
    CONSTRAINT ck_overall_mastery_level
        CHECK (current_level BETWEEN 0 AND 4),
    CONSTRAINT ck_overall_mastery_confidence
        CHECK (confidence >= 0 AND confidence <= 1)
);
