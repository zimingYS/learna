//! M12-A 用户级 AI 配置的对外契约与对内（Python）报文。

use serde::{Deserialize, Serialize};
use sqlx::types::chrono::{DateTime, Utc};

use crate::modules::ai_config::rules;

// ==================== 取数行结构 ====================

#[derive(Debug, sqlx::FromRow)]
pub struct AiConfigRow {
    pub provider: String,
    pub base_url: String,
    pub model: String,
    pub api_key_ciphertext: String,
    pub api_key_last4: String,
    pub last_tested_at: Option<DateTime<Utc>>,
    pub last_test_ok: Option<bool>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

// ==================== 对外：浏览器 → Rust ====================

/// 配置状态（脱敏）。未配置时 `configured = false`，其余字段为 `None`。
#[derive(Debug, Serialize)]
pub struct AiConfigData {
    pub configured: bool,
    pub provider: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub has_key: bool,
    /// `••••••abcd` 形式，绝不含明文
    pub api_key_masked: Option<String>,
    pub last_tested_at: Option<DateTime<Utc>>,
    pub last_test_ok: Option<bool>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl AiConfigData {
    pub fn empty() -> Self {
        Self {
            configured: false,
            provider: None,
            base_url: None,
            model: None,
            has_key: false,
            api_key_masked: None,
            last_tested_at: None,
            last_test_ok: None,
            updated_at: None,
        }
    }

    pub fn from_row(row: AiConfigRow) -> Self {
        Self {
            configured: true,
            provider: Some(row.provider),
            base_url: Some(row.base_url),
            model: Some(row.model),
            has_key: true,
            api_key_masked: Some(rules::mask(&row.api_key_last4)),
            last_tested_at: row.last_tested_at,
            last_test_ok: row.last_test_ok,
            updated_at: Some(row.updated_at),
        }
    }
}

/// 保存配置请求。`api_key` 留空表示沿用已保存的密钥（编辑非密钥字段时）。
#[derive(Debug, Deserialize)]
pub struct UpsertAiConfigRequest {
    pub provider: Option<String>,
    pub base_url: String,
    pub model: String,
    pub api_key: Option<String>,
}

/// 连接测试请求。字段留空表示沿用已保存值；全部留空则测试已保存配置。
#[derive(Debug, Deserialize)]
pub struct TestAiConfigRequest {
    pub provider: Option<String>,
    pub base_url: Option<String>,
    pub model: Option<String>,
    pub api_key: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct TestAiConfigData {
    pub ok: bool,
    pub model: Option<String>,
    pub latency_ms: Option<i64>,
    /// 失败原因（脱敏，不含密钥）
    pub reason: Option<String>,
}

// ==================== 对内：Python → Rust ====================

/// 只声明 `data`，Python 信封其余字段默认忽略（与 ai_task 一致）
#[derive(Debug, Deserialize)]
pub struct PythonEnvelope<T> {
    pub data: Option<T>,
}

#[derive(Debug, Deserialize)]
pub struct PythonLlmTestData {
    pub ok: bool,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub latency_ms: Option<i64>,
    #[serde(default)]
    pub reason: Option<String>,
}
