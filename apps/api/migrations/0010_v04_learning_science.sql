-- V0.4: knowledge points, mastery evidence, question bank, cards, FSRS reviews.

CREATE TABLE knowledge_points (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    description TEXT NOT NULL DEFAULT '',
    aliases JSONB NOT NULL DEFAULT '[]'::jsonb,
    deleted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);
CREATE UNIQUE INDEX knowledge_points_user_name_unique
    ON knowledge_points (user_id, lower(name)) WHERE deleted_at IS NULL;
CREATE INDEX knowledge_points_user_idx ON knowledge_points (user_id) WHERE deleted_at IS NULL;

CREATE TABLE project_knowledge_states (
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    knowledge_point_id UUID NOT NULL REFERENCES knowledge_points(id) ON DELETE CASCADE,
    note TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (project_id, knowledge_point_id)
);

CREATE TABLE goal_knowledge_points (
    goal_id UUID NOT NULL REFERENCES goals(id) ON DELETE CASCADE,
    knowledge_point_id UUID NOT NULL REFERENCES knowledge_points(id) ON DELETE RESTRICT,
    target_level SMALLINT NOT NULL CHECK (target_level BETWEEN 1 AND 4),
    weight DOUBLE PRECISION NOT NULL DEFAULT 1 CHECK (weight > 0),
    created_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (goal_id, knowledge_point_id)
);

