-- M08 题库与练习（Phase 1）：题目域 + 练习域 + 错题状态
--
-- 依据 ERD V1.2 §5.7 / §7 / §8.2；ADR-013（D-47 ~ D-57）。
-- Phase 1 只建 Phase 1 可用的 8 张表：
--   - question_assets（拍照录题）依赖存储层，未建；
--   - question_sets / question_set_items（题组）与 practice_sessions.question_set_id
--     属 Phase 2，未建（避免指向不存在的父表）。
--
-- 两条贯穿全域的硬约束（ERD §5.7）落在服务层：
--   1. 未 approved 的题目不得进入正式掌握统计——统计查询过滤 review_status；
--   2. 判分来源由 practice_answers.graded_by 区分，AI 评分只能是 ai_assisted。

CREATE TABLE questions
(
    id            UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id      UUID         NOT NULL,
    question_type VARCHAR(30)  NOT NULL,
    source        VARCHAR(20)  NOT NULL DEFAULT 'user_created',
    review_status VARCHAR(20)  NOT NULL DEFAULT 'approved',
    difficulty    SMALLINT,
    archived_at   TIMESTAMPTZ,
    created_at    TIMESTAMPTZ  NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT fk_questions_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_questions_type
        CHECK (question_type IN ('single_choice', 'multiple_choice', 'true_false', 'fill_blank',
                                 'short_answer', 'calculation', 'programming', 'essay', 'translation')),
    CONSTRAINT ck_questions_source
        CHECK (source IN ('user_created', 'ai_generated', 'imported', 'image_ocr')),
    CONSTRAINT ck_questions_review_status
        CHECK (review_status IN ('draft', 'pending_review', 'approved', 'rejected')),
    CONSTRAINT ck_questions_difficulty
        CHECK (difficulty IS NULL OR difficulty BETWEEN 1 AND 5)
);

-- 题库列表：owner + 审核状态 + 最近更新；归档题通过 include_archived 显式查询
CREATE INDEX idx_questions_owner_review_updated
    ON questions (owner_id, review_status, updated_at DESC);
CREATE INDEX idx_questions_owner_updated
    ON questions (owner_id, updated_at DESC);
CREATE INDEX idx_questions_owner_type
    ON questions (owner_id, question_type);

CREATE TABLE question_versions
(
    id                    UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    question_id           UUID         NOT NULL,
    version_no            INTEGER      NOT NULL,
    stem                  TEXT         NOT NULL,
    -- 结构由服务层按题型分派的 schema 校验（ADR-013 D-47）；DB 只保证是 JSON 对象
    answer_payload        JSONB        NOT NULL,
    answer_schema_version VARCHAR(20)  NOT NULL DEFAULT 'v1',
    analysis              TEXT,
    created_by            VARCHAR(20)  NOT NULL DEFAULT 'user',
    created_at            TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT fk_question_versions_question
        FOREIGN KEY (question_id) REFERENCES questions (id) ON DELETE CASCADE,
    CONSTRAINT ck_question_versions_no
        CHECK (version_no >= 1),
    CONSTRAINT ck_question_versions_stem
        CHECK (length(btrim(stem)) BETWEEN 1 AND 20000),
    CONSTRAINT ck_question_versions_answer_payload
        CHECK (jsonb_typeof(answer_payload) = 'object'),
    CONSTRAINT ck_question_versions_analysis
        CHECK (analysis IS NULL OR length(analysis) <= 20000),
    CONSTRAINT ck_question_versions_created_by
        CHECK (created_by IN ('user', 'ai'))
);

-- 当前版本取 MAX(version_no)，不设 current_version_id（ERD §5.7）
CREATE UNIQUE INDEX ux_question_versions_question_version
    ON question_versions (question_id, version_no DESC);

CREATE TABLE question_options
(
    id                  UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    question_version_id UUID         NOT NULL,
    option_key          VARCHAR(10)  NOT NULL,
    content             TEXT         NOT NULL,
    is_correct          BOOLEAN      NOT NULL DEFAULT false,
    sequence_no         SMALLINT     NOT NULL,

    CONSTRAINT fk_question_options_version
        FOREIGN KEY (question_version_id) REFERENCES question_versions (id) ON DELETE CASCADE,
    CONSTRAINT ck_question_options_key
        CHECK (length(btrim(option_key)) BETWEEN 1 AND 10),
    CONSTRAINT ck_question_options_content
        CHECK (length(btrim(content)) BETWEEN 1 AND 2000),
    CONSTRAINT ck_question_options_sequence
        CHECK (sequence_no >= 1),
    CONSTRAINT ux_question_options_key
        UNIQUE (question_version_id, option_key),
    CONSTRAINT ux_question_options_sequence
        UNIQUE (question_version_id, sequence_no)
);

