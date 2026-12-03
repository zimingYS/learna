-- M09 Phase 2：成果附件
--
-- 依据 ERD V1.2 §5.8；ADR-025（附件规格的 v1 临时口径）。
-- 对象存储只保存文件；DB 只保存 storage_key 与元数据。删除成果时附件行级联删除，
-- 对象清理由后台任务处理（v1 不做引用计数）。

CREATE TABLE artifact_assets
(
    id           UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    artifact_id  UUID         NOT NULL,
    asset_role   VARCHAR(20)  NOT NULL,
    storage_key  TEXT         NOT NULL,
    file_name    VARCHAR(255),
    mime_type    VARCHAR(120),
    size_bytes   BIGINT       NOT NULL,
    sequence_no  SMALLINT     NOT NULL,
    created_at   TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT fk_artifact_assets_artifact
        FOREIGN KEY (artifact_id) REFERENCES artifacts (id) ON DELETE CASCADE,
    CONSTRAINT ck_artifact_assets_role
        CHECK (asset_role IN ('screenshot', 'document', 'audio', 'video', 'archive', 'other')),
    CONSTRAINT ck_artifact_assets_size
        CHECK (size_bytes >= 0),
    CONSTRAINT ck_artifact_assets_sequence
        CHECK (sequence_no >= 1),
    CONSTRAINT uq_artifact_assets_sequence
        UNIQUE (artifact_id, sequence_no)
);

CREATE INDEX idx_artifact_assets_artifact
    ON artifact_assets (artifact_id, sequence_no);