CREATE TABLE mastery_evidence (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    knowledge_point_id UUID NOT NULL REFERENCES knowledge_points(id) ON DELETE CASCADE,
    channel TEXT NOT NULL CHECK (channel IN ('T', 'S', 'R')),
    score_percent DOUBLE PRECISION NOT NULL CHECK (score_percent BETWEEN 0 AND 100),
    quality DOUBLE PRECISION NOT NULL CHECK (quality BETWEEN 0 AND 1),
    source TEXT NOT NULL DEFAULT 'manual',
    source_id UUID,
    source_label TEXT NOT NULL DEFAULT '',
    objective BOOLEAN NOT NULL DEFAULT FALSE,
    occurred_on DATE NOT NULL,
    status TEXT NOT NULL DEFAULT 'valid' CHECK (status IN ('valid', 'invalid', 'pending_review')),
    invalid_reason TEXT,
    metadata JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX mastery_evidence_lookup_idx
    ON mastery_evidence (user_id, knowledge_point_id, channel, occurred_on);

CREATE TABLE questions (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    project_id UUID REFERENCES projects(id) ON DELETE CASCADE,
    knowledge_point_id UUID REFERENCES knowledge_points(id) ON DELETE SET NULL,
    question_type TEXT NOT NULL CHECK (question_type IN
        ('single_choice', 'multiple_choice', 'true_false', 'fill_blank', 'short_answer',
         'essay', 'calculation', 'open', 'recall')),
    body TEXT NOT NULL,
    options JSONB NOT NULL DEFAULT '[]'::jsonb,
    answer JSONB,
    explanation TEXT NOT NULL DEFAULT '',
    difficulty SMALLINT NOT NULL DEFAULT 2 CHECK (difficulty BETWEEN 1 AND 3),
    scoring_rubric TEXT,
    source TEXT NOT NULL DEFAULT 'manual' CHECK (source IN ('manual', 'ai_draft', 'import')),
    status TEXT NOT NULL DEFAULT 'approved' CHECK (status IN ('draft', 'approved', 'rejected')),
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX questions_user_idx ON questions (user_id);
CREATE INDEX questions_project_idx ON questions (project_id) WHERE project_id IS NOT NULL;

CREATE TABLE cards (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    question_id UUID NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    project_id UUID REFERENCES projects(id) ON DELETE CASCADE,
    knowledge_point_id UUID REFERENCES knowledge_points(id) ON DELETE SET NULL,
    kind TEXT NOT NULL DEFAULT 'objective' CHECK (kind IN ('recall', 'objective')),
    state TEXT NOT NULL DEFAULT 'new' CHECK (state IN ('new', 'learning', 'review', 'relearning')),
    due_date DATE NOT NULL,
    stability DOUBLE PRECISION NOT NULL DEFAULT 0,
    difficulty DOUBLE PRECISION NOT NULL DEFAULT 0,
    elapsed_days DOUBLE PRECISION NOT NULL DEFAULT 0,
    scheduled_days DOUBLE PRECISION NOT NULL DEFAULT 0,
    reps INTEGER NOT NULL DEFAULT 0,
    lapses INTEGER NOT NULL DEFAULT 0,
    last_reviewed_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL,
    UNIQUE (question_id)
);
CREATE INDEX cards_due_idx ON cards (user_id, due_date);

CREATE TABLE question_attempts (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    question_id UUID NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    card_id UUID REFERENCES cards(id) ON DELETE SET NULL,
    knowledge_point_id UUID REFERENCES knowledge_points(id) ON DELETE SET NULL,
    answer JSONB,
    auto_score_percent DOUBLE PRECISION,
    score_percent DOUBLE PRECISION,
    correct BOOLEAN,
    rating SMALLINT CHECK (rating BETWEEN 1 AND 4),
    duration_seconds INTEGER NOT NULL DEFAULT 0,
    source TEXT NOT NULL DEFAULT 'practice',
    status TEXT NOT NULL DEFAULT 'graded' CHECK (status IN ('graded', 'pending_review')),
    evidence_id UUID REFERENCES mastery_evidence(id) ON DELETE SET NULL,
    attempted_on DATE NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX question_attempts_user_idx ON question_attempts (user_id, attempted_on);

CREATE TABLE review_logs (
    id UUID PRIMARY KEY,
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    card_id UUID NOT NULL REFERENCES cards(id) ON DELETE CASCADE,
    attempt_id UUID REFERENCES question_attempts(id) ON DELETE SET NULL,
    rating SMALLINT NOT NULL CHECK (rating BETWEEN 1 AND 4),
    reviewed_on DATE NOT NULL,
    reviewed_at TIMESTAMPTZ NOT NULL,
    scheduled_days DOUBLE PRECISION NOT NULL DEFAULT 0,
    elapsed_days DOUBLE PRECISION NOT NULL DEFAULT 0,
    stability DOUBLE PRECISION NOT NULL DEFAULT 0,
    difficulty DOUBLE PRECISION NOT NULL DEFAULT 0,
    due_date DATE NOT NULL,
    state_before TEXT NOT NULL,
    created_at TIMESTAMPTZ NOT NULL
);
CREATE INDEX review_logs_user_day_idx ON review_logs (user_id, reviewed_on);

CREATE TABLE wrong_question_states (
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    question_id UUID NOT NULL REFERENCES questions(id) ON DELETE CASCADE,
    status TEXT NOT NULL DEFAULT 'open' CHECK (status IN ('open', 'corrected', 'ignored')),
    wrong_count INTEGER NOT NULL DEFAULT 0,
    first_wrong_at TIMESTAMPTZ,
    last_wrong_at TIMESTAMPTZ,
    note TEXT NOT NULL DEFAULT '',
    updated_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (user_id, question_id)
);

CREATE TABLE review_settings (
    user_id UUID PRIMARY KEY REFERENCES users(id) ON DELETE CASCADE,
    desired_retention DOUBLE PRECISION NOT NULL DEFAULT 0.90 CHECK (desired_retention BETWEEN 0.70 AND 0.97),
    new_cards_per_day INTEGER NOT NULL DEFAULT 20 CHECK (new_cards_per_day BETWEEN 0 AND 1000),
    reviews_per_day INTEGER NOT NULL DEFAULT 200 CHECK (reviews_per_day BETWEEN 0 AND 2000),
    updated_at TIMESTAMPTZ NOT NULL
);

CREATE TABLE project_review_settings (
    project_id UUID PRIMARY KEY REFERENCES projects(id) ON DELETE CASCADE,
    new_cards_per_day INTEGER CHECK (new_cards_per_day BETWEEN 0 AND 1000),
    reviews_per_day INTEGER CHECK (reviews_per_day BETWEEN 0 AND 2000),
    updated_at TIMESTAMPTZ NOT NULL
);
