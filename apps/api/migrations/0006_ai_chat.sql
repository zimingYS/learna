-- Project-scoped AI chat sessions and messages.

CREATE TABLE ai_chat_sessions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  title text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 120)
);

CREATE INDEX ai_chat_sessions_project_idx ON ai_chat_sessions (project_id, updated_at DESC);

CREATE TABLE ai_chat_messages (
  id uuid PRIMARY KEY,
  session_id uuid NOT NULL REFERENCES ai_chat_sessions(id) ON DELETE CASCADE,
  role text NOT NULL,
  content text NOT NULL,
  citations jsonb NOT NULL DEFAULT '[]'::jsonb,
  model text NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK (role IN ('user', 'assistant')),
  CHECK (jsonb_typeof(citations) = 'array')
);

CREATE INDEX ai_chat_messages_session_idx ON ai_chat_messages (session_id, created_at);
