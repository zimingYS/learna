-- V0.3: AI goal evaluations for criterion_type = 'ai_judgment'.
-- AI estimates are proposals until the user accepts them and are never a
-- substitute for the user's completion confirmation.
CREATE TABLE goal_ai_evaluations (
    id uuid PRIMARY KEY,
    user_id uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    project_id uuid NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    goal_id uuid NOT NULL REFERENCES goals (id) ON DELETE CASCADE,
    evidence text NOT NULL,
    estimated_percent integer NOT NULL CHECK (estimated_percent BETWEEN 0 AND 100),
    confidence double precision NOT NULL DEFAULT 0.5 CHECK (confidence BETWEEN 0 AND 1),
    summary text NOT NULL DEFAULT '',
    status text NOT NULL DEFAULT 'pending'
        CHECK (status IN ('pending', 'accepted', 'rejected')),
    model text NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    decided_at timestamptz NULL
);

CREATE INDEX goal_ai_evaluations_goal_idx
    ON goal_ai_evaluations (goal_id, created_at DESC);
CREATE INDEX goal_ai_evaluations_user_idx
    ON goal_ai_evaluations (user_id, created_at DESC);
