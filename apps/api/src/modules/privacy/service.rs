use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects;
use crate::shared::error::ServiceError;
use crate::shared::id::new_id;

use super::model::{
    AccountAiSettings, PrivacyGrant, ProjectPrivacy, UpdateAccountAiSettingsRequest,
};
use super::repo;

pub const INTERNAL_AI: &str = "internal_ai";
pub const EXTERNAL_AI: &str = "external_ai";

fn validate_purpose(purpose: Option<&str>) -> Result<&'static str, ServiceError> {
    match purpose {
        Some(INTERNAL_AI) => Ok(INTERNAL_AI),
        Some(EXTERNAL_AI) => Ok(EXTERNAL_AI),
        _ => Err(ServiceError::validation(
            "purpose",
            "purpose 须为 internal_ai 或 external_ai",
        )),
    }
}

pub async fn get_account_ai_settings(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<AccountAiSettings, ServiceError> {
    let (allow_internal_ai, allow_external_ai) = repo::account_ai_settings(pool, user_id).await?;
    Ok(AccountAiSettings {
        allow_internal_ai,
        allow_external_ai,
    })
}

pub async fn update_account_ai_settings(
    pool: &PgPool,
    user_id: Uuid,
    request: UpdateAccountAiSettingsRequest,
) -> Result<AccountAiSettings, ServiceError> {
    if request.allow_internal_ai.is_none() && request.allow_external_ai.is_none() {
        return Err(ServiceError::validation("body", "至少需要修改一个字段"));
    }
    let current = repo::account_ai_settings(pool, user_id).await?;
    let allow_internal = request.allow_internal_ai.unwrap_or(current.0);
    let allow_external = request.allow_external_ai.unwrap_or(current.1);
    let (allow_internal, allow_external) =
        repo::upsert_account_ai_settings(pool, user_id, allow_internal, allow_external, Utc::now())
            .await?;
    Ok(AccountAiSettings {
        allow_internal_ai: allow_internal,
        allow_external_ai: allow_external,
    })
}

async fn require_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<(), ServiceError> {
    if projects::fetch_project_ref(pool, user_id, project_id)
        .await?
        .is_none()
    {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

pub async fn get_project_privacy(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<ProjectPrivacy, ServiceError> {
    require_project(pool, user_id, project_id).await?;
    let level = repo::project_level(pool, user_id, project_id)
        .await?
        .unwrap_or_else(|| "p2".to_owned());
    let grants = repo::list_grants(pool, user_id, project_id).await?;
    let audit = repo::fetch_audit(pool, user_id, project_id, 30).await?;
    Ok(ProjectPrivacy {
        project_id,
        level,
        grants,
        audit,
    })
}

pub async fn set_project_privacy(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    level: Option<&str>,
) -> Result<ProjectPrivacy, ServiceError> {
    require_project(pool, user_id, project_id).await?;
    let level = match level {
        Some("p0") => "p0",
        Some("p1") => "p1",
        Some("p2") => "p2",
        _ => {
            return Err(ServiceError::validation("level", "level 须为 p0、p1 或 p2"));
        }
    };
    repo::upsert_project_level(pool, user_id, project_id, level, Utc::now()).await?;
    repo::insert_audit(
        pool,
        user_id,
        Some(project_id),
        "privacy_level_changed",
        Some("project"),
        Some(project_id),
        "user",
        serde_json::json!({ "level": level }),
        Utc::now(),
    )
    .await?;
    get_project_privacy(pool, user_id, project_id).await
}

pub async fn grant_project_privacy(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    purpose: Option<&str>,
) -> Result<PrivacyGrant, ServiceError> {
    require_project(pool, user_id, project_id).await?;
    let purpose = validate_purpose(purpose)?;
    if repo::active_grant_exists(pool, user_id, project_id, purpose).await? {
        return Err(ServiceError::conflict(
            "privacy_already_granted",
            "该项目已存在同用途的有效授权",
        ));
    }
    let id = new_id();
    let now = Utc::now();
    repo::insert_grant(pool, id, user_id, project_id, purpose, now)
        .await
        .map_err(|error| {
            if crate::shared::error::is_unique_violation(&error) {
                ServiceError::conflict("privacy_already_granted", "该项目已存在同用途的有效授权")
            } else {
                ServiceError::Database(error)
            }
        })?;
    repo::insert_audit(
        pool,
        user_id,
        Some(project_id),
        "privacy_granted",
        Some("project"),
        Some(project_id),
        "user",
        serde_json::json!({ "purpose": purpose }),
        now,
    )
    .await?;
    Ok(PrivacyGrant {
        id,
        project_id,
        purpose: purpose.to_owned(),
        field_scope: "all".to_owned(),
        granted_at: now,
        revoked_at: None,
    })
}

pub async fn revoke_project_privacy(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    grant_id: Uuid,
) -> Result<(), ServiceError> {
    require_project(pool, user_id, project_id).await?;
    let now = Utc::now();
    if !repo::revoke_grant(pool, user_id, project_id, grant_id, now).await? {
        return Err(ServiceError::NotFound);
    }
    repo::insert_audit(
        pool,
        user_id,
        Some(project_id),
        "privacy_revoked",
        Some("project"),
        Some(project_id),
        "user",
        serde_json::json!({ "grantId": grant_id }),
        now,
    )
    .await?;
    Ok(())
}

pub async fn ensure_ai_allowed(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    external: bool,
) -> Result<(), ServiceError> {
    require_project(pool, user_id, project_id).await?;
    ensure_ai_allowed_for_existing_project(pool, user_id, project_id, external).await
}

/// Same check as [`ensure_ai_allowed`] without re-checking project existence.
pub async fn ensure_ai_allowed_for_existing_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    external: bool,
) -> Result<(), ServiceError> {
    let (allow_internal, allow_external) = repo::account_ai_settings(pool, user_id).await?;
    if external && !allow_external {
        return Err(ServiceError::forbidden("当前账户已关闭外部 AI 服务"));
    }
    if !external && !allow_internal {
        return Err(ServiceError::forbidden("当前账户已关闭内部 AI 服务"));
    }
    let level = repo::project_level(pool, user_id, project_id)
        .await?
        .unwrap_or_else(|| "p2".to_owned());
    match level.as_str() {
        "p0" => Err(ServiceError::conflict(
            "ai_privacy_blocked",
            "P0 项目数据禁止参与 AI 处理",
        )),
        "p1" => {
            let purpose = if external { EXTERNAL_AI } else { INTERNAL_AI };
            if repo::active_grant_exists(pool, user_id, project_id, purpose).await? {
                Ok(())
            } else {
                Err(ServiceError::conflict(
                    "ai_privacy_required",
                    "P1 项目需要先显式授权该用途的 AI 读取",
                ))
            }
        }
        _ => Ok(()),
    }
}

pub async fn is_ai_allowed(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    external: bool,
) -> Result<bool, ServiceError> {
    match ensure_ai_allowed_for_existing_project(pool, user_id, project_id, external).await {
        Ok(()) => Ok(true),
        Err(ServiceError::Forbidden(_) | ServiceError::Conflict { .. }) => Ok(false),
        Err(error) => Err(error),
    }
}

#[allow(clippy::too_many_arguments)]
pub async fn log_audit(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
    action: &str,
    object_type: Option<&str>,
    object_id: Option<Uuid>,
    actor: &str,
    detail: serde_json::Value,
) -> Result<(), ServiceError> {
    repo::insert_audit(
        pool,
        user_id,
        project_id,
        action,
        object_type,
        object_id,
        actor,
        detail,
        Utc::now(),
    )
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_purposes() {
        assert_eq!(validate_purpose(Some("internal_ai")).unwrap(), INTERNAL_AI);
        assert_eq!(validate_purpose(Some("external_ai")).unwrap(), EXTERNAL_AI);
        assert!(validate_purpose(None).is_err());
        assert!(validate_purpose(Some("other")).is_err());
    }
}
