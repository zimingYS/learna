-- 学习证据文件上传：在原有 note / link / test_result 之外开放 file。
ALTER TABLE learning_evidence
    ADD COLUMN storage_key VARCHAR(512),
    ADD COLUMN file_name   VARCHAR(255),
    ADD COLUMN mime_type   VARCHAR(120),
    ADD COLUMN size_bytes  BIGINT;

ALTER TABLE learning_evidence
    DROP CONSTRAINT ck_learning_evidence_type;

ALTER TABLE learning_evidence
    ADD CONSTRAINT ck_learning_evidence_type
        CHECK (evidence_type IN ('note', 'link', 'test_result', 'file'));

ALTER TABLE learning_evidence
    DROP CONSTRAINT ck_learning_evidence_payload;

ALTER TABLE learning_evidence
    ADD CONSTRAINT ck_learning_evidence_payload
        CHECK (
            (evidence_type IN ('note', 'test_result')
                AND description IS NOT NULL AND length(btrim(description)) > 0)
            OR (evidence_type = 'link'
                AND external_url IS NOT NULL AND length(btrim(external_url)) > 0)
            OR (evidence_type = 'file'
                AND storage_key IS NOT NULL)
        );

ALTER TABLE learning_evidence
    ADD CONSTRAINT ck_learning_evidence_size
        CHECK (size_bytes IS NULL OR size_bytes >= 0);
