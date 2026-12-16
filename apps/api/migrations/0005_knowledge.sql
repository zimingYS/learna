-- Project-scoped knowledge base.

CREATE TABLE kb_folders (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  parent_id uuid NULL REFERENCES kb_folders(id),
  name text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(name)) BETWEEN 1 AND 120)
);

CREATE INDEX kb_folders_project_parent_idx ON kb_folders (project_id, parent_id);
CREATE UNIQUE INDEX kb_folders_root_name_uq
  ON kb_folders (project_id, lower(name)) WHERE parent_id IS NULL;
CREATE UNIQUE INDEX kb_folders_child_name_uq
  ON kb_folders (project_id, parent_id, lower(name)) WHERE parent_id IS NOT NULL;

CREATE TABLE kb_documents (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id),
  project_id uuid NOT NULL REFERENCES projects(id),
  folder_id uuid NULL REFERENCES kb_folders(id),
  title text NOT NULL,
  content_md text NOT NULL DEFAULT '',
  ai_excluded boolean NOT NULL DEFAULT false,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(title)) BETWEEN 1 AND 200)
);

CREATE INDEX kb_documents_project_folder_idx ON kb_documents (project_id, folder_id);
CREATE INDEX kb_documents_project_updated_idx ON kb_documents (project_id, updated_at DESC);