CREATE TABLE question_knowledge_points
(
    question_id UUID        NOT NULL,
    content_id  UUID        NOT NULL,
    is_primary  BOOLEAN     NOT NULL DEFAULT false,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),

    PRIMARY KEY (question_id, content_id),
    CONSTRAINT fk_question_knowledge_points_question
        FOREIGN KEY (question_id) REFERENCES questions (id) ON DELETE CASCADE,
    -- 内容 purge 的前置条件已保证引用为 0；级联只作兜底（ERD §8.2 判据 3）
    CONSTRAINT fk_question_knowledge_points_content
        FOREIGN KEY (content_id) REFERENCES learning_contents (id) ON DELETE CASCADE
);

CREATE INDEX idx_question_knowledge_points_content
    ON question_knowledge_points (content_id, question_id);
-- 每题最多一个主要知识点
CREATE UNIQUE INDEX ux_question_knowledge_points_primary
    ON question_knowledge_points (question_id) WHERE is_primary;

CREATE TABLE question_review_histories
(
    id                  UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    question_id         UUID         NOT NULL,
    question_version_id UUID,
    from_status         VARCHAR(20),
    to_status           VARCHAR(20)  NOT NULL,
    actor               VARCHAR(20)  NOT NULL,
    reason              TEXT,
    reviewed_at         TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT fk_question_review_histories_question
        FOREIGN KEY (question_id) REFERENCES questions (id) ON DELETE CASCADE,
    -- 版本只追加；即便版本被清理，审核事实仍保留
    CONSTRAINT fk_question_review_histories_version
        FOREIGN KEY (question_version_id) REFERENCES question_versions (id) ON DELETE SET NULL,
    CONSTRAINT ck_question_review_histories_from
        CHECK (from_status IS NULL OR from_status IN ('draft', 'pending_review', 'approved', 'rejected')),
    CONSTRAINT ck_question_review_histories_to
        CHECK (to_status IN ('draft', 'pending_review', 'approved', 'rejected')),
    CONSTRAINT ck_question_review_histories_actor
        CHECK (actor IN ('user', 'ai')),
    CONSTRAINT ck_question_review_histories_reason
        CHECK (reason IS NULL OR length(reason) <= 500)
);

CREATE INDEX idx_question_review_histories_question
    ON question_review_histories (question_id, reviewed_at DESC);

CREATE TABLE practice_sessions
(
    id                 UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id           UUID         NOT NULL,
    project_id         UUID,
    mode               VARCHAR(20)  NOT NULL,
    content_id         UUID,
    time_limit_seconds INTEGER,
    status             VARCHAR(20)  NOT NULL DEFAULT 'in_progress',
    started_at         TIMESTAMPTZ  NOT NULL DEFAULT now(),
    finished_at        TIMESTAMPTZ,
    total_questions    INTEGER      NOT NULL DEFAULT 0,
    answered_count     INTEGER      NOT NULL DEFAULT 0,
    correct_count      INTEGER      NOT NULL DEFAULT 0,
    learning_session_id UUID,

    CONSTRAINT fk_practice_sessions_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    -- 练习是事实、项目是容器：删容器不销毁事实（ADR-013 D-57）
    CONSTRAINT fk_practice_sessions_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE SET NULL,
    CONSTRAINT fk_practice_sessions_content
        FOREIGN KEY (content_id) REFERENCES learning_contents (id) ON DELETE SET NULL,
    CONSTRAINT fk_practice_sessions_learning_session
        FOREIGN KEY (learning_session_id) REFERENCES learning_sessions (id) ON DELETE SET NULL,
    CONSTRAINT ck_practice_sessions_mode
        CHECK (mode IN ('knowledge_point', 'random', 'wrong_question', 'custom', 'question_set', 'timed')),
    CONSTRAINT ck_practice_sessions_status
        CHECK (status IN ('in_progress', 'completed', 'abandoned')),
    -- mode=knowledge_point 必须有 content_id 由服务层保证：
    -- 内容删除会把 content_id 置 NULL，DB CHECK 会反过来阻断删除，故不下放
    CONSTRAINT ck_practice_sessions_time_limit
        CHECK (time_limit_seconds IS NULL OR time_limit_seconds > 0),
    CONSTRAINT ck_practice_sessions_counts
        CHECK (total_questions >= 0 AND answered_count >= 0 AND correct_count >= 0),
    CONSTRAINT ck_practice_sessions_finished
        CHECK (status <> 'completed' OR finished_at IS NOT NULL)
);

