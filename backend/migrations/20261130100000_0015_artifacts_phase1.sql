-- M09 实践成果档案（Phase 1）：成果 + 外部链接 + 技能点关联
--
-- 依据 ERD V1.2 §5.8 / §8.2；ADR-014（D-59 ~ D-66）。
-- Phase 1 只建 3 张表：
--   - artifact_assets（附件）依赖存储层，Phase 2 建；
--   - 阶段/里程碑关联无落地路径（completion_rule 不进契约，ADR-007），不建。

CREATE TABLE artifacts
(
    id            UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id      UUID         NOT NULL,
    project_id    UUID         NOT NULL,
    title         VARCHAR(200) NOT NULL,
    description   TEXT,
    artifact_type VARCHAR(30)  NOT NULL,
    created_at    TIMESTAMPTZ  NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT fk_artifacts_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    -- 成果必须归属项目（ERD §5.8）；项目 purge 时成果作为归属根一并删除
    CONSTRAINT fk_artifacts_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE CASCADE,
    CONSTRAINT ck_artifacts_title
        CHECK (length(btrim(title)) BETWEEN 1 AND 200),
    CONSTRAINT ck_artifacts_description
        CHECK (description IS NULL OR length(description) <= 5000),
    CONSTRAINT ck_artifacts_type
        CHECK (artifact_type IN ('code_project', 'running_result', 'design_work',
                                 'writing', 'audio', 'certificate', 'other'))
);

CREATE INDEX idx_artifacts_owner_updated
    ON artifacts (owner_id, updated_at DESC);
CREATE INDEX idx_artifacts_project_updated
    ON artifacts (project_id, updated_at DESC);
CREATE INDEX idx_artifacts_owner_type
    ON artifacts (owner_id, artifact_type);

CREATE TABLE artifact_links
(
    id          UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    artifact_id UUID         NOT NULL,
    link_type   VARCHAR(20)  NOT NULL,
    url         TEXT         NOT NULL,
    title       VARCHAR(200),
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT fk_artifact_links_artifact
        FOREIGN KEY (artifact_id) REFERENCES artifacts (id) ON DELETE CASCADE,
    CONSTRAINT ck_artifact_links_type
        CHECK (link_type IN ('git_repo', 'commit', 'pull_request', 'demo', 'other')),
    -- 只校验 scheme 与长度；可达性由用户自行保证（ERD §5.8 / ADR-014 D-65）
    CONSTRAINT ck_artifact_links_url
        CHECK (length(url) BETWEEN 1 AND 2048 AND url ~ '^https?://'),
    CONSTRAINT ck_artifact_links_title
        CHECK (title IS NULL OR length(btrim(title)) BETWEEN 1 AND 200)
);

CREATE INDEX idx_artifact_links_artifact
    ON artifact_links (artifact_id, created_at);

CREATE TABLE artifact_content_relations
(
    artifact_id  UUID        NOT NULL,
    content_id   UUID        NOT NULL,
    contribution VARCHAR(20) NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),

    PRIMARY KEY (artifact_id, content_id),
    CONSTRAINT fk_artifact_content_relations_artifact
        FOREIGN KEY (artifact_id) REFERENCES artifacts (id) ON DELETE CASCADE,
    -- 内容 purge 的前置条件已保证引用为 0；级联只作兜底（ERD §8.2 判据 3）
    CONSTRAINT fk_artifact_content_relations_content
        FOREIGN KEY (content_id) REFERENCES learning_contents (id) ON DELETE CASCADE,
    CONSTRAINT ck_artifact_content_relations_contribution
        CHECK (contribution IN ('primary', 'supporting'))
);

CREATE INDEX idx_artifact_content_relations_content
    ON artifact_content_relations (content_id, artifact_id);
