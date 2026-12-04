-- 项目最终成果、投入保障与阶段目标归属
-- ProjectOutcome 作为 Project 的 1:1 值对象落在 learning_projects 上；
-- StageGoal 通过 project_goals.stage_id 归属单一阶段；保留 goal_stages 作为历史兼容。

ALTER TABLE learning_projects
    ADD COLUMN outcome_title       VARCHAR(300),
    ADD COLUMN outcome_description TEXT,
    ADD COLUMN outcome_target_at   TIMESTAMPTZ,
    ADD COLUMN weekly_min_minutes  INTEGER NOT NULL DEFAULT 0;

ALTER TABLE learning_projects
    ADD CONSTRAINT ck_learning_projects_weekly_min
        CHECK (weekly_min_minutes BETWEEN 0 AND 10080);

ALTER TABLE project_goals
    ADD COLUMN stage_id UUID;

ALTER TABLE project_goals
    ADD CONSTRAINT fk_project_goals_stage
        FOREIGN KEY (stage_id) REFERENCES stages (id) ON DELETE SET NULL;

CREATE INDEX idx_project_goals_stage
    ON project_goals (stage_id);

-- 历史数据回填：优先取该目标最早关联的阶段
UPDATE project_goals g
SET stage_id = (
    SELECT gs.stage_id
    FROM goal_stages gs
    JOIN stages s ON s.id = gs.stage_id
    WHERE gs.goal_id = g.id
    ORDER BY s.sequence_no ASC, s.id ASC
    LIMIT 1
)
WHERE g.stage_id IS NULL;
