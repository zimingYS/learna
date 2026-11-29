-- M06 掌握度评价（第二阶段）：建议生命周期 + 证据充分程度 + 拒绝记录
--
-- 沿用一阶段的消费标记模型（ADR-011 D5）：建议行 = `confirmed_at IS NULL AND rejected_at IS NULL`，
-- 不建 `mastery_suggestions` 新表——同一件事两张表只会漂移。拒绝只打标记不动等级列，
-- 与 `confirmed_at` 同构：「只追加」指等级字段永不修改，消费标记是状态机不是历史篡改。
--
-- `recognized_level` 由 NOT NULL 改为可空（ADR-011 D5）：建议行可能产生于「尚无任何认定」时，
-- 此时「当时认定快照」为 NULL。写假值就是伪造。

ALTER TABLE mastery_assessments
    ALTER COLUMN recognized_level DROP NOT NULL;

ALTER TABLE mastery_assessments
    ADD COLUMN rejected_at       TIMESTAMPTZ,
    ADD COLUMN reject_reason     TEXT,
    ADD COLUMN evidence_adequacy VARCHAR(20),
    ADD COLUMN evidence_summary  TEXT;

-- 一条评价要么确认、要么拒绝、要么待决，不能同时占两个终态
ALTER TABLE mastery_assessments
    ADD CONSTRAINT ck_mastery_assessments_consumed_once
        CHECK (NOT (confirmed_at IS NOT NULL AND rejected_at IS NOT NULL));

-- 证据充分程度四级（ADR-011 D2）；自评行无证据分析恒 NULL
ALTER TABLE mastery_assessments
    ADD CONSTRAINT ck_mastery_assessments_adequacy
        CHECK (evidence_adequacy IS NULL
               OR evidence_adequacy IN ('insufficient', 'limited', 'fairly_sufficient', 'sufficient'));

-- 拒绝理由为空串时「有没有写理由」的信号失真（与 ck_mastery_assessments_reason 同理）；
-- 理由只在拒绝时出现，没有拒绝标记就不该有理由
ALTER TABLE mastery_assessments
    ADD CONSTRAINT ck_mastery_assessments_reject_reason
        CHECK (reject_reason IS NULL OR length(btrim(reject_reason)) > 0),
    ADD CONSTRAINT ck_mastery_assessments_reject_anchor
        CHECK (reject_reason IS NULL OR rejected_at IS NOT NULL);
