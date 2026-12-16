-- Projects, reserved stages, goals, and tasks.

CREATE TABLE projects (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  name text NOT NULL,
  description text NOT NULL DEFAULT '',
  status text NOT NULL DEFAULT 'active',
  ai_excluded boolean NOT NULL DEFAULT false,
  parent_project_id uuid NULL REFERENCES projects(id),
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (status IN ('active', 'paused', 'completed', 'archived')),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 120)
);

CREATE INDEX projects_user_status_idx ON projects (user_id, status);
CREATE INDEX projects_parent_idx ON projects (parent_project_id);

-- Reserved for V0.2; V0.1 exposes no stage API or UI.
CREATE TABLE stages (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  name text NOT NULL,
  position integer NOT NULL DEFAULT 0,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 120)
);

CREATE INDEX stages_project_idx ON stages (project_id, position);

CREATE TABLE goals (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  parent_goal_id uuid NULL REFERENCES goals(id),
  stage_id uuid NULL REFERENCES stages(id),
  title text NOT NULL,
  description text NOT NULL DEFAULT '',
  progress_mode text NOT NULL DEFAULT 'task_count',
  manual_percent smallint NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (progress_mode IN ('task_count', 'manual_percent')),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 200),
  CHECK (
    (progress_mode = 'manual_percent' AND manual_percent BETWEEN 0 AND 100)
    OR (progress_mode = 'task_count' AND manual_percent IS NULL)
  )
);

CREATE INDEX goals_project_idx ON goals (project_id, created_at);
CREATE INDEX goals_parent_idx ON goals (parent_goal_id);

CREATE TABLE tasks (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  goal_id uuid NULL REFERENCES goals(id),
  title text NOT NULL,
  notes text NOT NULL DEFAULT '',
  completed_at timestamptz NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 200)
);

CREATE INDEX tasks_project_idx ON tasks (project_id);
CREATE INDEX tasks_goal_idx ON tasks (goal_id);
