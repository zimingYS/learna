-- 横切审计事件（ERD V1.2 §12 第 12 项的补齐；ADR-030）
--
-- 关键约束：不建指向任何业务表的外键，也不指向 users。
-- 项目 purge 与账号注销会物理删除业务行，审计必须在删除后仍可查询；
-- actor_id / target_id 只存裸 UUID。
--
-- v1 不提供对外查询端点，个人工具直接查库（模块设计 README §6.4）。

CREATE TABLE audit_events
(
    id          UUID PRIMARY KEY     DEFAULT gen_random_uuid(),
    actor_id    UUID         NOT NULL,
    action      VARCHAR(60)  NOT NULL,
    target_type VARCHAR(40)  NOT NULL,
    target_id   UUID,
    metadata    JSONB        NOT NULL DEFAULT '{}'::jsonb,
    request_id  TEXT,
    created_at  TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT ck_audit_events_action
        CHECK (length(btrim(action)) BETWEEN 1 AND 60),
    CONSTRAINT ck_audit_events_target_type
        CHECK (length(btrim(target_type)) BETWEEN 1 AND 40),
    CONSTRAINT ck_audit_events_metadata
        CHECK (jsonb_typeof(metadata) = 'object')
);

CREATE INDEX idx_audit_events_actor_created
    ON audit_events (actor_id, created_at DESC);

CREATE INDEX idx_audit_events_target_created
    ON audit_events (target_type, target_id, created_at DESC);
