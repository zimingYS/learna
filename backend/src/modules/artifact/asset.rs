//! M09 Phase 2：成果附件的登记、读取与删除。
//!
//! 外部对象存储不进事务：先 upload → 再登记数据库；登记失败时尽力删除对象。

use sqlx::PgPool;
use uuid::Uuid;

use super::asset_dto::{ArtifactAssetDto, ArtifactAssetRow};
use super::asset_rules;
use crate::infrastructure::storage::LocalStorage;
use crate::infrastructure::storage::traits::Storage;
use crate::shared::enums::ArtifactAssetRole;
use crate::shared::{AppError, AppResult};

pub async fn list(
    pool: &PgPool,
    owner_id: Uuid,
    artifact_id: Uuid,
) -> AppResult<Vec<ArtifactAssetDto>> {
    ensure_artifact_owned(pool, owner_id, artifact_id).await?;
    let rows = sqlx::query_as::<_, ArtifactAssetRow>(
        "SELECT id, artifact_id, asset_role, storage_key, file_name, mime_type, size_bytes, \
                sequence_no, created_at \
         FROM artifact_assets WHERE artifact_id = $1 ORDER BY sequence_no",
    )
    .bind(artifact_id)
    .fetch_all(pool)
    .await?;

    rows.into_iter().map(ArtifactAssetDto::try_from).collect()
}

#[allow(clippy::too_many_arguments)]
pub async fn upload(
    pool: &PgPool,
    storage: &LocalStorage,
    owner_id: Uuid,
    artifact_id: Uuid,
    file_name: Option<String>,
    mime_type: String,
    requested_role: Option<&str>,
    data: Vec<u8>,
) -> AppResult<ArtifactAssetDto> {
    asset_rules::validate_size(data.len())?;
    asset_rules::validate_mime(&mime_type)?;
    let file_name = asset_rules::normalize_file_name(file_name.as_deref())?;
    let role = asset_rules::role_for_mime(&mime_type, requested_role)?;

    ensure_artifact_owned(pool, owner_id, artifact_id).await?;

    let extension = asset_rules::extension_for_mime(&mime_type);
    let storage_key = format!(
        "artifacts/{owner_id}/{artifact_id}/{}.{}",
        Uuid::new_v4(),
        extension
    );
    let size_bytes = data.len() as i64;
    let stored_key = storage.put(&storage_key, data).await?;

    let insert = insert_asset(
        pool,
        artifact_id,
        role,
        &stored_key,
        file_name.as_deref(),
        Some(&mime_type),
        size_bytes,
    )
    .await;

    match insert {
        Ok(row) => ArtifactAssetDto::try_from(row),
        Err(error) => {
            if let Err(clean_error) = storage.delete(&stored_key).await {
                tracing::warn!(storage_key = %stored_key, error = %clean_error, "附件登记失败后清理对象失败");
            }
            Err(error)
        }
    }
}

async fn insert_asset(
    pool: &PgPool,
    artifact_id: Uuid,
    role: ArtifactAssetRole,
    storage_key: &str,
    file_name: Option<&str>,
    mime_type: Option<&str>,
    size_bytes: i64,
) -> AppResult<ArtifactAssetRow> {
    let mut tx = pool.begin().await?;
    let sequence_no: i16 = sqlx::query_scalar(
        "SELECT (COALESCE(MAX(sequence_no), 0) + 1)::smallint \
         FROM artifact_assets WHERE artifact_id = $1",
    )
    .bind(artifact_id)
    .fetch_one(&mut *tx)
    .await?;

    let row = sqlx::query_as::<_, ArtifactAssetRow>(
        "INSERT INTO artifact_assets \
         (artifact_id, asset_role, storage_key, file_name, mime_type, size_bytes, sequence_no) \
         VALUES ($1, $2, $3, $4, $5, $6, $7) \
         RETURNING id, artifact_id, asset_role, storage_key, file_name, mime_type, size_bytes, \
                   sequence_no, created_at",
    )
    .bind(artifact_id)
    .bind(role.as_str())
    .bind(storage_key)
    .bind(file_name)
    .bind(mime_type)
    .bind(size_bytes)
    .bind(sequence_no)
    .fetch_one(&mut *tx)
    .await
    .map_err(|e| AppError::Internal(format!("insert artifact asset: {e}")))?;

    tx.commit().await?;
    Ok(row)
}

pub async fn download(
    pool: &PgPool,
    storage: &LocalStorage,
    owner_id: Uuid,
    artifact_id: Uuid,
    asset_id: Uuid,
) -> AppResult<(Vec<u8>, String, Option<String>)> {
    let row = sqlx::query_as::<_, (String, Option<String>, Option<String>)>(
        "SELECT aa.storage_key, aa.file_name, aa.mime_type \
         FROM artifact_assets aa \
         JOIN artifacts a ON a.id = aa.artifact_id \
         WHERE aa.id = $1 AND aa.artifact_id = $2 AND a.owner_id = $3",
    )
    .bind(asset_id)
    .bind(artifact_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("附件不存在".to_string()))?;

    let data = storage.get(&row.0).await?;
    Ok((
        data,
        row.2
            .unwrap_or_else(|| "application/octet-stream".to_string()),
        row.1,
    ))
}

pub async fn delete(
    pool: &PgPool,
    storage: &LocalStorage,
    owner_id: Uuid,
    artifact_id: Uuid,
    asset_id: Uuid,
) -> AppResult<()> {
    let row = sqlx::query_as::<_, (String,)>(
        "SELECT aa.storage_key \
         FROM artifact_assets aa \
         JOIN artifacts a ON a.id = aa.artifact_id \
         WHERE aa.id = $1 AND aa.artifact_id = $2 AND a.owner_id = $3",
    )
    .bind(asset_id)
    .bind(artifact_id)
    .bind(owner_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("附件不存在".to_string()))?;

    sqlx::query("DELETE FROM artifact_assets WHERE id = $1 AND artifact_id = $2")
        .bind(asset_id)
        .bind(artifact_id)
        .execute(pool)
        .await?;

    if let Err(error) = storage.delete(&row.0).await {
        tracing::warn!(storage_key = %row.0, error = %error, "删除附件后清理对象失败");
    }
    Ok(())
}

async fn ensure_artifact_owned(pool: &PgPool, owner_id: Uuid, artifact_id: Uuid) -> AppResult<()> {
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM artifacts WHERE id = $1 AND owner_id = $2)",
    )
    .bind(artifact_id)
    .bind(owner_id)
    .fetch_one(pool)
    .await?;
    if !exists {
        return Err(AppError::NotFound("成果不存在".to_string()));
    }
    Ok(())
}
