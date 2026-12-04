-- 阶段计划时间 / 阶段完成条件草案 / 里程碑目标归属 / 目标内容关联
--
-- 说明：
-- 1. stages.completion_rule 已在 0004 建表时存在，本次只在 API 暴露，不新增列。
-- 2. 目标内容关联使用 learning_contents（全局内容），不复制内容本体。

ALTER TABLE stages ADD COLUMN planned_start_at TIMESTAMPTZ;
ALTER TABLE stages ADD COLUMN planned_end_at TIMESTAMPTZ;
ALTER TABLE stages ADD COLUMN planned_duration_minutes INTEGER;

ALTER TABLE stages
    ADD CONSTRAINT ck_stages_planned_duration
        CHECK (planned_duration_minutes IS NULL OR planned_duration_minutes >= 0);

ALTER TABLE stages
    ADD CONSTRAINT ck_stages_planned_range
        CHECK (planned_start_at IS NULL OR planned_end_at IS NULL OR planned_end_at >= planned_start_at);

ALTER TABLE milestones ADD COLUMN goal_id UUID;

ALTER TABLE milestones
    ADD CONSTRAINT fk_milestones_goal
        FOREIGN KEY (goal_id) REFERENCES project_goals (id) ON DELETE SET NULL;

CREATE INDEX idx_milestones_goal
    ON milestones (goal_id) WHERE goal_id IS NOT NULL;

CREATE TABLE goal_contents
(
    goal_id    UUID        NOT NULL,
    content_id UUID        NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now(),

    PRIMARY KEY (goal_id, content_id),
    CONSTRAINT fk_goal_contents_goal
        FOREIGN KEY (goal_id) REFERENCES project_goals (id) ON DELETE CASCADE,
    CONSTRAINT fk_goal_contents_content
        FOREIGN KEY (content_id) REFERENCES learning_contents (id) ON DELETE CASCADE
);

CREATE INDEX idx_goal_contents_content
    ON goal_contents (content_id);