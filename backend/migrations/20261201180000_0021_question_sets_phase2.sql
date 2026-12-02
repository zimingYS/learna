-- M08 Phase 2：题组、限时测试与练习关联
--
-- 依据 ERD V1.2 §5.7；ADR-023（D-125 ~ D-132）。
-- question_sets 是用户级资源；manual 题组是有序试卷，wrong_book 是动态视图不入成员表。
-- practice_sessions 的 time_limit_seconds / learning_session_id 已在 0014 预建，本迁移只补 question_set_id。

CREATE TABLE question_sets
(
    id          UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id    UUID         NOT NULL,
    project_id  UUID,
    title       VARCHAR(160) NOT NULL,
    description TEXT,
    set_type    VARCHAR(20)  NOT NULL DEFAULT 'manual',
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT fk_question_sets_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT fk_question_sets_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE SET NULL,
    CONSTRAINT ck_question_sets_title
        CHECK (length(btrim(title)) BETWEEN 1 AND 160),
    CONSTRAINT ck_question_sets_type
        CHECK (set_type IN ('manual', 'auto', 'wrong_book'))
);

CREATE INDEX idx_question_sets_owner
    ON question_sets (owner_id, set_type, created_at DESC);

CREATE TABLE question_set_items
(
    question_set_id UUID        NOT NULL,
    question_id     UUID        NOT NULL,
    sequence_no     SMALLINT    NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    PRIMARY KEY (question_set_id, question_id),
    CONSTRAINT fk_question_set_items_set
        FOREIGN KEY (question_set_id) REFERENCES question_sets (id) ON DELETE CASCADE,
    CONSTRAINT fk_question_set_items_question
        FOREIGN KEY (question_id) REFERENCES questions (id) ON DELETE CASCADE,
    CONSTRAINT ck_question_set_items_sequence
        CHECK (sequence_no >= 1),
    CONSTRAINT uq_question_set_items_sequence
        UNIQUE (question_set_id, sequence_no)
);

CREATE INDEX idx_question_set_items_question
    ON question_set_items (question_id);

ALTER TABLE practice_sessions
    ADD COLUMN question_set_id UUID;

ALTER TABLE practice_sessions
    ADD CONSTRAINT fk_practice_sessions_question_set
        FOREIGN KEY (question_set_id) REFERENCES question_sets (id) ON DELETE SET NULL;

CREATE INDEX idx_practice_sessions_question_set
    ON practice_sessions (question_set_id, started_at DESC) WHERE question_set_id IS NOT NULL;
