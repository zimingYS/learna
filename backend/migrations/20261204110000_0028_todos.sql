-- M13 轻量待办清单
-- 与项目任务严格分离：无需项目/阶段/知识点/学习时长；project_id 可空且不参与项目进度。
-- 完成必须写 completed_at，不得用删除表示完成。

CREATE TABLE todos
(
    id           UUID         PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id     UUID         NOT NULL
        CONSTRAINT fk_todos_owner REFERENCES users (id) ON DELETE CASCADE,
    project_id   UUID
        CONSTRAINT fk_todos_project REFERENCES learning_projects (id) ON DELETE SET NULL,
    title        TEXT         NOT NULL,
    note         TEXT,
    status       VARCHAR(20)  NOT NULL DEFAULT 'open',
    due_date     DATE,
    completed_at TIMESTAMPTZ,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT ck_todos_status
        CHECK (status IN ('open', 'done')),
    -- 完成必须带时间戳；未完成必须为空，杜绝「状态完成但无完成时间」
    CONSTRAINT ck_todos_completed_at
        CHECK (
            (status = 'done' AND completed_at IS NOT NULL)
            OR (status = 'open' AND completed_at IS NULL)
        )
);

-- 列表与今日/逾期筛选都按 owner + status + due_date 过滤
CREATE INDEX idx_todos_owner_status_due
    ON todos (owner_id, status, due_date);

CREATE INDEX idx_todos_owner_created
    ON todos (owner_id, created_at DESC);
