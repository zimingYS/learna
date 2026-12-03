use crate::shared::{AppError, AppResult};
use serde::Serialize;
use serde::de::DeserializeOwned;
use std::time::Duration;
use tracing::log::debug;
use tracing::warn;

/// 内部 AI 服务调用超时。
///
/// 必须大于 ai-service 侧的模型超时（默认 60s），否则会出现「模型还在生成、
/// Rust 已经放弃」的假失败。90s 给模型留 30s 余量的同时，也远小于前端 100s。
const REQUEST_TIMEOUT_SECONDS: u64 = 90;

/// 上游错误体保留长度：够定位，又不至于把整页 HTML 塞进日志
const ERROR_BODY_LIMIT: usize = 200;

/// 单次调用的用户级 LLM 配置覆盖。
///
/// 明文 key 只在本次请求的内存与内部请求头中短暂存在，ai-service 用完即弃、不落库。
#[derive(Debug, Clone)]
pub struct LlmOverride {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

/// 内部AI服务客户端
#[derive(Clone)]
pub struct AiClient {
    pub base_url: String,
    pub token: Option<String>,
    pub http: reqwest::Client,
}

impl AiClient {
    pub fn new(base_url: String, token: Option<String>) -> AppResult<Self> {
        let base_url = base_url.trim_end_matches('/').to_string();
        if base_url.is_empty() {
            return Err(AppError::Internal(
                "ai-service base_url is empty".to_string(),
            ));
        }

        if token.is_none() {
            warn!(
                "AI_SERVICE_TOKEN not configured; ai-service will refuse internal requests \
                 with 503 until it is set"
            );
        }

        let http = reqwest::Client::builder()
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECONDS))
            .build()
            .map_err(|e| {
                AppError::Internal(format!("failed to build ai-service http client: {e}"))
            })?;

        Ok(Self {
            base_url,
            token,
            http,
        })
    }

    pub async fn post_internal<Req: Serialize, Resp: DeserializeOwned>(
        &self,
        path: &str,
        body: &Req,
    ) -> AppResult<Resp> {
        self.post_internal_with_llm(path, body, None).await
    }

    /// 携带当前用户的 LLM 配置调用内部端点；`llm = None` 时回退到 ai-service 全局配置。
    pub async fn post_internal_with_llm<Req: Serialize, Resp: DeserializeOwned>(
        &self,
        path: &str,
        body: &Req,
        llm: Option<&LlmOverride>,
    ) -> AppResult<Resp> {
        let request = self.http.post(self.url(path)).json(body);
        let request = self.authorize(request, path);
        let request = self.with_llm(request, llm);
        self.finish(request, "POST", path).await
    }

    /// 发起流式内部调用，返回未读取的响应体；调用方负责按 SSE 解析。
    pub async fn post_internal_stream_with_llm<Req: Serialize>(
        &self,
        path: &str,
        body: &Req,
        llm: Option<&LlmOverride>,
    ) -> AppResult<reqwest::Response> {
        let request = self.http.post(self.url(path)).json(body);
        let request = self.authorize(request, path);
        let request = self.with_llm(request, llm);
        let resp = request.send().await?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            let truncated: String = text.chars().take(ERROR_BODY_LIMIT).collect();
            let detail = format!("ai-service POST {path} failed: {status} — {truncated}");

            if status == reqwest::StatusCode::SERVICE_UNAVAILABLE {
                return Err(AppError::Unavailable(detail));
            }
            return Err(AppError::Upstream(detail));
        }
        Ok(resp)
    }

    pub async fn get_internal<Resp: DeserializeOwned>(&self, path: &str) -> AppResult<Resp> {
        self.get_internal_with_llm(path, None).await
    }

    pub async fn get_internal_with_llm<Resp: DeserializeOwned>(
        &self,
        path: &str,
        llm: Option<&LlmOverride>,
    ) -> AppResult<Resp> {
        let request = self.http.get(self.url(path));
        let request = self.authorize(request, path);
        let request = self.with_llm(request, llm);
        self.finish(request, "GET", path).await
    }

    fn url(&self, path: &str) -> String {
        format!(
            "{}/{}",
            self.base_url,
            path.trim_end_matches('/').trim_start_matches('/')
        )
    }

    /// 未配置 token 时省略 header 而不是回退到空串：ai-service 侧会明确 503，
    /// 比「发个空 token 换来 401」更容易定位是配置漏了还是凭证错了
    fn authorize(&self, request: reqwest::RequestBuilder, path: &str) -> reqwest::RequestBuilder {
        match &self.token {
            Some(token) => request.header("X-Internal-Token", token),
            None => {
                debug!(
                    "AI_SERVICE_TOKEN not configured, omitting X-Internal-Token for {}",
                    path
                );
                request
            }
        }
    }

    /// 把用户级 LLM 三要素作为内部请求头透传；ai-service 优先用它们，缺省回退全局配置。
    fn with_llm(
        &self,
        request: reqwest::RequestBuilder,
        llm: Option<&LlmOverride>,
    ) -> reqwest::RequestBuilder {
        match llm {
            Some(cfg) => request
                .header("X-LLM-Base-Url", &cfg.base_url)
                .header("X-LLM-Model", &cfg.model)
                .header("X-LLM-Api-Key", &cfg.api_key),
            None => request,
        }
    }

    async fn finish<Resp: DeserializeOwned>(
        &self,
        request: reqwest::RequestBuilder,
        method: &str,
        path: &str,
    ) -> AppResult<Resp> {
        let resp = request.send().await?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.unwrap_or_default();
            let truncated: String = text.chars().take(ERROR_BODY_LIMIT).collect();
            let detail = format!("ai-service {method} {path} failed: {status} — {truncated}");

            // 503 表示「服务在线但能力未就绪」（如 LLM 未配置），与网关故障区分开，
            // 否则调用方与运维会把一行缺失的配置当成网络问题去查
            if status == reqwest::StatusCode::SERVICE_UNAVAILABLE {
                return Err(AppError::Unavailable(detail));
            }

            return Err(AppError::Upstream(detail));
        }

        let resp: Resp = resp.json().await?;
        Ok(resp)
    }
}
