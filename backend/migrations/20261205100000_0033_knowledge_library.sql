-- 个人知识库（LearningCollection）域：知识库 / 多级目录节点 / 学习资料 / 项目关联
--
-- 四层对象刻意分表，避免语义合并：
--   learning_collections  知识库（用户级容器，有独立名称、说明、来源、归档状态）
--   collection_nodes      多级目录节点（folder / section，可挂一份 learning_contents 文档）
--   collection_resources  学习资料（link / video / note / 文件对象）
--   learning_contents     学习内容（沿用 M03，可跨知识库/跨项目复用，不复制）
--
-- 关联不复制：project_collections 只是项目与知识库的引用；project_contents 记录具体内容在
-- 项目中的学习上下文，`source_collection_id` 标明它由哪个知识库批量带入，解除时只清理该来源。

CREATE TABLE learning_collections
(
    id          UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    owner_id    UUID        NOT NULL,
    name        VARCHAR(120) NOT NULL,
    description TEXT,
    cover_color VARCHAR(20),
    source      VARCHAR(20) NOT NULL DEFAULT 'manual',
    status      VARCHAR(20) NOT NULL DEFAULT 'active',
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_learning_collections_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_learning_collections_name
        CHECK (length(btrim(name)) BETWEEN 1 AND 120),
    CONSTRAINT ck_learning_collections_description
        CHECK (description IS NULL OR length(description) <= 2000),
    CONSTRAINT ck_learning_collections_cover_color
        CHECK (cover_color IS NULL OR length(cover_color) <= 20),
    CONSTRAINT ck_learning_collections_source
        CHECK (source IN ('manual', 'import', 'ai_confirmed')),
    CONSTRAINT ck_learning_collections_status
        CHECK (status IN ('active', 'archived'))
);

CREATE INDEX idx_learning_collections_owner_status_updated
    ON learning_collections (owner_id, status, updated_at DESC, id DESC);

CREATE TABLE collection_nodes
(
    id            UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    collection_id UUID        NOT NULL,
    owner_id      UUID        NOT NULL,
    parent_id     UUID,
    node_kind     VARCHAR(20) NOT NULL DEFAULT 'section',
    title         VARCHAR(200) NOT NULL,
    content_id    UUID,
    sort_order    INTEGER     NOT NULL DEFAULT 0,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at    TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_collection_nodes_collection
        FOREIGN KEY (collection_id) REFERENCES learning_collections (id) ON DELETE CASCADE,
    CONSTRAINT fk_collection_nodes_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    -- 目录节点整体删除时子目录一并删除；内容本身是独立资产，不受目录删除影响
    CONSTRAINT fk_collection_nodes_parent
        FOREIGN KEY (parent_id) REFERENCES collection_nodes (id) ON DELETE CASCADE,
    -- 内容归档/彻底删除时只解除挂载，不连带删除节点
    CONSTRAINT fk_collection_nodes_content
        FOREIGN KEY (content_id) REFERENCES learning_contents (id) ON DELETE SET NULL,
    CONSTRAINT ck_collection_nodes_kind
        CHECK (node_kind IN ('folder', 'section')),
    CONSTRAINT ck_collection_nodes_title
        CHECK (length(btrim(title)) BETWEEN 1 AND 200),
    CONSTRAINT ck_collection_nodes_sort
        CHECK (sort_order BETWEEN 0 AND 100000),
    CONSTRAINT ck_collection_nodes_parent_self
        CHECK (parent_id IS NULL OR parent_id <> id)
);

CREATE INDEX idx_collection_nodes_collection_parent_sort
    ON collection_nodes (collection_id, parent_id, sort_order, id);

CREATE INDEX idx_collection_nodes_content
    ON collection_nodes (content_id)
    WHERE content_id IS NOT NULL;

CREATE TABLE collection_resources
(
    id            UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    collection_id UUID        NOT NULL,
    node_id       UUID,
    owner_id      UUID        NOT NULL,
    title         VARCHAR(200) NOT NULL,
    resource_type VARCHAR(20) NOT NULL,
    url           VARCHAR(2048),
    description   TEXT,
    storage_key   VARCHAR(512),
    file_name     VARCHAR(255),
    mime_type     VARCHAR(120),
    size_bytes    BIGINT,
    created_at    TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_collection_resources_collection
        FOREIGN KEY (collection_id) REFERENCES learning_collections (id) ON DELETE CASCADE,
    CONSTRAINT fk_collection_resources_node
        FOREIGN KEY (node_id) REFERENCES collection_nodes (id) ON DELETE CASCADE,
    CONSTRAINT fk_collection_resources_owner
        FOREIGN KEY (owner_id) REFERENCES users (id) ON DELETE CASCADE,
    CONSTRAINT ck_collection_resources_title
        CHECK (length(btrim(title)) BETWEEN 1 AND 200),
    CONSTRAINT ck_collection_resources_type
        CHECK (resource_type IN ('link', 'video', 'note', 'file')),
    CONSTRAINT ck_collection_resources_url
        CHECK (url IS NULL OR length(url) <= 2048),
    CONSTRAINT ck_collection_resources_description
        CHECK (description IS NULL OR length(description) <= 2000),
    CONSTRAINT ck_collection_resources_storage_key
        CHECK (storage_key IS NULL OR length(storage_key) <= 512),
    CONSTRAINT ck_collection_resources_size
        CHECK (size_bytes IS NULL OR size_bytes >= 0),
    -- 非文件资料必须有链接；文件资料必须有 storage_key
    CONSTRAINT ck_collection_resources_payload
        CHECK (
            (resource_type IN ('link', 'video') AND url IS NOT NULL)
            OR (resource_type = 'note' AND description IS NOT NULL)
            OR (resource_type = 'file' AND storage_key IS NOT NULL)
        )
);

CREATE INDEX idx_collection_resources_node
    ON collection_resources (node_id, created_at DESC, id DESC);

CREATE INDEX idx_collection_resources_collection
    ON collection_resources (collection_id, created_at DESC, id DESC);

CREATE TABLE project_collections
(
    id            UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id    UUID        NOT NULL,
    collection_id UUID        NOT NULL,
    linked_at     TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT fk_project_collections_project
        FOREIGN KEY (project_id) REFERENCES learning_projects (id) ON DELETE CASCADE,
    CONSTRAINT fk_project_collections_collection
        FOREIGN KEY (collection_id) REFERENCES learning_collections (id) ON DELETE CASCADE,
    CONSTRAINT uq_project_collections_project_collection
        UNIQUE (project_id, collection_id)
);

CREATE INDEX idx_project_collections_collection
    ON project_collections (collection_id, linked_at DESC);

-- 批量关联来源标记：解除知识库与项目关联时只清理这一来源，不误删用户单独加入的项目内容
ALTER TABLE project_contents
    ADD COLUMN source_collection_id UUID;

ALTER TABLE project_contents
    ADD CONSTRAINT fk_project_contents_source_collection
        FOREIGN KEY (source_collection_id) REFERENCES learning_collections (id) ON DELETE SET NULL;

CREATE INDEX idx_project_contents_source_collection
    ON project_contents (source_collection_id)
    WHERE source_collection_id IS NOT NULL;