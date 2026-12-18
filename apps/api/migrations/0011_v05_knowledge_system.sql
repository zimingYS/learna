-- V0.5: knowledge system, document versions, attachments, archive sharing and exports.

-- Attachments: immutable raw file bytes plus extracted text metadata.
CREATE TABLE attachments (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  project_id uuid NULL REFERENCES projects(id) ON DELETE SET NULL,
  file_name text NOT NULL,
  mime_type text NOT NULL,
  size_bytes bigint NOT NULL,
  sha256 text NOT NULL,
  data bytea NOT NULL,
  privacy_level text NOT NULL DEFAULT 'p2',
  generated boolean NOT NULL DEFAULT false,
  extraction_status text NOT NULL DEFAULT 'pending',
  extracted_text text NULL,
  extractor text NULL,
  extractor_version text NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  deleted_at timestamptz NULL,
  CHECK (char_length(file_name) BETWEEN 1 AND 255),
  CHECK (size_bytes > 0 AND size_bytes <= 104857600),
  CHECK (privacy_level IN ('p0', 'p1', 'p2')),
  CHECK (extraction_status IN ('pending', 'success', 'failed', 'unsupported'))
);

CREATE UNIQUE INDEX attachments_user_sha_active_uq
  ON attachments (user_id, sha256) WHERE deleted_at IS NULL;
CREATE INDEX attachments_user_created_idx ON attachments (user_id, created_at DESC);
CREATE INDEX attachments_project_idx ON attachments (project_id);

-- Knowledge base scope: account-level public documents plus project documents.
ALTER TABLE kb_folders ADD COLUMN scope text NOT NULL DEFAULT 'project';
ALTER TABLE kb_folders
  ADD CONSTRAINT kb_folders_scope_check CHECK (scope IN ('public', 'project'));
ALTER TABLE kb_folders ALTER COLUMN project_id DROP NOT NULL;
ALTER TABLE kb_folders
  ADD CONSTRAINT kb_folders_scope_project_check CHECK (
    (scope = 'public' AND project_id IS NULL)
    OR (scope = 'project' AND project_id IS NOT NULL)
  );
DROP INDEX kb_folders_root_name_uq;
DROP INDEX kb_folders_child_name_uq;
CREATE UNIQUE INDEX kb_folders_project_root_name_uq
  ON kb_folders (project_id, lower(name)) WHERE scope = 'project' AND parent_id IS NULL;
CREATE UNIQUE INDEX kb_folders_project_child_name_uq
  ON kb_folders (project_id, parent_id, lower(name))
  WHERE scope = 'project' AND parent_id IS NOT NULL;
CREATE UNIQUE INDEX kb_folders_public_root_name_uq
  ON kb_folders (user_id, lower(name)) WHERE scope = 'public' AND parent_id IS NULL;
CREATE UNIQUE INDEX kb_folders_public_child_name_uq
  ON kb_folders (user_id, parent_id, lower(name))
  WHERE scope = 'public' AND parent_id IS NOT NULL;
CREATE INDEX kb_folders_user_scope_parent_idx ON kb_folders (user_id, scope, parent_id);

ALTER TABLE kb_documents ADD COLUMN scope text NOT NULL DEFAULT 'project';
ALTER TABLE kb_documents
  ADD CONSTRAINT kb_documents_scope_check CHECK (scope IN ('public', 'project'));
ALTER TABLE kb_documents ALTER COLUMN project_id DROP NOT NULL;
ALTER TABLE kb_documents
  ADD CONSTRAINT kb_documents_scope_project_check CHECK (
    (scope = 'public' AND project_id IS NULL)
    OR (scope = 'project' AND project_id IS NOT NULL)
  );
ALTER TABLE kb_documents ADD COLUMN deleted_at timestamptz NULL;
ALTER TABLE kb_documents ADD COLUMN draft_revision integer NOT NULL DEFAULT 1;
ALTER TABLE kb_documents
  ADD CONSTRAINT kb_documents_draft_revision_check CHECK (draft_revision >= 1);
CREATE INDEX kb_documents_user_scope_updated_idx
  ON kb_documents (user_id, scope, updated_at DESC);
CREATE INDEX kb_documents_project_active_idx
  ON kb_documents (project_id, updated_at DESC) WHERE deleted_at IS NULL;

CREATE TABLE kb_document_versions (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  document_id uuid NOT NULL REFERENCES kb_documents(id) ON DELETE CASCADE,
  version integer NOT NULL,
  content_md text NOT NULL,
  attachment_id uuid NULL REFERENCES attachments(id) ON DELETE SET NULL,
  is_current boolean NOT NULL DEFAULT false,
  change_note text NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  CHECK (version >= 1),
  UNIQUE (document_id, version)
);
CREATE UNIQUE INDEX kb_document_versions_current_uq
  ON kb_document_versions (document_id) WHERE is_current;

ALTER TABLE kb_documents
  ADD COLUMN current_version_id uuid NULL REFERENCES kb_document_versions(id) ON DELETE SET NULL;

