-- M12-A 用户级 AI 服务配置
-- 依据：PRD §14（AI 能力与密钥管理）；ADR：用户可自选 provider / base_url / key / model。
-- 一人一条配置（owner_id 主键），密钥仅存密文与末四位，明文永不落库。

CREATE TABLE user_ai_configs
(
    owner_id           UUID         PRIMARY KEY
        CONSTRAINT fk_user_ai_configs_owner
            REFERENCES users (id) ON DELETE CASCADE,
    provider           VARCHAR(40)  NOT NULL DEFAULT 'openai_compatible',
    base_url           TEXT         NOT NULL,
    model              VARCHAR(120) NOT NULL,
    -- base64(nonce || AES-256-GCM ciphertext)；主密钥来自 ENCRYPTION_MASTER_KEY
    api_key_ciphertext TEXT         NOT NULL,
    -- 仅供设置页脱敏展示，不足以还原密钥
    api_key_last4      VARCHAR(8)   NOT NULL,
    last_tested_at     TIMESTAMPTZ,
    last_test_ok       BOOLEAN,
    created_at         TIMESTAMPTZ  NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ  NOT NULL DEFAULT now(),

    CONSTRAINT ck_user_ai_configs_provider
        CHECK (provider IN ('openai_compatible', 'deepseek', 'openai', 'custom'))
);
