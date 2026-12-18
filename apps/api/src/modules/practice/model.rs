use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

pub const FSRS_VERSION: &str = "fsrs-4.5";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Question {
    pub id: Uuid,
    pub project_id: Option<Uuid>,
    pub knowledge_point_id: Option<Uuid>,
    pub question_type: String,
    pub body: String,
    pub options: Vec<String>,
    pub difficulty: i16,
    pub scoring_rubric: Option<String>,
    pub source: String,
    pub status: String,
    pub has_card: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionDetail {
    #[serde(flatten)]
    pub question: Question,
    pub answer: Option<Value>,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionList {
    pub items: Vec<Question>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateQuestionRequest {
    pub project_id: Option<Uuid>,
    pub knowledge_point_id: Option<Uuid>,
    pub question_type: Option<String>,
    pub body: Option<String>,
    pub options: Option<Vec<String>>,
    pub answer: Option<Value>,
    pub explanation: Option<String>,
    pub difficulty: Option<i16>,
    pub scoring_rubric: Option<String>,
    pub source: Option<String>,
    pub status: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateQuestionRequest {
    pub project_id: Option<Option<Uuid>>,
    pub knowledge_point_id: Option<Option<Uuid>>,
    pub question_type: Option<String>,
    pub body: Option<String>,
    pub options: Option<Vec<String>>,
    pub answer: Option<Value>,
    pub explanation: Option<String>,
    pub difficulty: Option<i16>,
    pub scoring_rubric: Option<Option<String>>,
    pub status: Option<String>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct Card {
    pub id: Uuid,
    pub question_id: Uuid,
    pub project_id: Option<Uuid>,
    pub knowledge_point_id: Option<Uuid>,
    pub kind: String,
    pub state: String,
    pub due_date: NaiveDate,
    pub stability: f64,
    pub difficulty: f64,
    pub elapsed_days: f64,
    pub scheduled_days: f64,
    pub reps: i32,
    pub lapses: i32,
    pub last_reviewed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateCardRequest {
    pub question_id: Option<Uuid>,
    pub kind: Option<String>,
    pub project_id: Option<Option<Uuid>>,
    pub knowledge_point_id: Option<Option<Uuid>>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptRequest {
    pub answer: Option<Value>,
    pub rating: Option<i16>,
    pub duration_seconds: Option<i32>,
    pub score_percent: Option<f64>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct QuestionFeedback {
    pub correct: Option<bool>,
    pub score_percent: Option<f64>,
    pub answer: Option<Value>,
    pub explanation: String,
    pub rating: Option<i16>,
    pub status: String,
    pub evidence_id: Option<Uuid>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AttemptResponse {
    pub attempt_id: Uuid,
    pub question_id: Uuid,
    pub feedback: QuestionFeedback,
    pub card: Option<Card>,
    pub next_due_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewCard {
    #[serde(flatten)]
    pub card: Card,
    pub question: Question,
    pub overdue_days: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewQueue {
    pub card_id: Uuid,
    pub question: Question,
    pub kind: String,
    pub state: String,
    pub due_date: NaiveDate,
    pub overdue_days: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewQueueResponse {
    pub today: NaiveDate,
    pub due_count: i64,
    pub overdue_count: i64,
    pub new_available: i64,
    pub due: Vec<ReviewQueue>,
    pub new_cards: Vec<ReviewQueue>,
    pub settings: ReviewSettings,
    pub estimated_minutes: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReviewCatchupResponse {
    pub today: NaiveDate,
    pub backlog_count: i64,
    pub suggested_daily_limit: i32,
    pub items: Vec<ReviewQueue>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ReviewSettings {
    pub desired_retention: f64,
    pub new_cards_per_day: i32,
    pub reviews_per_day: i32,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateReviewSettingsRequest {
    pub desired_retention: Option<f64>,
    pub new_cards_per_day: Option<i32>,
    pub reviews_per_day: Option<i32>,
}

#[derive(Debug, Clone, Serialize, sqlx::FromRow)]
#[serde(rename_all = "camelCase")]
pub struct ProjectReviewSettings {
    pub project_id: Uuid,
    pub new_cards_per_day: Option<i32>,
    pub reviews_per_day: Option<i32>,
    pub effective_new_cards_per_day: i32,
    pub effective_reviews_per_day: i32,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateProjectReviewSettingsRequest {
    pub new_cards_per_day: Option<Option<i32>>,
    pub reviews_per_day: Option<Option<i32>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WrongQuestion {
    pub question_id: Uuid,
    pub question: Question,
    pub status: String,
    pub wrong_count: i32,
    pub first_wrong_at: Option<DateTime<Utc>>,
    pub last_wrong_at: Option<DateTime<Utc>>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WrongQuestionList {
    pub items: Vec<WrongQuestion>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateWrongQuestionRequest {
    pub status: Option<String>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportQuestion {
    pub question_type: String,
    pub body: String,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub answer: Option<Value>,
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub difficulty: Option<i16>,
    #[serde(default)]
    pub scoring_rubric: Option<String>,
    #[serde(default)]
    pub knowledge_point_name: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportQuestionsRequest {
    pub project_id: Option<Uuid>,
    pub format: Option<String>,
    pub payload: Option<String>,
    pub items: Option<Vec<ImportQuestion>>,
    pub dry_run: Option<bool>,
    pub confirm: Option<bool>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportPreview {
    pub total: usize,
    pub valid: usize,
    pub duplicates: usize,
    pub invalid: usize,
    pub errors: Vec<String>,
    pub imported: usize,
    pub dry_run: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResponse {
    pub schema_version: i32,
    pub format: String,
    pub content: String,
}

fn _assert_send<T: Send>() {}