CREATE INDEX idx_practice_sessions_owner_started
    ON practice_sessions (owner_id, started_at DESC);
CREATE INDEX idx_practice_sessions_project_started
    ON practice_sessions (project_id, started_at DESC) WHERE project_id IS NOT NULL;

CREATE TABLE practice_answers
(
    id                  UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    practice_session_id UUID         NOT NULL,
    question_id         UUID         NOT NULL,
    question_version_id UUID         NOT NULL,
    sequence_no         SMALLINT     NOT NULL,
    user_answer         JSONB,
    score               NUMERIC(6, 2),
    max_score           NUMERIC(6, 2),
    is_correct          BOOLEAN,
    graded_by           VARCHAR(20),
    ai_feedback         TEXT,
    duration_seconds    INTEGER,
    -- NULL 表示尚未作答（预置空作答行）；ERD 原文写 NOT NULL，与 M08 §4 冲突，
    -- 按 ADR-013 D-53 采用可空
    answered_at         TIMESTAMPTZ,

    CONSTRAINT fk_practice_answers_session
        FOREIGN KEY (practice_session_id) REFERENCES practice_sessions (id) ON DELETE CASCADE,
    CONSTRAINT fk_practice_answers_question
        FOREIGN KEY (question_id) REFERENCES questions (id) ON DELETE CASCADE,
    -- 锁定作答时的版本，题目后续修订不影响历史判分依据
    CONSTRAINT fk_practice_answers_version
        FOREIGN KEY (question_version_id) REFERENCES question_versions (id) ON DELETE CASCADE,
    CONSTRAINT ck_practice_answers_sequence
        CHECK (sequence_no >= 1),
    CONSTRAINT ck_practice_answers_score
        CHECK ((score IS NULL OR score >= 0) AND (max_score IS NULL OR max_score >= 0)),
    CONSTRAINT ck_practice_answers_graded_by
        CHECK (graded_by IS NULL OR graded_by IN ('auto', 'self', 'ai_assisted', 'user_corrected')),
    CONSTRAINT ck_practice_answers_duration
        CHECK (duration_seconds IS NULL OR duration_seconds >= 0),
    -- 一次练习内每题一行，重答是更新而不是追加
    CONSTRAINT ux_practice_answers_question
        UNIQUE (practice_session_id, question_id),
    CONSTRAINT ux_practice_answers_sequence
        UNIQUE (practice_session_id, sequence_no)
);

CREATE TABLE wrong_question_states
(
    id                  UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id            UUID         NOT NULL,
    project_id          UUID,
    question_id         UUID         NOT NULL,
    wrong_count         INTEGER      NOT NULL DEFAULT 0,
    consecutive_correct INTEGER      NOT NULL DEFAULT 0,
    status              VARCHAR(20)  NOT NULL DEFAULT 'active',
    last_wrong_at       TIMESTAMPTZ,
    mastered_at         TIMESTAMPTZ,
    created_at          TIMESTAMPTZ  NOT NULL DEFAULT now(),
    updated_at          TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT fk_wrong_question_states_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    -- 错题状态是项目上下文的派生结论，随项目 purge 消失（同 M06 评价语义）
    CONSTRAINT fk_wrong_question_states_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE CASCADE,
    CONSTRAINT fk_wrong_question_states_question
        FOREIGN KEY (question_id) REFERENCES questions (id) ON DELETE CASCADE,
    CONSTRAINT ck_wrong_question_states_counts
        CHECK (wrong_count >= 0 AND consecutive_correct >= 0),
    CONSTRAINT ck_wrong_question_states_status
        CHECK (status IN ('active', 'mastered', 'ignored'))
);

-- project_id 可空会让单条 UNIQUE 失效（NULL ≠ NULL），必须用两条部分唯一索引（ERD §12 第 14 项）
CREATE UNIQUE INDEX ux_wrong_question_states_owner_project_question
    ON wrong_question_states (owner_id, project_id, question_id) WHERE project_id IS NOT NULL;
CREATE UNIQUE INDEX ux_wrong_question_states_owner_question_no_project
    ON wrong_question_states (owner_id, question_id) WHERE project_id IS NULL;

CREATE INDEX idx_wrong_question_states_owner_status_last
    ON wrong_question_states (owner_id, status, last_wrong_at DESC);
