use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use sqlx::types::Json;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct MaterialRef {
    pub kind: String,
    pub id: Uuid,
    pub title: String,
    pub project_id: Option<Uuid>,
    pub version: Option<i32>,
    pub location: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MaterialRefInput {
    pub kind: String,
    pub id: Uuid,
    #[serde(default)]
    pub location: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
#[serde(rename_all = "camelCase")]
pub struct QuestionAttempt {
    pub id: Uuid,
    pub note: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
pub struct QuestionRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub task_id: Option<Uuid>,
    pub task_title: Option<String>,
    pub question: String,
    pub attempted_methods: String,
    pub status: String,
    pub answer_explanation: String,
    pub verification_question: String,
    pub verification_note: String,
    pub material_refs: Json<Vec<MaterialRef>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub task_id: Option<Uuid>,
    pub task_title: Option<String>,
    pub question: String,
    pub attempted_methods: String,
    pub status: String,
    pub answer_explanation: String,
    pub verification_question: String,
    pub verification_note: String,
    pub material_refs: Vec<MaterialRef>,
    pub attempts: Vec<QuestionAttempt>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub resolved_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, FromRow)]
pub struct AbilityEvidenceRow {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub task_id: Option<Uuid>,
    pub question_id: Option<Uuid>,
    pub kind: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AbilityEvidence {
    pub id: Uuid,
    pub project_id: Uuid,
    pub project_name: String,
    pub task_id: Option<Uuid>,
    pub question_id: Option<Uuid>,
    pub kind: String,
    pub description: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QaOverview {
    pub questions: Vec<Question>,
    pub evidence: Vec<AbilityEvidence>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateQuestionRequest {
    pub project_id: Option<Uuid>,
    pub task_id: Option<Uuid>,
    pub question: Option<String>,
    #[serde(default)]
    pub attempted_methods: Option<String>,
    #[serde(default)]
    pub material_refs: Option<Vec<MaterialRefInput>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddQuestionAttemptRequest {
    pub note: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateQuestionMaterialsRequest {
    pub refs: Option<Vec<MaterialRefInput>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResolveQuestionRequest {
    pub answer_explanation: Option<String>,
    #[serde(default)]
    pub verification_question: Option<String>,
    #[serde(default)]
    pub verification_note: Option<String>,
    #[serde(default)]
    pub independently_verified: Option<bool>,
}

#[derive(Debug, FromRow)]
pub struct QuestionLockRow {
    pub project_id: Uuid,
    pub task_id: Option<Uuid>,
    pub status: String,
}

#[derive(Debug, FromRow)]
pub struct KbDocRefRow {
    pub title: String,
    pub project_id: Option<Uuid>,
    pub version: Option<i32>,
}

#[derive(Debug, FromRow)]
pub struct AttachmentRefRow {
    pub file_name: String,
    pub project_id: Option<Uuid>,
}
