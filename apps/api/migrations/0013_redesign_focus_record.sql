-- Phase 03 redesign: focus pause/resume, typed finish outcomes, resumable task
-- points, idempotent record creation, and stuck-learning questions.

ALTER TABLE record_sessions
  ADD COLUMN client_request_id text NULL;

CREATE UNIQUE INDEX record_sessions_user_client_request_uq
  ON record_sessions (user_id, client_request_id)
  WHERE client_request_id IS NOT NULL;

ALTER TABLE focus_sessions
  ADD COLUMN paused_at timestamptz NULL,
  ADD COLUMN paused_seconds integer NOT NULL DEFAULT 0,
  ADD COLUMN elapsed_seconds integer NULL,
  ADD COLUMN outcome text NULL,
  ADD COLUMN completion_request_id text NULL;

UPDATE focus_sessions
SET outcome = 'note_only'
WHERE status = 'completed' AND outcome IS NULL;

ALTER TABLE focus_sessions
  ADD CONSTRAINT focus_sessions_paused_seconds_check CHECK (paused_seconds >= 0),
  ADD CONSTRAINT focus_sessions_elapsed_seconds_check
    CHECK (elapsed_seconds IS NULL OR elapsed_seconds >= 0),
  ADD CONSTRAINT focus_sessions_outcome_check
    CHECK (outcome IS NULL OR outcome IN ('completed', 'continue', 'stuck', 'note_only', 'cancelled')),
  ADD CONSTRAINT focus_sessions_completed_outcome_check
    CHECK (status <> 'completed' OR outcome IS NOT NULL);

CREATE UNIQUE INDEX focus_sessions_user_completion_request_uq
  ON focus_sessions (user_id, completion_request_id)
  WHERE completion_request_id IS NOT NULL;

ALTER TABLE tasks
  ADD COLUMN resume_point text NOT NULL DEFAULT '';

CREATE TABLE learning_questions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  task_id uuid NULL REFERENCES tasks(id),
  focus_session_id uuid NULL REFERENCES focus_sessions(id),
  question text NOT NULL,
  attempted_methods text NOT NULL DEFAULT '',
  status text NOT NULL DEFAULT 'open',
  answer_explanation text NOT NULL DEFAULT '',
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  resolved_at timestamptz NULL,
  CONSTRAINT learning_questions_status_check CHECK (status IN ('open', 'resolved')),
  CONSTRAINT learning_questions_question_check CHECK (char_length(btrim(question)) > 0),
  CONSTRAINT learning_questions_resolved_check CHECK (
    (status = 'resolved' AND resolved_at IS NOT NULL)
    OR (status = 'open' AND resolved_at IS NULL)
  )
);

CREATE INDEX learning_questions_user_status_idx
  ON learning_questions (user_id, status, created_at DESC);
CREATE INDEX learning_questions_project_idx
  ON learning_questions (project_id);
