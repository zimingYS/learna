//! 横切审计写入（不占模块号）。
//!
//! 审计行没有指向业务表 / users 的外键：项目 purge 或账号注销后必须仍然保留。
//! `record` 接受业务事务，保证审计与业务变更同提交、同回滚（模块设计 README §6.4）。

use serde_json::Value;
use sqlx::{Postgres, Transaction};
use uuid::Uuid;

use crate::shared::{AppError, AppResult};

pub const ACTION_PROJECT_PURGE: &str = "project.purge";
pub const ACTION_PROJECT_EXTEND_DEADLINE: &str = "project.extend_deadline";
pub const ACTION_PROPOSAL_APPLY: &str = "proposal.apply";
pub const ACTION_ACCOUNT_DELETE: &str = "account.delete";

/// 一条待写入的审计事件。
pub struct AuditEvent<'a> {
    pub actor_id: Uuid,
    pub action: &'a str,
    pub target_type: &'a str,
    pub target_id: Option<Uuid>,
    pub metadata: Value,
    pub request_id: &'a str,
}

/// 在业务事务内写审计；调用方负责 commit / rollback。
pub async fn record(tx: &mut Transaction<'_, Postgres>, event: AuditEvent<'_>) -> AppResult<()> {
    sqlx::query(
        "INSERT INTO audit_events \
         (actor_id, action, target_type, target_id, metadata, request_id) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(event.actor_id)
    .bind(event.action)
    .bind(event.target_type)
    .bind(event.target_id)
    .bind(&event.metadata)
    .bind(event.request_id)
    .execute(&mut **tx)
    .await
    .map_err(|e| AppError::Internal(format!("write audit event: {e}")))?;
    Ok(())
}
