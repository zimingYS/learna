//! M12-A 用户级 AI 配置服务：读写、加解密、连接测试。
//!
//! 三条约束：
//! 1. 明文密钥永不落库、永不进响应/日志；库内只存密文与末四位；
//! 2. 保存密钥前必须已配置 `ENCRYPTION_MASTER_KEY`（fail-closed）；
//! 3. 连接测试走 ai-service 真实往返，AI 不可用时核心功能不受影响。

use uuid::Uuid;

use crate::app_state::AppState;
use crate::infrastructure::ai_client::LlmOverride;
use crate::modules::ai_config::dto::{
    AiConfigData, AiConfigRow, PythonEnvelope, PythonLlmTestData, TestAiConfigData,
    TestAiConfigRequest, UpsertAiConfigRequest,
};
use crate::modules::ai_config::{crypto, rules};
use crate::shared::{AppError, AppResult};

const CONFIG_COLUMNS: &str = "provider, base_url, model, api_key_ciphertext, api_key_last4, \
     last_tested_at, last_test_ok, created_at, updated_at";

async fn fetch_row(state: &AppState, owner_id: Uuid) -> AppResult<Option<AiConfigRow>> {
    let sql = format!("SELECT {CONFIG_COLUMNS} FROM user_ai_configs WHERE owner_id = $1");
    sqlx::query_as::<_, AiConfigRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .fetch_optional(&state.db)
        .await
        .map_err(AppError::from)
}

fn master_key(state: &AppState) -> AppResult<&str> {
    state
        .config
        .encryption_master_key
        .as_deref()
        .ok_or_else(|| {
            AppError::Unavailable(
                "服务端未配置加密主密钥（ENCRYPTION_MASTER_KEY），无法安全保存 AI 密钥".to_string(),
            )
        })
}

pub async fn get_config(state: &AppState, owner_id: Uuid) -> AppResult<AiConfigData> {
    Ok(match fetch_row(state, owner_id).await? {
        Some(row) => AiConfigData::from_row(row),
        None => AiConfigData::empty(),
    })
}

pub async fn upsert_config(
    state: &AppState,
    owner_id: Uuid,
    payload: UpsertAiConfigRequest,
) -> AppResult<AiConfigData> {
    let provider = rules::normalize_provider(payload.provider.as_deref())?;
    let base_url = rules::normalize_base_url(&payload.base_url)?;
    let model = rules::normalize_model(&payload.model)?;

    let existing = fetch_row(state, owner_id).await?;

    let (ciphertext, last4) = match payload
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(raw) => {
            let api_key = rules::normalize_api_key(raw)?;
            let cipher = crypto::encrypt(master_key(state)?, &api_key)?;
            (cipher, rules::last4(&api_key))
        }
        // 编辑非密钥字段时沿用旧密文；首次配置必须有 key
        None => {
            let row = existing
                .ok_or_else(|| AppError::Validation("首次配置必须提供 API Key".to_string()))?;
            (row.api_key_ciphertext, row.api_key_last4)
        }
    };

    let sql = format!(
        "INSERT INTO user_ai_configs \
         (owner_id, provider, base_url, model, api_key_ciphertext, api_key_last4) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         ON CONFLICT (owner_id) DO UPDATE SET \
             provider = EXCLUDED.provider, \
             base_url = EXCLUDED.base_url, \
             model = EXCLUDED.model, \
             api_key_ciphertext = EXCLUDED.api_key_ciphertext, \
             api_key_last4 = EXCLUDED.api_key_last4, \
             updated_at = now() \
         RETURNING {CONFIG_COLUMNS}"
    );

    let row = sqlx::query_as::<_, AiConfigRow>(sqlx::AssertSqlSafe(sql))
        .bind(owner_id)
        .bind(provider)
        .bind(base_url)
        .bind(model)
        .bind(ciphertext)
        .bind(last4)
        .fetch_one(&state.db)
        .await?;

    Ok(AiConfigData::from_row(row))
}

