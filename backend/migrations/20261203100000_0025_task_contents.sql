-- 任务与项目学习内容关联（TaskContent）：规划意图，不产生学习事实
-- 依据：ADR-033 D-180 ~ D-184
-- 归属不落 owner_id，由 task / project_content 所属项目推导（D-181）

CREATE TABLE task_contents
(
    task_id            UUID        NOT NULL,
    project_content_id UUID        NOT NULL,
    relation_type      VARCHAR(20) NOT NULL DEFAULT 'required',
    sequence_no        SMALLINT    NOT NULL DEFAULT 1,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),

    -- 同一任务与同一项目内容的关联只存一行
    CONSTRAINT pk_task_contents PRIMARY KEY (task_id, project_content_id),
    CONSTRAINT fk_task_contents_task
        FOREIGN KEY (task_id) REFERENCES learning_tasks (id) ON DELETE CASCADE,
    CONSTRAINT fk_task_contents_project_content
        FOREIGN KEY (project_content_id) REFERENCES project_contents (id) ON DELETE CASCADE,
    CONSTRAINT ck_task_contents_relation_type
        CHECK (relation_type IN ('required', 'supporting', 'practice')),
    -- 仅用于任务内显示顺序，不承担依赖语义（D-181）
    CONSTRAINT ck_task_contents_sequence_no
        CHECK (sequence_no BETWEEN 1 AND 100)
);

-- 反向查询：「这份项目内容被哪些任务覆盖」
CREATE INDEX idx_task_contents_project_content
    ON task_contents (project_content_id);
