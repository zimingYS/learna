ALTER TABLE learning_questions
  ADD COLUMN verification_question text NOT NULL DEFAULT '',
  ADD COLUMN verification_note text NOT NULL DEFAULT '',
  ADD COLUMN material_refs jsonb NOT NULL DEFAULT '[]'::jsonb;

CREATE TABLE learning_question_attempts (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  question_id uuid NOT NULL REFERENCES learning_questions(id) ON DELETE CASCADE,
  note text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT learning_question_attempts_note_check CHECK (char_length(btrim(note)) > 0)
);

CREATE INDEX learning_question_attempts_question_idx
  ON learning_question_attempts (user_id, question_id, created_at);

CREATE TABLE learning_day_modes (
  user_id uuid NOT NULL REFERENCES users(id),
  learning_date date NOT NULL,
  qa_mode boolean NOT NULL DEFAULT false,
  updated_at timestamptz NOT NULL DEFAULT now(),
  PRIMARY KEY (user_id, learning_date)
);

CREATE TABLE ability_evidence (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  task_id uuid NULL REFERENCES tasks(id),
  question_id uuid NULL REFERENCES learning_questions(id) ON DELETE SET NULL,
  kind text NOT NULL,
  description text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT ability_evidence_kind_check CHECK (kind IN ('independent', 'recall')),
  CONSTRAINT ability_evidence_description_check CHECK (char_length(btrim(description)) > 0)
);

CREATE INDEX ability_evidence_user_project_idx
  ON ability_evidence (user_id, project_id, created_at DESC);
