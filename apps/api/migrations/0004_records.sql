-- Daily archives, multi-project record sessions, entries, and snapshots.

CREATE TABLE daily_archives (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  archive_date date NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT daily_archives_user_date_unique UNIQUE (user_id, archive_date)
);

CREATE TABLE record_sessions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  archive_id uuid NOT NULL REFERENCES daily_archives(id),
  total_minutes integer NOT NULL,
  occurred_at timestamptz NOT NULL DEFAULT now(),
  created_via text NOT NULL DEFAULT 'manual',
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (total_minutes > 0),
  CHECK (created_via IN ('manual', 'ai_assisted'))
);

CREATE INDEX record_sessions_archive_idx ON record_sessions (archive_id);
CREATE INDEX record_sessions_user_occurred_idx ON record_sessions (user_id, occurred_at DESC);

CREATE TABLE record_entries (
  id uuid PRIMARY KEY,
  session_id uuid NOT NULL REFERENCES record_sessions(id) ON DELETE CASCADE,
  project_id uuid NOT NULL REFERENCES projects(id),
  content text NOT NULL,
  minutes integer NOT NULL,
  ai_excluded boolean NOT NULL DEFAULT false,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT record_entries_session_project_unique UNIQUE (session_id, project_id),
  CHECK (char_length(btrim(content)) > 0),
  CHECK (minutes > 0)
);

CREATE INDEX record_entries_project_idx ON record_entries (project_id);

CREATE TABLE record_revisions (
  id uuid PRIMARY KEY,
  record_session_id uuid NOT NULL REFERENCES record_sessions(id) ON DELETE CASCADE,
  revision_no integer NOT NULL,
  operation text NOT NULL,
  snapshot jsonb NOT NULL,
  created_by uuid NOT NULL REFERENCES users(id),
  created_at timestamptz NOT NULL DEFAULT now(),
  CONSTRAINT record_revisions_session_rev_unique UNIQUE (record_session_id, revision_no),
  CHECK (revision_no >= 1),
  CHECK (operation IN ('created', 'edited'))
);
