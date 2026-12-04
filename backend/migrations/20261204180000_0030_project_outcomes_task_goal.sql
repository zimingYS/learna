-- 项目最终成果（多成果）+ 任务→阶段目标关联
--
-- 背景：项目创建与初始化向导要求项目最终成果可多个；阶段目标必须归属唯一阶段；
-- 任务需要能直接关联到某个阶段目标。当前 learning_projects.outcome_* 仍作为
-- 「主成果」兼容字段保留，由 project_outcomes 的排序第一条同步。
--
-- 兼容策略：迁移存量 outcome_* 为第一条 project_outcomes 记录；此后由新接口维护。

CREATE TABLE project_outcomes
(
    id              UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    project_id      UUID         NOT NULL,
    title           VARCHAR(300) NOT NULL,
    description     TEXT,
    target_at       TIMESTAMPTZ,
    outcome_type    VARCHAR(30)  NOT NULL DEFAULT 'custom',
    metadata        JSONB,
    sort_order      INTEGER      NOT NULL DEFAULT 0,
    status          VARCHAR(20)  NOT NULL DEFAULT 'active',
    created_at      TIMESTAMPTZ  NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT fk_project_outcomes_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE CASCADE,
    CONSTRAINT ck_project_outcomes_title
        CHECK (length(btrim(title)) BETWEEN 1 AND 300),
    CONSTRAINT ck_project_outcomes_type
        CHECK (outcome_type IN ('admission', 'score', 'skill', 'certificate', 'custom')),
    CONSTRAINT ck_project_outcomes_status
        CHECK (status IN ('active', 'archived'))
);

CREATE INDEX idx_project_outcomes_project_sort
    ON project_outcomes (project_id, sort_order ASC, created_at ASC, id ASC);

INSERT INTO project_outcomes (project_id, title, description, target_at, outcome_type, sort_order)
SELECT id, btrim(outcome_title), outcome_description, outcome_target_at, 'custom', 0
FROM learning_projects
WHERE outcome_title IS NOT NULL AND btrim(outcome_title) <> '';

-- 任务 → 阶段目标：任务仍可独立存在，目标删除时仅解挂。
ALTER TABLE learning_tasks ADD COLUMN goal_id UUID;

ALTER TABLE learning_tasks
    ADD CONSTRAINT fk_learning_tasks_goal
        FOREIGN KEY (goal_id) REFERENCES project_goals (id) ON DELETE SET NULL;

CREATE INDEX idx_learning_tasks_project_goal
    ON learning_tasks (project_id, goal_id)
    WHERE deleted_at IS NULL;