pub async fn delete_config(state: &AppState, owner_id: Uuid) -> AppResult<()> {
    sqlx::query("DELETE FROM user_ai_configs WHERE owner_id = $1")
        .bind(owner_id)
        .execute(&state.db)
        .await?;
    Ok(())
}

pub async fn test_config(
    state: &AppState,
    owner_id: Uuid,
    payload: TestAiConfigRequest,
) -> AppResult<TestAiConfigData> {
    let existing = fetch_row(state, owner_id).await?;

    let base_url_override = match payload
        .base_url
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => Some(rules::normalize_base_url(value)?),
        None => None,
    };
    let model_override = match payload
        .model
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => Some(rules::normalize_model(value)?),
        None => None,
    };
    let new_key = match payload
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        Some(value) => Some(rules::normalize_api_key(value)?),
        None => None,
    };

    let base_url = base_url_override
        .or_else(|| existing.as_ref().map(|row| row.base_url.clone()))
        .ok_or_else(|| AppError::Validation("请先填写 Base URL".to_string()))?;
    let model = model_override
        .or_else(|| existing.as_ref().map(|row| row.model.clone()))
        .ok_or_else(|| AppError::Validation("请先填写模型名称".to_string()))?;
    let api_key = match new_key {
        Some(key) => key,
        None => {
            let row = existing
                .as_ref()
                .ok_or_else(|| AppError::Validation("请先填写 API Key".to_string()))?;
            crypto::decrypt(master_key(state)?, &row.api_key_ciphertext)?
        }
    };

    // 只有「测试已保存配置」才记录测试时间/结果；测试新填配置不改动已存状态
    let using_saved = payload.base_url.is_none()
        && payload.model.is_none()
        && payload.api_key.is_none()
        && existing.is_some();

    let override_cfg = LlmOverride {
        base_url,
        api_key,
        model,
    };
    let empty = serde_json::json!({});
    let call = state
        .ai_client
        .post_internal_with_llm::<_, PythonEnvelope<PythonLlmTestData>>(
            "/internal/llm/test",
            &empty,
            Some(&override_cfg),
        )
        .await;

    let data = match call {
        Ok(envelope) => envelope.data.unwrap_or(PythonLlmTestData {
            ok: false,
            model: None,
            latency_ms: None,
            reason: Some("ai-service 未返回测试结果".to_string()),
        }),
        Err(err) => PythonLlmTestData {
            ok: false,
            model: None,
            latency_ms: None,
            reason: Some(sanitize_error(&err)),
        },
    };

    if using_saved {
        sqlx::query(
            "UPDATE user_ai_configs SET last_tested_at = now(), last_test_ok = $2 \
             WHERE owner_id = $1",
        )
        .bind(owner_id)
        .bind(data.ok)
        .execute(&state.db)
        .await?;
    }

    Ok(TestAiConfigData {
        ok: data.ok,
        model: data.model,
        latency_ms: data.latency_ms,
        reason: data.reason,
    })
}

/// 供 ai_task / plan_change / mastery 调用 LLM 前取当前用户的配置覆盖。
/// 未配置返回 `None`（回退到 ai-service 全局配置）；解密失败视为配置损坏。
pub async fn load_override(state: &AppState, owner_id: Uuid) -> AppResult<Option<LlmOverride>> {
    let Some(row) = fetch_row(state, owner_id).await? else {
        return Ok(None);
    };
    let api_key = crypto::decrypt(master_key(state)?, &row.api_key_ciphertext)?;
    Ok(Some(LlmOverride {
        base_url: row.base_url,
        api_key,
        model: row.model,
    }))
}

fn sanitize_error(err: &AppError) -> String {
    match err {
        AppError::Upstream(_) | AppError::Unavailable(_) => {
            "无法连接 AI 服务，请确认服务运行后重试".to_string()
        }
        other => other.to_string(),
    }
}
