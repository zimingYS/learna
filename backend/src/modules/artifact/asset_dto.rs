//! M09 Phase 2：附件元数据 DTO。

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::enums::ArtifactAssetRole;

#[derive(Debug, Clone, sqlx::FromRow)]
pub struct ArtifactAssetRow {
    pub id: Uuid,
    pub artifact_id: Uuid,
    pub asset_role: String,
    pub storage_key: String,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub size_bytes: i64,
    pub sequence_no: i16,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ArtifactAssetListData {
    pub items: Vec<ArtifactAssetDto>,
    pub total: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct ArtifactAssetDto {
    pub id: Uuid,
    pub artifact_id: Uuid,
    pub asset_role: ArtifactAssetRole,
    pub file_name: Option<String>,
    pub mime_type: Option<String>,
    pub size_bytes: i64,
    pub sequence_no: i16,
    pub created_at: DateTime<Utc>,
}

impl TryFrom<ArtifactAssetRow> for ArtifactAssetDto {
    type Error = crate::shared::AppError;

    fn try_from(row: ArtifactAssetRow) -> Result<Self, Self::Error> {
        Ok(Self {
            id: row.id,
            artifact_id: row.artifact_id,
            asset_role: ArtifactAssetRole::parse(&row.asset_role)?,
            file_name: row.file_name,
            mime_type: row.mime_type,
            size_bytes: row.size_bytes,
            sequence_no: row.sequence_no,
            created_at: row.created_at,
        })
    }
}

/// multipart 的 `asset_role` 可选覆盖；缺省按 MIME 推断。
#[derive(Debug, Clone, Deserialize)]
pub struct UploadAssetForm {
    pub asset_role: Option<String>,
}
