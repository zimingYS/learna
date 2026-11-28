-- M06 掌握度评价（第一阶段）：项目级评价历史 + 证据关联
--
-- 阶段一只落「自评 → 认定 → 历史 → 项目内容状态联动」这一条链路。
-- 系统评价（L0–L4 阈值未定，PRD §18 第 7 项）与个人总体掌握
-- （overall_mastery_assessments / overall_mastery 算法未定，ERD §12 第 6 项）
-- 刻意**不建表**：算法未定时建出来只会是空表，反而让人误以为功能已具备（M06 §10）。

-- 「未设置目标掌握等级」需要独立表示：0 是合法的 L0 目标，不能拿它当哨兵值。
-- M03 之前把「用户没填」与「用户填 0」压成同一个值，两者已不可区分；
-- 而 target=L0 语义上等于「不要求掌握」，与「未设目标」的唯一行为差异就是会不会自动达标。
-- 统一按「未设目标」处理更安全：宁可让用户显式确认达标，也不误判达成（M06 §6）。
ALTER TABLE project_contents
    ALTER COLUMN target_mastery_level DROP DEFAULT;
ALTER TABLE project_contents
    ALTER COLUMN target_mastery_level DROP NOT NULL;
UPDATE project_contents SET target_mastery_level = NULL WHERE target_mastery_level = 0;

CREATE TABLE mastery_assessments
(
    id                  UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    -- 冗余于 project_contents → learning_projects.owner_id，但列表与全部查询都要按 owner 过滤，
    -- 存一份可避免每次三表 JOIN；一致性由服务层写入时保证（不从客户端取）
    owner_id            UUID         NOT NULL,
    project_content_id  UUID         NOT NULL,
    system_level        SMALLINT,
    self_level          SMALLINT,
    recognized_level    SMALLINT     NOT NULL,
    confidence          NUMERIC(4, 3),
    disagreement_status VARCHAR(20),
    assessment_reason   TEXT,
    assessment_method   VARCHAR(80)  NOT NULL,
    assessed_at         TIMESTAMPTZ  NOT NULL DEFAULT now(),
    confirmed_at        TIMESTAMPTZ,

    CONSTRAINT fk_mastery_assessments_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    -- 评价依附于「某项目中的某内容」这个上下文；上下文消失，评价失去指向物
    CONSTRAINT fk_mastery_assessments_project_content
        FOREIGN KEY (project_content_id) REFERENCES project_contents (id) ON DELETE CASCADE,
    CONSTRAINT ck_mastery_assessments_system_level
        CHECK (system_level IS NULL OR system_level BETWEEN 0 AND 4),
    CONSTRAINT ck_mastery_assessments_self_level
        CHECK (self_level IS NULL OR self_level BETWEEN 0 AND 4),
    CONSTRAINT ck_mastery_assessments_recognized_level
        CHECK (recognized_level BETWEEN 0 AND 4),
    CONSTRAINT ck_mastery_assessments_confidence
        CHECK (confidence IS NULL OR (confidence >= 0 AND confidence <= 1)),
    CONSTRAINT ck_mastery_assessments_disagreement
        CHECK (disagreement_status IS NULL OR disagreement_status IN ('none', 'mild', 'significant')),
    -- 两侧都有等级才谈得上「分歧」。NULL 表示未比较，与 'none'（比较过且一致）是两件事，
    -- 混成一个值就等于伪造一致性（PRD §7.2）
    CONSTRAINT ck_mastery_assessments_disagreement_comparable
        CHECK (disagreement_status IS NULL OR (self_level IS NOT NULL AND system_level IS NOT NULL)),
    CONSTRAINT ck_mastery_assessments_method
        CHECK (length(btrim(assessment_method)) BETWEEN 1 AND 80),
    CONSTRAINT ck_mastery_assessments_reason
        CHECK (assessment_reason IS NULL OR length(btrim(assessment_reason)) > 0)
);

-- 历史读路径固定为「某关联的评价，按时间倒序」（含取当前认定 LIMIT 1）
CREATE INDEX idx_mastery_assessments_history
    ON mastery_assessments (project_content_id, assessed_at DESC, id DESC);
CREATE INDEX idx_mastery_assessments_owner
    ON mastery_assessments (owner_id, assessed_at DESC, id DESC);

CREATE TABLE mastery_assessment_evidence
(
    assessment_id UUID NOT NULL,
    evidence_id   UUID NOT NULL,

    PRIMARY KEY (assessment_id, evidence_id),
    CONSTRAINT fk_mastery_assessment_evidence_assessment
        FOREIGN KEY (assessment_id) REFERENCES mastery_assessments (id) ON DELETE CASCADE,
    -- 证据本体被删（M05 是物理删）后关联随之消失，不留悬空引用
    CONSTRAINT fk_mastery_assessment_evidence_evidence
        FOREIGN KEY (evidence_id) REFERENCES learning_evidence (id) ON DELETE CASCADE
);

CREATE INDEX idx_mastery_assessment_evidence_evidence
    ON mastery_assessment_evidence (evidence_id);