INSERT INTO kb_document_versions
  (id, user_id, document_id, version, content_md, is_current, created_at)
SELECT gen_random_uuid(), user_id, id, 1, content_md, true, updated_at
FROM kb_documents;

UPDATE kb_documents d
SET current_version_id = v.id
FROM kb_document_versions v
WHERE v.document_id = d.id;

-- Project references to public knowledge documents.
CREATE TABLE kb_document_refs (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  document_id uuid NOT NULL REFERENCES kb_documents(id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (project_id, document_id)
);
CREATE INDEX kb_document_refs_document_idx ON kb_document_refs (document_id);

-- Project-owned notes on public documents referenced by a project.
CREATE TABLE kb_document_annotations (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  document_id uuid NOT NULL REFERENCES kb_documents(id) ON DELETE CASCADE,
  body text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(body)) BETWEEN 1 AND 2000)
);
CREATE INDEX kb_document_annotations_project_doc_idx
  ON kb_document_annotations (project_id, document_id);

-- Polymorphic attachment links.
CREATE TABLE attachment_links (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  attachment_id uuid NOT NULL REFERENCES attachments(id) ON DELETE CASCADE,
  entity_type text NOT NULL,
  entity_id uuid NOT NULL,
  project_id uuid NULL REFERENCES projects(id) ON DELETE CASCADE,
  created_at timestamptz NOT NULL DEFAULT now(),
  UNIQUE (attachment_id, entity_type, entity_id),
  CHECK (entity_type IN (
    'project', 'task', 'record_entry', 'kb_document_version', 'chat_session'
  ))
);
CREATE INDEX attachment_links_entity_idx ON attachment_links (user_id, entity_type, entity_id);
CREATE INDEX attachment_links_project_idx ON attachment_links (project_id);

-- Explicit cross-project archive sharing (same account only).
CREATE TABLE archive_shares (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  source_project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  target_project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  view_allowed boolean NOT NULL DEFAULT true,
  ai_read boolean NOT NULL DEFAULT true,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  revoked_at timestamptz NULL,
  CHECK (source_project_id <> target_project_id)
);
CREATE UNIQUE INDEX archive_shares_active_uniq
  ON archive_shares (source_project_id, target_project_id) WHERE revoked_at IS NULL;
CREATE INDEX archive_shares_source_idx ON archive_shares (source_project_id, created_at DESC);
CREATE INDEX archive_shares_target_idx ON archive_shares (target_project_id, created_at DESC);

CREATE TABLE archive_share_entries (
  share_id uuid NOT NULL REFERENCES archive_shares(id) ON DELETE CASCADE,
  entry_id uuid NOT NULL REFERENCES record_entries(id) ON DELETE CASCADE,
  PRIMARY KEY (share_id, entry_id)
);
CREATE INDEX archive_share_entries_entry_idx ON archive_share_entries (entry_id);

-- Annotations in target projects. They deliberately outlive a revoked share.
CREATE TABLE archive_annotations (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  project_id uuid NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
  share_id uuid NULL REFERENCES archive_shares(id) ON DELETE SET NULL,
  entry_id uuid NOT NULL,
  body text NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  updated_at timestamptz NOT NULL DEFAULT now(),
  CHECK (char_length(btrim(body)) BETWEEN 1 AND 2000)
);
CREATE INDEX archive_annotations_project_entry_idx
  ON archive_annotations (project_id, entry_id, created_at DESC);

-- Provenance for explicit archive copies.
ALTER TABLE record_entries ADD COLUMN copied_from_entry_id uuid NULL;
ALTER TABLE record_entries ADD COLUMN copied_from_project_id uuid NULL;
CREATE INDEX record_entries_copied_from_idx ON record_entries (copied_from_entry_id);

-- Temporary ZIP exports.
CREATE TABLE export_jobs (
  id uuid PRIMARY KEY,
  user_id uuid NOT NULL REFERENCES users(id) ON DELETE CASCADE,
  project_id uuid NULL REFERENCES projects(id) ON DELETE SET NULL,
  file_name text NOT NULL,
  filters jsonb NOT NULL DEFAULT '{}',
  status text NOT NULL DEFAULT 'ready',
  data bytea NOT NULL,
  size_bytes bigint NOT NULL,
  created_at timestamptz NOT NULL DEFAULT now(),
  expires_at timestamptz NOT NULL,
  CHECK (status IN ('ready', 'deleted'))
);
CREATE INDEX export_jobs_user_created_idx ON export_jobs (user_id, created_at DESC);

-- Reports and attachments can carry tags as well.
ALTER TABLE tag_links DROP CONSTRAINT tag_links_entity_type_check;
ALTER TABLE tag_links
  ADD CONSTRAINT tag_links_entity_type_check CHECK (
    entity_type IN (
      'project', 'stage', 'goal', 'task', 'record_entry', 'kb_document',
      'analysis_report', 'attachment'
    )
  );
