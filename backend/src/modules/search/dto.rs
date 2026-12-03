//! 全局搜索 DTO。

use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: String,
    pub limit: Option<i64>,
}

impl SearchQuery {
    pub fn limit_per_kind(&self) -> i64 {
        self.limit.unwrap_or(8).clamp(1, 20)
    }
}

#[derive(Debug, Serialize)]
pub struct SearchItem {
    /// project / task / content / review
    pub kind: String,
    pub id: Uuid,
    pub title: String,
    pub subtitle: Option<String>,
    pub project_id: Option<Uuid>,
    pub project_name: Option<String>,
    /// 前端直接跳转的站内路径
    pub route: String,
}

#[derive(Debug, Serialize)]
pub struct SearchResultData {
    pub query: String,
    pub items: Vec<SearchItem>,
    pub total: i64,
}
