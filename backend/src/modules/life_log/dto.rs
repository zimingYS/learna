//! 生活记录域 DTO：四类记录 / 授权 / 导入。

use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::shared::enums::{ConsentCategory, LifeRecordType, MealType};

#[derive(Debug, Clone, Deserialize)]
pub struct LifeRecordQuery {
    pub r#type: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
    pub page: Option<i64>,
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct RecordTypeQuery {
    pub r#type: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct LifeRecordInput {
    pub record_date: Option<String>,
    pub sleep_start_at: Option<String>,
    pub wake_at: Option<String>,
    pub duration_minutes: Option<i32>,
    pub exercise_type: Option<String>,
    pub distance_meters: Option<i32>,
    pub meal_type: Option<String>,
    pub content: Option<String>,
    pub measured_at: Option<String>,
    pub weight_kg: Option<f64>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifeRecordDto {
    pub id: Uuid,
    pub record_type: LifeRecordType,
    pub record_date: Option<NaiveDate>,
    pub measured_at: Option<DateTime<Utc>>,
    pub sleep_start_at: Option<DateTime<Utc>>,
    pub wake_at: Option<DateTime<Utc>>,
    pub duration_minutes: Option<i32>,
    pub exercise_type: Option<String>,
    pub distance_meters: Option<i32>,
    pub meal_type: Option<MealType>,
    pub content: Option<String>,
    pub weight_kg: Option<f64>,
    pub note: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct LifeRecordListData {
    pub items: Vec<LifeRecordDto>,
    pub total: i64,
}

#[derive(Debug, Clone, Deserialize)]
pub struct UpsertConsentRequest {
    pub granted: bool,
    pub purpose: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConsentItemDto {
    pub category: ConsentCategory,
    pub granted: bool,
    pub purpose: Option<String>,
    pub granted_at: Option<DateTime<Utc>>,
    pub revoked_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ConsentListData {
    pub items: Vec<ConsentItemDto>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportResultDto {
    pub record_type: LifeRecordType,
    pub imported: i64,
}
