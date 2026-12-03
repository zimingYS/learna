-- M12-B AI 对话基础设施
-- 会话与消息持久化；对话与「AI 建议收件箱」是两个实体，不合并。
-- 不建工具/提案表：M12-C/D 再按实际需要扩展，避免空表。

CREATE TABLE ai_conversations
(
    id              UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    owner_id        UUID        NOT NULL
        CONSTRAINT fk_ai_conversations_owner REFERENCES users (id) ON DELETE CASCADE,
    -- 项目页调起时记录上下文；删除项目不删除对话，只解除关联
    project_id      UUID
        CONSTRAINT fk_ai_conversations_project
            REFERENCES learning_projects (id) ON DELETE SET NULL,
    title           TEXT        NOT NULL DEFAULT '新对话',
    last_message_at TIMESTAMPTZ,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);

CREATE INDEX idx_ai_conversations_owner_activity
    ON ai_conversations (owner_id, COALESCE(last_message_at, updated_at) DESC);

CREATE TABLE ai_messages
(
    id              UUID        PRIMARY KEY DEFAULT gen_random_uuid(),
    conversation_id UUID        NOT NULL
        CONSTRAINT fk_ai_messages_conversation
            REFERENCES ai_conversations (id) ON DELETE CASCADE,
    role            VARCHAR(20) NOT NULL,
    content         TEXT        NOT NULL,
    created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),

    CONSTRAINT ck_ai_messages_role CHECK (role IN ('user', 'assistant'))
);

CREATE INDEX idx_ai_messages_conversation_created
    ON ai_messages (conversation_id, created_at, id);
