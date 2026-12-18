use std::collections::HashSet;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde_json::{Value, json};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::modules::mastery::model::AddEvidenceRequest;
use crate::modules::mastery::service as mastery_service;
use crate::shared::clock::learning_date_in_timezone;
use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;

use super::model::{
    AttemptRequest, AttemptResponse, Card, CreateCardRequest, CreateQuestionRequest,
    ExportResponse, ImportPreview, ImportQuestion, ImportQuestionsRequest, ProjectReviewSettings,
    Question, QuestionDetail, QuestionFeedback, QuestionList, ReviewCatchupResponse, ReviewQueue,
    ReviewQueueResponse, ReviewSettings, UpdateProjectReviewSettingsRequest, UpdateQuestionRequest,
    UpdateReviewSettingsRequest, UpdateWrongQuestionRequest, WrongQuestion, WrongQuestionList,
};

const QUESTION_TYPES: [&str; 9] = [
    "single_choice",
    "multiple_choice",
    "true_false",
    "fill_blank",
    "short_answer",
    "essay",
    "calculation",
    "open",
    "recall",
];
const OBJECTIVE_TYPES: [&str; 4] = [
    "single_choice",
    "multiple_choice",
    "true_false",
    "fill_blank",
];
#[allow(clippy::approx_constant)]
const FSRS_WEIGHTS: [f64; 17] = [
    0.4872, 1.4003, 3.7145, 13.8206, 5.1618, 1.2298, 0.8975, 0.031, 1.6474, 0.1367, 1.0461, 2.1011,
    0.3684, 1.0471, 0.3488, 0.4463, 1.1836,
];
const FSRS_DECAY: f64 = -0.5;
const FSRS_FACTOR: f64 = 0.2345679012345679; // 19 / 81

#[derive(Debug, Clone, FromRow)]
struct QuestionRow {
    id: Uuid,
    project_id: Option<Uuid>,
    knowledge_point_id: Option<Uuid>,
    question_type: String,
    body: String,
    options: Value,
    answer: Option<Value>,
    explanation: String,
    difficulty: i16,
    scoring_rubric: Option<String>,
    source: String,
    status: String,
    has_card: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
struct WrongRow {
    question_id: Uuid,
    status: String,
    wrong_count: i32,
    first_wrong_at: Option<DateTime<Utc>>,
    last_wrong_at: Option<DateTime<Utc>>,
    note: String,
}

fn today_for(timezone: &str) -> NaiveDate {
    learning_date_in_timezone(timezone, Utc::now()).unwrap_or_else(|_| Utc::now().date_naive())
}

fn is_objective(kind: &str) -> bool {
    OBJECTIVE_TYPES.contains(&kind)
}

fn validate_question_type(raw: Option<&str>, default: &str) -> Result<String, ServiceError> {
    let value = raw.unwrap_or(default).trim().to_owned();
    if !QUESTION_TYPES.contains(&value.as_str()) {
        return Err(ServiceError::validation(
            "questionType",
            "题目类型必须为 single_choice、multiple_choice、true_false、fill_blank、short_answer、essay、calculation、open 或 recall",
        ));
    }
    Ok(value)
}

fn validate_bool(value: &Value) -> bool {
    match value {
        Value::Bool(inner) => *inner,
        Value::String(inner) => matches!(
            inner.trim().to_lowercase().as_str(),
            "true" | "t" | "1" | "yes" | "对" | "正确"
        ),
        Value::Number(inner) => inner.as_i64() == Some(1),
        _ => false,
    }
}

fn canonical(value: &Value) -> String {
    match value {
        Value::String(inner) => inner.trim().to_lowercase(),
        Value::Bool(inner) => inner.to_string(),
        Value::Number(inner) => inner.to_string(),
        other => other.to_string().trim().to_lowercase(),
    }
}

fn answers_equal(kind: &str, expected: &Value, submitted: &Value) -> bool {
    match kind {
        "single_choice" => canonical(expected) == canonical(submitted),
        "true_false" => validate_bool(expected) == validate_bool(submitted),
        "multiple_choice" => {
            let left: HashSet<String> = expected
                .as_array()
                .map(|items| items.iter().map(canonical).collect())
                .unwrap_or_default();
            let right: HashSet<String> = submitted
                .as_array()
                .map(|items| items.iter().map(canonical).collect())
                .unwrap_or_default();
            left == right
        }
        "fill_blank" => {
            if let Some(alternatives) = expected.as_array() {
                alternatives
                    .iter()
                    .any(|item| canonical(item) == canonical(submitted))
            } else {
                canonical(expected) == canonical(submitted)
            }
        }
        _ => false,
    }
}

fn options_to_vec(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .map(|item| match item {
                    Value::String(text) => text.clone(),
                    other => other.to_string(),
                })
                .collect()
        })
        .unwrap_or_default()
}

fn question_from_row(row: &QuestionRow) -> Question {
    Question {
        id: row.id,
        project_id: row.project_id,
        knowledge_point_id: row.knowledge_point_id,
        question_type: row.question_type.clone(),
        body: row.body.clone(),
        options: options_to_vec(&row.options),
        difficulty: row.difficulty,
        scoring_rubric: row.scoring_rubric.clone(),
        source: row.source.clone(),
        status: row.status.clone(),
        has_card: row.has_card,
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

async fn ensure_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<(), ServiceError> {
    let exists: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM projects WHERE id = $1 AND user_id = $2")
            .bind(project_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    exists.map(|_| ()).ok_or(ServiceError::NotFound)
}

async fn ensure_knowledge_point(
    pool: &PgPool,
    user_id: Uuid,
    knowledge_point_id: Uuid,
) -> Result<(), ServiceError> {
    let exists: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM knowledge_points WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(knowledge_point_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    exists.map(|_| ()).ok_or(ServiceError::NotFound)
}

fn validate_question_fields(
    kind: &str,
    body: &str,
    options: &[String],
    answer: Option<&Value>,
    difficulty: i16,
    status: &str,
) -> Result<(String, Vec<String>), ServiceError> {
    let body = body.trim();
    if body.is_empty() {
        return Err(ServiceError::validation("body", "题目内容不能为空"));
    }
    if body.chars().count() > 4000 {
        return Err(ServiceError::validation(
            "body",
            "题目内容不能超过 4000 个字符",
        ));
    }
    if options.len() > 20 || options.iter().any(|item| item.chars().count() > 500) {
        return Err(ServiceError::validation(
            "options",
            "选项最多 20 个且每个不超过 500 个字符",
        ));
    }
    if !(1..=3).contains(&difficulty) {
        return Err(ServiceError::validation(
            "difficulty",
            "难度必须在 1 到 3 之间",
        ));
    }
    if !matches!(status, "draft" | "approved" | "rejected") {
        return Err(ServiceError::validation(
            "status",
            "题目状态必须为 draft、approved 或 rejected",
        ));
    }
    if is_objective(kind) && answer.is_none() {
        return Err(ServiceError::validation("answer", "客观题必须提供答案"));
    }
    if matches!(kind, "single_choice" | "multiple_choice") && options.len() < 2 {
        return Err(ServiceError::validation(
            "options",
            "选择题至少需要两个选项",
        ));
    }
    Ok((body.to_owned(), options.to_vec()))
}

async fn fetch_question_row(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
) -> Result<QuestionRow, ServiceError> {
    sqlx::query_as::<_, QuestionRow>(
        "SELECT q.id, q.project_id, q.knowledge_point_id, q.question_type, q.body, q.options, \
         q.answer, q.explanation, q.difficulty, q.scoring_rubric, q.source, q.status, \
         EXISTS (SELECT 1 FROM cards c WHERE c.question_id = q.id) AS has_card, \
         q.created_at, q.updated_at FROM questions q WHERE q.id = $1 AND q.user_id = $2",
    )
    .bind(question_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or(ServiceError::NotFound)
}

pub async fn list_questions(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
    knowledge_point_id: Option<Uuid>,
) -> Result<QuestionList, ServiceError> {
    if let Some(project_id) = project_id {
        ensure_project(pool, user_id, project_id).await?;
    }
    let rows = sqlx::query_as::<_, QuestionRow>(
        "SELECT q.id, q.project_id, q.knowledge_point_id, q.question_type, q.body, q.options, \
         q.answer, q.explanation, q.difficulty, q.scoring_rubric, q.source, q.status, \
         EXISTS (SELECT 1 FROM cards c WHERE c.question_id = q.id) AS has_card, \
         q.created_at, q.updated_at FROM questions q WHERE q.user_id = $1 \
         AND ($2::uuid IS NULL OR q.project_id = $2) \
         AND ($3::uuid IS NULL OR q.knowledge_point_id = $3) \
         ORDER BY q.created_at DESC",
    )
    .bind(user_id)
    .bind(project_id)
    .bind(knowledge_point_id)
    .fetch_all(pool)
    .await?;
    Ok(QuestionList {
        items: rows.iter().map(question_from_row).collect(),
    })
}

pub async fn get_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
) -> Result<QuestionDetail, ServiceError> {
    let row = fetch_question_row(pool, user_id, question_id).await?;
    Ok(QuestionDetail {
        question: question_from_row(&row),
        answer: row.answer.clone(),
        explanation: row.explanation,
    })
}

pub async fn create_question(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateQuestionRequest,
) -> Result<QuestionDetail, ServiceError> {
    let kind = validate_question_type(request.question_type.as_deref(), "single_choice")?;
    let body = request.body.unwrap_or_default();
    let options = request.options.unwrap_or_default();
    let difficulty = request.difficulty.unwrap_or(2);
    let status = request.status.unwrap_or_else(|| "approved".to_owned());
    let (body, options) = validate_question_fields(
        &kind,
        &body,
        &options,
        request.answer.as_ref(),
        difficulty,
        &status,
    )?;
    if let Some(project_id) = request.project_id {
        ensure_project(pool, user_id, project_id).await?;
    }
    if let Some(kp_id) = request.knowledge_point_id {
        ensure_knowledge_point(pool, user_id, kp_id).await?;
    }
    let source = request.source.unwrap_or_else(|| "manual".to_owned());
    if !matches!(source.as_str(), "manual" | "ai_draft" | "import") {
        return Err(ServiceError::validation(
            "source",
            "题目来源必须为 manual、ai_draft 或 import",
        ));
    }
    let explanation = request.explanation.unwrap_or_default().trim().to_owned();
    if explanation.chars().count() > 4000 {
        return Err(ServiceError::validation(
            "explanation",
            "解析不能超过 4000 个字符",
        ));
    }
    let rubric = request.scoring_rubric.map(|value| value.trim().to_owned());
    let now = Utc::now();
    let id = new_id();
    sqlx::query(
        "INSERT INTO questions (id, user_id, project_id, knowledge_point_id, question_type, body, \
         options, answer, explanation, difficulty, scoring_rubric, source, status, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $14)",
    )
    .bind(id)
    .bind(user_id)
    .bind(request.project_id)
    .bind(request.knowledge_point_id)
    .bind(&kind)
    .bind(&body)
    .bind(json!(options))
    .bind(request.answer)
    .bind(&explanation)
    .bind(difficulty)
    .bind(&rubric)
    .bind(&source)
    .bind(&status)
    .bind(now)
    .execute(pool)
    .await?;
    get_question(pool, user_id, id).await
}

pub async fn update_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
    request: UpdateQuestionRequest,
) -> Result<QuestionDetail, ServiceError> {
    let current = fetch_question_row(pool, user_id, question_id).await?;
    let kind = validate_question_type(request.question_type.as_deref(), &current.question_type)?;
    let body = request.body.unwrap_or(current.body);
    let options = request
        .options
        .unwrap_or_else(|| options_to_vec(&current.options));
    let answer = request.answer.or(current.answer);
    let difficulty = request.difficulty.unwrap_or(current.difficulty);
    let status = request.status.unwrap_or_else(|| current.status.clone());
    let (body, options) =
        validate_question_fields(&kind, &body, &options, answer.as_ref(), difficulty, &status)?;
    let project_id = match request.project_id {
        Some(inner) => inner,
        None => current.project_id,
    };
    let kp_id = match request.knowledge_point_id {
        Some(inner) => inner,
        None => current.knowledge_point_id,
    };
    if let Some(project_id) = project_id {
        ensure_project(pool, user_id, project_id).await?;
    }
    if let Some(kp_id) = kp_id {
        ensure_knowledge_point(pool, user_id, kp_id).await?;
    }
    let explanation = request.explanation.unwrap_or(current.explanation);
    if explanation.chars().count() > 4000 {
        return Err(ServiceError::validation(
            "explanation",
            "解析不能超过 4000 个字符",
        ));
    }
    let rubric = match request.scoring_rubric {
        Some(inner) => inner,
        None => current.scoring_rubric,
    };
    let now = Utc::now();
    sqlx::query(
        "UPDATE questions SET project_id = $3, knowledge_point_id = $4, question_type = $5, \
         body = $6, options = $7, answer = $8, explanation = $9, difficulty = $10, \
         scoring_rubric = $11, status = $12, updated_at = $13 WHERE id = $1 AND user_id = $2",
    )
    .bind(question_id)
    .bind(user_id)
    .bind(project_id)
    .bind(kp_id)
    .bind(&kind)
    .bind(&body)
    .bind(json!(options))
    .bind(answer)
    .bind(&explanation)
    .bind(difficulty)
    .bind(&rubric)
    .bind(&status)
    .bind(now)
    .execute(pool)
    .await?;
    sqlx::query("UPDATE cards SET project_id = $3, knowledge_point_id = $4, updated_at = $5 WHERE question_id = $1 AND user_id = $2")
        .bind(question_id)
        .bind(user_id)
        .bind(project_id)
        .bind(kp_id)
        .bind(now)
        .execute(pool)
        .await?;
    get_question(pool, user_id, question_id).await
}

pub async fn delete_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
) -> Result<(), ServiceError> {
    let result = sqlx::query("DELETE FROM questions WHERE id = $1 AND user_id = $2")
        .bind(question_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

pub async fn list_cards(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
) -> Result<Vec<Card>, ServiceError> {
    if let Some(project_id) = project_id {
        ensure_project(pool, user_id, project_id).await?;
    }
    let rows = sqlx::query_as::<_, Card>(
        "SELECT id, question_id, project_id, knowledge_point_id, kind, state, due_date, stability, \
         difficulty, elapsed_days, scheduled_days, reps, lapses, last_reviewed_at, created_at, updated_at \
         FROM cards WHERE user_id = $1 AND ($2::uuid IS NULL OR project_id = $2) ORDER BY due_date, created_at",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn create_card(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    request: CreateCardRequest,
) -> Result<Card, ServiceError> {
    let question_id = request
        .question_id
        .ok_or_else(|| ServiceError::validation("questionId", "需要提供题目"))?;
    let question = fetch_question_row(pool, user_id, question_id).await?;
    let kind = request.kind.unwrap_or_else(|| {
        if question.question_type == "recall" {
            "recall".to_owned()
        } else {
            "objective".to_owned()
        }
    });
    if !matches!(kind.as_str(), "recall" | "objective") {
        return Err(ServiceError::validation(
            "kind",
            "卡片类型必须为 recall 或 objective",
        ));
    }
    let project_id = match request.project_id {
        Some(inner) => inner,
        None => question.project_id,
    };
    let kp_id = match request.knowledge_point_id {
        Some(inner) => inner,
        None => question.knowledge_point_id,
    };
    if let Some(project_id) = project_id {
        ensure_project(pool, user_id, project_id).await?;
    }
    if let Some(kp_id) = kp_id {
        ensure_knowledge_point(pool, user_id, kp_id).await?;
    }
    let now = Utc::now();
    let today = today_for(timezone);
    let id = new_id();
    sqlx::query_as::<_, Card>(
        "INSERT INTO cards (id, user_id, question_id, project_id, knowledge_point_id, kind, state, \
         due_date, created_at, updated_at) VALUES ($1, $2, $3, $4, $5, $6, 'new', $7, $8, $8) \
         RETURNING id, question_id, project_id, knowledge_point_id, kind, state, due_date, stability, \
         difficulty, elapsed_days, scheduled_days, reps, lapses, last_reviewed_at, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(question_id)
    .bind(project_id)
    .bind(kp_id)
    .bind(&kind)
    .bind(today)
    .bind(now)
    .fetch_one(pool)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            ServiceError::conflict("card_exists", "该题目已有卡片")
        } else {
            ServiceError::Database(error)
        }
    })
}

pub async fn delete_card(pool: &PgPool, user_id: Uuid, card_id: Uuid) -> Result<(), ServiceError> {
    let result = sqlx::query("DELETE FROM cards WHERE id = $1 AND user_id = $2")
        .bind(card_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

pub async fn get_review_settings(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<ReviewSettings, ServiceError> {
    let row: Option<ReviewSettings> = sqlx::query_as(
        "SELECT desired_retention, new_cards_per_day, reviews_per_day FROM review_settings WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    Ok(row.unwrap_or(ReviewSettings {
        desired_retention: 0.90,
        new_cards_per_day: 20,
        reviews_per_day: 200,
    }))
}

pub async fn update_review_settings(
    pool: &PgPool,
    user_id: Uuid,
    request: UpdateReviewSettingsRequest,
) -> Result<ReviewSettings, ServiceError> {
    let current = get_review_settings(pool, user_id).await?;
    let retention = request
        .desired_retention
        .unwrap_or(current.desired_retention);
    let new_cards = request
        .new_cards_per_day
        .unwrap_or(current.new_cards_per_day);
    let reviews = request.reviews_per_day.unwrap_or(current.reviews_per_day);
    if !(0.70..=0.97).contains(&retention) {
        return Err(ServiceError::validation(
            "desiredRetention",
            "期望保留率必须在 0.70 到 0.97 之间",
        ));
    }
    if !(0..=1000).contains(&new_cards) {
        return Err(ServiceError::validation(
            "newCardsPerDay",
            "每日新卡必须在 0 到 1000 之间",
        ));
    }
    if !(0..=2000).contains(&reviews) {
        return Err(ServiceError::validation(
            "reviewsPerDay",
            "每日复习必须在 0 到 2000 之间",
        ));
    }
    sqlx::query(
        "INSERT INTO review_settings (user_id, desired_retention, new_cards_per_day, reviews_per_day, updated_at) \
         VALUES ($1, $2, $3, $4, $5) \
         ON CONFLICT (user_id) DO UPDATE SET desired_retention = EXCLUDED.desired_retention, \
         new_cards_per_day = EXCLUDED.new_cards_per_day, reviews_per_day = EXCLUDED.reviews_per_day, \
         updated_at = EXCLUDED.updated_at",
    )
    .bind(user_id)
    .bind(retention)
    .bind(new_cards)
    .bind(reviews)
    .bind(Utc::now())
    .execute(pool)
    .await?;
    get_review_settings(pool, user_id).await
}

pub async fn get_project_review_settings(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<ProjectReviewSettings, ServiceError> {
    ensure_project(pool, user_id, project_id).await?;
    let defaults = get_review_settings(pool, user_id).await?;
    let row: Option<(Option<i32>, Option<i32>)> = sqlx::query_as(
        "SELECT new_cards_per_day, reviews_per_day FROM project_review_settings WHERE project_id = $1",
    )
    .bind(project_id)
    .fetch_optional(pool)
    .await?;
    let (new_override, review_override) = row.unwrap_or((None, None));
    Ok(ProjectReviewSettings {
        project_id,
        new_cards_per_day: new_override,
        reviews_per_day: review_override,
        effective_new_cards_per_day: new_override.unwrap_or(defaults.new_cards_per_day),
        effective_reviews_per_day: review_override.unwrap_or(defaults.reviews_per_day),
    })
}

pub async fn update_project_review_settings(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: UpdateProjectReviewSettingsRequest,
) -> Result<ProjectReviewSettings, ServiceError> {
    ensure_project(pool, user_id, project_id).await?;
    let current = get_project_review_settings(pool, user_id, project_id).await?;
    let new_limit = match request.new_cards_per_day {
        Some(value) => value,
        None => current.new_cards_per_day,
    };
    let review_limit = match request.reviews_per_day {
        Some(value) => value,
        None => current.reviews_per_day,
    };
    if let Some(value) = new_limit
        && !(0..=1000).contains(&value)
    {
        return Err(ServiceError::validation(
            "newCardsPerDay",
            "每日新卡必须在 0 到 1000 之间",
        ));
    }
    if let Some(value) = review_limit
        && !(0..=2000).contains(&value)
    {
        return Err(ServiceError::validation(
            "reviewsPerDay",
            "每日复习必须在 0 到 2000 之间",
        ));
    }
    if new_limit.is_none() && review_limit.is_none() {
        sqlx::query("DELETE FROM project_review_settings WHERE project_id = $1")
            .bind(project_id)
            .execute(pool)
            .await?;
    } else {
        sqlx::query(
            "INSERT INTO project_review_settings (project_id, new_cards_per_day, reviews_per_day, updated_at) \
             VALUES ($1, $2, $3, $4) \
             ON CONFLICT (project_id) DO UPDATE SET new_cards_per_day = EXCLUDED.new_cards_per_day, \
             reviews_per_day = EXCLUDED.reviews_per_day, updated_at = EXCLUDED.updated_at",
        )
        .bind(project_id)
        .bind(new_limit)
        .bind(review_limit)
        .bind(Utc::now())
        .execute(pool)
        .await?;
    }
    get_project_review_settings(pool, user_id, project_id).await
}

fn retrievability(elapsed_days: f64, stability: f64) -> f64 {
    if stability <= 0.0 {
        return 0.0;
    }
    (1.0 + FSRS_FACTOR * elapsed_days.max(0.0) / stability).powf(FSRS_DECAY)
}

fn next_interval(stability: f64, retention: f64) -> f64 {
    (stability / FSRS_FACTOR * (retention.clamp(0.70, 0.97).powf(1.0 / FSRS_DECAY) - 1.0)).max(1.0)
}

fn init_stability(rating: i16) -> f64 {
    FSRS_WEIGHTS[(rating - 1).clamp(0, 3) as usize]
}

fn init_difficulty(rating: i16) -> f64 {
    (FSRS_WEIGHTS[4] - (FSRS_WEIGHTS[5] * (rating as f64 - 1.0)).exp() + 1.0).clamp(1.0, 10.0)
}

#[derive(Debug)]
struct ScheduledCard {
    state: String,
    due_date: NaiveDate,
    stability: f64,
    difficulty: f64,
    elapsed_days: f64,
    scheduled_days: f64,
    reps: i32,
    lapses: i32,
}

fn schedule_fsrs(card: &Card, rating: i16, today: NaiveDate, retention: f64) -> ScheduledCard {
    let rating = rating.clamp(1, 4);
    let elapsed = card
        .last_reviewed_at
        .map(|last| (today - last.date_naive()).num_days().max(0) as f64)
        .unwrap_or(0.0);
    let (mut stability, mut difficulty, mut lapses) =
        (card.stability, card.difficulty, card.lapses);
    if card.state == "new" || card.reps == 0 || stability <= 0.0 {
        stability = init_stability(rating);
        difficulty = init_difficulty(rating);
        if rating == 1 {
            lapses += 1;
        }
    } else {
        let r = retrievability(elapsed, stability);
        let next_d = (difficulty - FSRS_WEIGHTS[6] * (rating as f64 - 3.0)).clamp(1.0, 10.0);
        let mean_reversion =
            FSRS_WEIGHTS[7] * init_difficulty(4) + (1.0 - FSRS_WEIGHTS[7]) * next_d;
        difficulty = mean_reversion.clamp(1.0, 10.0);
        if rating == 1 {
            lapses += 1;
            stability = (FSRS_WEIGHTS[11]
                * difficulty.powf(-FSRS_WEIGHTS[12])
                * ((stability + 1.0).powf(FSRS_WEIGHTS[13]) - 1.0)
                * (FSRS_WEIGHTS[14] * (1.0 - r)).exp())
            .max(0.1);
        } else {
            stability = (stability
                * (1.0
                    + FSRS_WEIGHTS[8].exp()
                        * (11.0 - difficulty)
                        * stability.powf(-FSRS_WEIGHTS[9])
                        * (FSRS_WEIGHTS[10] * (1.0 - r)).exp()
                    - 1.0)
                    .clamp(0.0, 20.0))
            .max(stability);
        }
    }
    let scheduled = if rating == 1 {
        1.0
    } else {
        let base = next_interval(stability, retention);
        if rating == 4 {
            (base * 1.3).max(base)
        } else {
            base
        }
    };
    let days = scheduled.ceil().max(1.0) as i64;
    let state = match rating {
        1 => "relearning",
        2 => "learning",
        _ => "review",
    }
    .to_owned();
    ScheduledCard {
        state,
        due_date: today + Duration::days(days),
        stability,
        difficulty,
        elapsed_days: elapsed,
        scheduled_days: ceiling_days(scheduled),
        reps: card.reps + 1,
        lapses,
    }
}

fn ceiling_days(value: f64) -> f64 {
    value.ceil().max(1.0)
}

pub async fn review_queue(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Option<Uuid>,
) -> Result<ReviewQueueResponse, ServiceError> {
    if let Some(project_id) = project_id {
        ensure_project(pool, user_id, project_id).await?;
    }
    let today = today_for(timezone);
    let settings = get_review_settings(pool, user_id).await?;
    let (new_limit, review_limit) = if let Some(project_id) = project_id {
        let project = get_project_review_settings(pool, user_id, project_id).await?;
        (
            project.effective_new_cards_per_day,
            project.effective_reviews_per_day,
        )
    } else {
        (settings.new_cards_per_day, settings.reviews_per_day)
    };
    let reviewed_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM review_logs WHERE user_id = $1 AND reviewed_on = $2",
    )
    .bind(user_id)
    .bind(today)
    .fetch_one(pool)
    .await?;
    let new_done_today: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM review_logs WHERE user_id = $1 AND reviewed_on = $2 AND state_before = 'new'",
    )
    .bind(user_id)
    .bind(today)
    .fetch_one(pool)
    .await?;
    let due_total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cards WHERE user_id = $1 AND state <> 'new' AND due_date <= $2 \
         AND ($3::uuid IS NULL OR project_id = $3)",
    )
    .bind(user_id)
    .bind(today)
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    let overdue_total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cards WHERE user_id = $1 AND state <> 'new' AND due_date < $2 \
         AND ($3::uuid IS NULL OR project_id = $3)",
    )
    .bind(user_id)
    .bind(today)
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    let new_total: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cards WHERE user_id = $1 AND state = 'new' AND due_date <= $2 \
         AND ($3::uuid IS NULL OR project_id = $3)",
    )
    .bind(user_id)
    .bind(today)
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    let due_left = (review_limit as i64 - reviewed_today).max(0) as i64;
    let new_left = (new_limit as i64 - new_done_today).max(0) as i64;
    let due_rows = sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, String, String, NaiveDate)>(
        "SELECT c.id, c.question_id, c.project_id, c.kind, c.state, c.due_date FROM cards c \
         WHERE c.user_id = $1 AND c.state <> 'new' AND c.due_date <= $2 \
         AND ($3::uuid IS NULL OR c.project_id = $3) \
         ORDER BY c.due_date, c.created_at LIMIT $4",
    )
    .bind(user_id)
    .bind(today)
    .bind(project_id)
    .bind(due_left)
    .fetch_all(pool)
    .await?;
    let new_rows = sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, String, String, NaiveDate)>(
        "SELECT c.id, c.question_id, c.project_id, c.kind, c.state, c.due_date FROM cards c \
         WHERE c.user_id = $1 AND c.state = 'new' AND c.due_date <= $2 \
         AND ($3::uuid IS NULL OR c.project_id = $3) \
         ORDER BY c.created_at LIMIT $4",
    )
    .bind(user_id)
    .bind(today)
    .bind(project_id)
    .bind(new_left)
    .fetch_all(pool)
    .await?;
    let due = queue_items(pool, user_id, today, due_rows).await?;
    let new_cards = queue_items(pool, user_id, today, new_rows).await?;
    let estimated_minutes = (due.len() + new_cards.len()) as i32;
    Ok(ReviewQueueResponse {
        today,
        due_count: due_total,
        overdue_count: overdue_total,
        new_available: new_total.min(new_left),
        due,
        new_cards,
        settings,
        estimated_minutes,
    })
}

async fn queue_items(
    pool: &PgPool,
    user_id: Uuid,
    today: NaiveDate,
    rows: Vec<(Uuid, Uuid, Option<Uuid>, String, String, NaiveDate)>,
) -> Result<Vec<ReviewQueue>, ServiceError> {
    let mut items = Vec::new();
    for (card_id, question_id, _project_id, kind, state, due_date) in rows {
        let question = fetch_question_row(pool, user_id, question_id).await?;
        items.push(ReviewQueue {
            card_id,
            question: question_from_row(&question),
            kind,
            state,
            due_date,
            overdue_days: (today - due_date).num_days().max(0),
        });
    }
    Ok(items)
}

pub async fn review_catchup(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
) -> Result<ReviewCatchupResponse, ServiceError> {
    let today = today_for(timezone);
    let settings = get_review_settings(pool, user_id).await?;
    let rows = sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, String, String, NaiveDate)>(
        "SELECT c.id, c.question_id, c.project_id, c.kind, c.state, c.due_date FROM cards c \
         WHERE c.user_id = $1 AND c.state <> 'new' AND c.due_date < $2 \
         ORDER BY c.due_date, c.created_at LIMIT 200",
    )
    .bind(user_id)
    .bind(today)
    .fetch_all(pool)
    .await?;
    let backlog = rows.len() as i64;
    let items = queue_items(pool, user_id, today, rows).await?;
    Ok(ReviewCatchupResponse {
        today,
        backlog_count: backlog,
        suggested_daily_limit: settings.reviews_per_day,
        items,
    })
}

async fn find_card_by_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
) -> Result<Option<Card>, ServiceError> {
    Ok(sqlx::query_as::<_, Card>(
        "SELECT id, question_id, project_id, knowledge_point_id, kind, state, due_date, stability, \
         difficulty, elapsed_days, scheduled_days, reps, lapses, last_reviewed_at, created_at, updated_at \
         FROM cards WHERE question_id = $1 AND user_id = $2",
    )
    .bind(question_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?)
}

pub async fn attempt_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
    request: AttemptRequest,
    timezone: &str,
) -> Result<AttemptResponse, ServiceError> {
    let question = fetch_question_row(pool, user_id, question_id).await?;
    let today = today_for(timezone);
    let duration = request.duration_seconds.unwrap_or(0);
    if !(0..=86400).contains(&duration) {
        return Err(ServiceError::validation(
            "durationSeconds",
            "作答时长必须在 0 到 86400 秒之间",
        ));
    }
    let is_recall = question.question_type == "recall";
    let mut rating = request.rating;
    if let Some(value) = rating
        && !(1..=4).contains(&value)
    {
        return Err(ServiceError::validation("rating", "评分必须在 1 到 4 之间"));
    }
    let (status, correct, score, evidence_channel, evidence_score, evidence_quality, auto_score) =
        if is_recall {
            let Some(value) = rating else {
                return Err(ServiceError::validation("rating", "自评回忆需要四档评分"));
            };
            let score = match value {
                1 => 20.0,
                2 => 50.0,
                3 => 80.0,
                _ => 100.0,
            };
            (
                "graded".to_owned(),
                None,
                Some(score),
                Some("S"),
                Some(score),
                1.0,
                None,
            )
        } else {
            let submitted = request.answer.clone().unwrap_or(Value::Null);
            if let Some(value) = request.score_percent {
                if !value.is_finite() || !(0.0..=100.0).contains(&value) {
                    return Err(ServiceError::validation(
                        "scorePercent",
                        "分数必须在 0 到 100 之间",
                    ));
                }
                let correct = value >= 60.0;
                let quality = objective_quality(&question);
                (
                    "graded".to_owned(),
                    Some(correct),
                    Some(value),
                    Some("T"),
                    Some(value),
                    quality,
                    Some(value),
                )
            } else if is_objective(&question.question_type) {
                let correct = question
                    .answer
                    .as_ref()
                    .map(|expected| answers_equal(&question.question_type, expected, &submitted))
                    .unwrap_or(false);
                let value = if correct { 100.0 } else { 0.0 };
                let quality = objective_quality(&question);
                (
                    "graded".to_owned(),
                    Some(correct),
                    Some(value),
                    Some("T"),
                    Some(value),
                    quality,
                    Some(value),
                )
            } else {
                (
                    "pending_review".to_owned(),
                    None,
                    None,
                    None,
                    None,
                    0.0,
                    None,
                )
            }
        };
    if rating.is_none() && !is_recall && status == "graded" {
        rating = Some(if correct.unwrap_or(false) { 3 } else { 1 });
    }
    let now = Utc::now();
    let attempt_id = new_id();
    let existing_card = find_card_by_question(pool, user_id, question_id).await?;
    sqlx::query(
        "INSERT INTO question_attempts (id, user_id, question_id, card_id, knowledge_point_id, \
         answer, auto_score_percent, score_percent, correct, rating, duration_seconds, source, status, \
         attempted_on, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'practice', $12, $13, $14, $14)",
    )
    .bind(attempt_id)
    .bind(user_id)
    .bind(question_id)
    .bind(existing_card.as_ref().map(|card| card.id))
    .bind(question.knowledge_point_id)
    .bind(request.answer.clone())
    .bind(auto_score)
    .bind(score)
    .bind(correct)
    .bind(rating)
    .bind(duration)
    .bind(&status)
    .bind(today)
    .bind(now)
    .execute(pool)
    .await?;

    let mut evidence_id = None;
    if status == "graded"
        && let (Some(kp_id), Some(channel), Some(evidence_score)) = (
            question.knowledge_point_id,
            evidence_channel,
            evidence_score,
        )
    {
        let label: String = question.body.chars().take(120).collect();
        let response = mastery_service::add_evidence(
            pool,
            user_id,
            kp_id,
            AddEvidenceRequest {
                channel: Some(channel.to_owned()),
                score_percent: Some(evidence_score),
                occurred_on: Some(today.format("%Y-%m-%d").to_string()),
                quality: Some(evidence_quality),
                source: Some("practice".to_owned()),
                source_label: Some(label),
                objective: Some(channel == "T"),
                confidence: None,
            },
            timezone,
        )
        .await?;
        evidence_id = Some(response.evidence.id);
        sqlx::query("UPDATE question_attempts SET evidence_id = $3 WHERE id = $1 AND user_id = $2")
            .bind(attempt_id)
            .bind(user_id)
            .bind(response.evidence.id)
            .execute(pool)
            .await?;
    }
    if let Some(correct) = correct {
        let status = if correct { None } else { Some("open") };
        if let Some(status) = status {
            sqlx::query(
                "INSERT INTO wrong_question_states (user_id, question_id, status, wrong_count, first_wrong_at, last_wrong_at, updated_at) \
                 VALUES ($1, $2, $3, 1, $4, $4, $4) \
                 ON CONFLICT (user_id, question_id) DO UPDATE SET status = EXCLUDED.status, \
                 wrong_count = wrong_question_states.wrong_count + 1, last_wrong_at = EXCLUDED.last_wrong_at, \
                 updated_at = EXCLUDED.updated_at",
            )
            .bind(user_id)
            .bind(question_id)
            .bind(status)
            .bind(now)
            .execute(pool)
            .await?;
        }
    }
    let mut updated_card = None;
    let mut next_due_date = None;
    if status == "graded"
        && let Some(card) = existing_card
    {
        let settings = get_review_settings(pool, user_id).await?;
        let scheduled = schedule_fsrs(
            &card,
            rating.unwrap_or(3),
            today,
            settings.desired_retention,
        );
        sqlx::query("UPDATE question_attempts SET card_id = $3 WHERE id = $1 AND user_id = $2")
            .bind(attempt_id)
            .bind(user_id)
            .bind(card.id)
            .execute(pool)
            .await?;
        sqlx::query(
                "INSERT INTO review_logs (id, user_id, card_id, attempt_id, rating, reviewed_on, reviewed_at, \
                 scheduled_days, elapsed_days, stability, difficulty, due_date, state_before, created_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $7)",
            )
            .bind(new_id())
            .bind(user_id)
            .bind(card.id)
            .bind(attempt_id)
            .bind(rating.unwrap_or(3))
            .bind(today)
            .bind(now)
            .bind(scheduled.scheduled_days)
            .bind(scheduled.elapsed_days)
            .bind(scheduled.stability)
            .bind(scheduled.difficulty)
            .bind(scheduled.due_date)
            .bind(&card.state)
            .execute(pool)
            .await?;
        let row = sqlx::query_as::<_, Card>(
                "UPDATE cards SET state = $3, due_date = $4, stability = $5, difficulty = $6, \
                 elapsed_days = $7, scheduled_days = $8, reps = $9, lapses = $10, \
                 last_reviewed_at = $11, updated_at = $11 WHERE id = $1 AND user_id = $2 \
                 RETURNING id, question_id, project_id, knowledge_point_id, kind, state, due_date, stability, \
                 difficulty, elapsed_days, scheduled_days, reps, lapses, last_reviewed_at, created_at, updated_at",
            )
            .bind(card.id)
            .bind(user_id)
            .bind(&scheduled.state)
            .bind(scheduled.due_date)
            .bind(scheduled.stability)
            .bind(scheduled.difficulty)
            .bind(scheduled.elapsed_days)
            .bind(scheduled.scheduled_days)
            .bind(scheduled.reps)
            .bind(scheduled.lapses)
            .bind(now)
            .fetch_one(pool)
            .await?;
        next_due_date = Some(row.due_date);
        updated_card = Some(row);
    }
    Ok(AttemptResponse {
        attempt_id,
        question_id,
        feedback: QuestionFeedback {
            correct,
            score_percent: score,
            answer: Some(question.answer.clone().unwrap_or(Value::Null)),
            explanation: question.explanation.clone(),
            rating,
            status,
            evidence_id,
        },
        card: updated_card,
        next_due_date,
    })
}

fn objective_quality(question: &QuestionRow) -> f64 {
    let base: f64 = if question.source == "ai_draft" {
        0.8
    } else {
        1.0
    };
    let difficulty: f64 = match question.difficulty {
        1 => 0.8,
        3 => 1.2,
        _ => 1.0,
    };
    (base * difficulty).clamp(0.0, 1.0)
}

pub async fn list_wrong_questions(
    pool: &PgPool,
    user_id: Uuid,
    status: Option<&str>,
) -> Result<WrongQuestionList, ServiceError> {
    let rows = sqlx::query_as::<_, WrongRow>(
        "SELECT question_id, status, wrong_count, first_wrong_at, last_wrong_at, note \
         FROM wrong_question_states WHERE user_id = $1 AND ($2::text IS NULL OR status = $2) \
         ORDER BY last_wrong_at DESC NULLS LAST",
    )
    .bind(user_id)
    .bind(status)
    .fetch_all(pool)
    .await?;
    let mut items = Vec::new();
    for row in rows {
        let question = fetch_question_row(pool, user_id, row.question_id).await?;
        items.push(WrongQuestion {
            question_id: row.question_id,
            question: question_from_row(&question),
            status: row.status,
            wrong_count: row.wrong_count,
            first_wrong_at: row.first_wrong_at,
            last_wrong_at: row.last_wrong_at,
            note: row.note,
        });
    }
    Ok(WrongQuestionList { items })
}

pub async fn update_wrong_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
    request: UpdateWrongQuestionRequest,
) -> Result<WrongQuestion, ServiceError> {
    let current = sqlx::query_as::<_, WrongRow>(
        "SELECT question_id, status, wrong_count, first_wrong_at, last_wrong_at, note \
         FROM wrong_question_states WHERE user_id = $1 AND question_id = $2",
    )
    .bind(user_id)
    .bind(question_id)
    .fetch_optional(pool)
    .await?
    .ok_or(ServiceError::NotFound)?;
    let status = request.status.unwrap_or(current.status);
    if !matches!(status.as_str(), "open" | "corrected" | "ignored") {
        return Err(ServiceError::validation(
            "status",
            "错题状态必须为 open、corrected 或 ignored",
        ));
    }
    let note = request.note.unwrap_or(current.note);
    if note.chars().count() > 1000 {
        return Err(ServiceError::validation("note", "备注不能超过 1000 个字符"));
    }
    sqlx::query(
        "UPDATE wrong_question_states SET status = $3, note = $4, updated_at = $5 \
         WHERE user_id = $1 AND question_id = $2",
    )
    .bind(user_id)
    .bind(question_id)
    .bind(&status)
    .bind(&note)
    .bind(Utc::now())
    .execute(pool)
    .await?;
    Ok(WrongQuestion {
        question_id,
        question: question_from_row(&fetch_question_row(pool, user_id, question_id).await?),
        status,
        wrong_count: current.wrong_count,
        first_wrong_at: current.first_wrong_at,
        last_wrong_at: current.last_wrong_at,
        note,
    })
}

fn normalize_for_dedupe(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

pub async fn export_questions(
    pool: &PgPool,
    user_id: Uuid,
    format: &str,
    project_id: Option<Uuid>,
) -> Result<ExportResponse, ServiceError> {
    if let Some(project_id) = project_id {
        ensure_project(pool, user_id, project_id).await?;
    }
    let rows = sqlx::query_as::<_, QuestionRow>(
        "SELECT q.id, q.project_id, q.knowledge_point_id, q.question_type, q.body, q.options, \
         q.answer, q.explanation, q.difficulty, q.scoring_rubric, q.source, q.status, \
         EXISTS (SELECT 1 FROM cards c WHERE c.question_id = q.id) AS has_card, \
         q.created_at, q.updated_at FROM questions q WHERE q.user_id = $1 \
         AND ($2::uuid IS NULL OR q.project_id = $2) ORDER BY q.created_at",
    )
    .bind(user_id)
    .bind(project_id)
    .fetch_all(pool)
    .await?;
    if format == "csv" {
        let mut content = String::from(
            "question_type,body,options,answer,explanation,difficulty,scoring_rubric,status\n",
        );
        for row in &rows {
            content.push_str(&csv_escape(&row.question_type));
            content.push(',');
            content.push_str(&csv_escape(&row.body));
            content.push(',');
            content.push_str(&csv_escape(&row.options.to_string()));
            content.push(',');
            let answer = row
                .answer
                .as_ref()
                .map(Value::to_string)
                .unwrap_or_default();
            content.push_str(&csv_escape(&answer));
            content.push(',');
            content.push_str(&csv_escape(&row.explanation));
            content.push(',');
            content.push_str(&row.difficulty.to_string());
            content.push(',');
            content.push_str(&csv_escape(row.scoring_rubric.as_deref().unwrap_or("")));
            content.push(',');
            content.push_str(&csv_escape(&row.status));
            content.push('\n');
        }
        return Ok(ExportResponse {
            schema_version: 1,
            format: "csv".to_owned(),
            content,
        });
    }
    let questions = rows
        .iter()
        .map(|row| {
            json!({
                "questionType": row.question_type,
                "body": row.body,
                "options": row.options,
                "answer": row.answer,
                "explanation": row.explanation,
                "difficulty": row.difficulty,
                "scoringRubric": row.scoring_rubric,
                "status": row.status,
                "source": row.source,
            })
        })
        .collect::<Vec<_>>();
    Ok(ExportResponse {
        schema_version: 1,
        format: "json".to_owned(),
        content: serde_json::to_string_pretty(&json!({
            "schemaVersion": 1,
            "questions": questions
        }))
        .map_err(|error| ServiceError::internal(format!("failed to export questions: {error}")))?,
    })
}

fn csv_escape(value: &str) -> String {
    if value.contains(',') || value.contains('"') || value.contains('\n') {
        format!("\"{}\"", value.replace('"', "\"\""))
    } else {
        value.to_owned()
    }
}

fn parse_csv_line(line: &str) -> Vec<String> {
    let mut fields = Vec::new();
    let mut current = String::new();
    let mut chars = line.chars().peekable();
    let mut quoted = false;
    while let Some(ch) = chars.next() {
        if quoted {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    current.push('"');
                } else {
                    quoted = false;
                }
            } else {
                current.push(ch);
            }
        } else if ch == '"' {
            quoted = true;
        } else if ch == ',' {
            fields.push(std::mem::take(&mut current));
        } else {
            current.push(ch);
        }
    }
    fields.push(current);
    fields
}

fn parse_import_items(
    request: &ImportQuestionsRequest,
) -> Result<Vec<ImportQuestion>, ServiceError> {
    if let Some(items) = &request.items {
        return Ok(items.clone());
    }
    let payload = request.payload.clone().unwrap_or_default();
    if payload.trim().is_empty() {
        return Err(ServiceError::validation("payload", "需要提供导入内容"));
    }
    let format = request.format.clone().unwrap_or_else(|| "json".to_owned());
    if format == "csv" || format == "tsv" {
        let delimiter = if format == "tsv" { '\t' } else { ',' };
        let mut lines = payload.lines().filter(|line| !line.trim().is_empty());
        let _header = lines.next();
        let mut items = Vec::new();
        for line in lines {
            let normalized = if delimiter == '\t' {
                line.replace('\t', ",")
            } else {
                line.to_owned()
            };
            let fields = parse_csv_line(&normalized);
            if fields.len() < 2 {
                continue;
            }
            let options = serde_json::from_str::<Vec<String>>(
                fields.get(2).map(String::as_str).unwrap_or("[]"),
            )
            .unwrap_or_default();
            let answer = fields
                .get(3)
                .filter(|value| !value.trim().is_empty())
                .and_then(|value| serde_json::from_str::<Value>(value).ok());
            let difficulty = fields
                .get(5)
                .and_then(|value| value.trim().parse::<i16>().ok());
            items.push(ImportQuestion {
                question_type: fields[0].clone(),
                body: fields[1].clone(),
                options,
                answer,
                explanation: fields.get(4).cloned().unwrap_or_default(),
                difficulty,
                scoring_rubric: fields.get(6).filter(|value| !value.is_empty()).cloned(),
                knowledge_point_name: None,
            });
        }
        return Ok(items);
    }
    let value: Value = serde_json::from_str(&payload)
        .map_err(|error| ServiceError::validation("payload", format!("JSON 解析失败：{error}")))?;
    let array = value
        .get("questions")
        .and_then(Value::as_array)
        .cloned()
        .or_else(|| value.as_array().cloned())
        .ok_or_else(|| {
            ServiceError::validation("payload", "JSON 需要为题目数组或包含 questions 数组的对象")
        })?;
    serde_json::from_value::<Vec<ImportQuestion>>(Value::Array(array))
        .map_err(|error| ServiceError::validation("payload", format!("题目结构不正确：{error}")))
}

pub async fn import_questions(
    pool: &PgPool,
    user_id: Uuid,
    request: ImportQuestionsRequest,
) -> Result<ImportPreview, ServiceError> {
    if let Some(project_id) = request.project_id {
        ensure_project(pool, user_id, project_id).await?;
    }
    let items = parse_import_items(&request)?;
    if items.len() > 1000 {
        return Err(ServiceError::validation("items", "单次最多导入 1000 题"));
    }
    let dry_run = request.dry_run.unwrap_or(true) || request.confirm != Some(true);
    let mut seen = HashSet::new();
    let mut valid = 0usize;
    let mut duplicates = 0usize;
    let mut invalid = 0usize;
    let mut errors = Vec::new();
    let mut to_insert = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let kind = match validate_question_type(Some(&item.question_type), "single_choice") {
            Ok(kind) => kind,
            Err(error) => {
                invalid += 1;
                errors.push(format!("第 {} 题：{}", index + 1, error));
                continue;
            }
        };
        let difficulty = item.difficulty.unwrap_or(2);
        let (body, options) = match validate_question_fields(
            &kind,
            &item.body,
            &item.options,
            item.answer.as_ref(),
            difficulty,
            "approved",
        ) {
            Ok(value) => value,
            Err(error) => {
                invalid += 1;
                errors.push(format!("第 {} 题：{}", index + 1, error));
                continue;
            }
        };
        let key = (
            normalize_for_dedupe(&body),
            item.knowledge_point_name.clone(),
        );
        if !seen.insert(key) {
            duplicates += 1;
            continue;
        }
        let existing: Option<Uuid> = sqlx::query_scalar(
            "SELECT id FROM questions WHERE user_id = $1 AND lower(body) = lower($2) \
             AND ($3::uuid IS NULL OR project_id = $3) LIMIT 1",
        )
        .bind(user_id)
        .bind(&body)
        .bind(request.project_id)
        .fetch_optional(pool)
        .await?;
        if existing.is_some() {
            duplicates += 1;
            continue;
        }
        valid += 1;
        to_insert.push((kind, body, options, item.clone(), difficulty));
    }
    let mut imported = 0usize;
    if !dry_run {
        for (kind, body, options, item, difficulty) in to_insert {
            let kp_id = if let Some(name) = item
                .knowledge_point_name
                .filter(|name| !name.trim().is_empty())
            {
                let found: Option<Uuid> = sqlx::query_scalar(
                    "SELECT id FROM knowledge_points WHERE user_id = $1 AND lower(name) = lower($2) AND deleted_at IS NULL",
                )
                .bind(user_id)
                .bind(name.trim())
                .fetch_optional(pool)
                .await?;
                match found {
                    Some(id) => Some(id),
                    None => {
                        let id = new_id();
                        let now = Utc::now();
                        sqlx::query(
                            "INSERT INTO knowledge_points (id, user_id, name, description, aliases, created_at, updated_at) \
                             VALUES ($1, $2, $3, '', '[]'::jsonb, $4, $4)",
                        )
                        .bind(id)
                        .bind(user_id)
                        .bind(name.trim())
                        .bind(now)
                        .execute(pool)
                        .await?;
                        Some(id)
                    }
                }
            } else {
                None
            };
            let now = Utc::now();
            sqlx::query(
                "INSERT INTO questions (id, user_id, project_id, knowledge_point_id, question_type, body, \
                 options, answer, explanation, difficulty, scoring_rubric, source, status, created_at, updated_at) \
                 VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, 'import', 'approved', $12, $12)",
            )
            .bind(new_id())
            .bind(user_id)
            .bind(request.project_id)
            .bind(kp_id)
            .bind(&kind)
            .bind(&body)
            .bind(json!(options))
            .bind(item.answer)
            .bind(item.explanation.trim())
            .bind(difficulty)
            .bind(item.scoring_rubric)
            .bind(now)
            .execute(pool)
            .await?;
            imported += 1;
        }
    }
    Ok(ImportPreview {
        total: items.len(),
        valid,
        duplicates,
        invalid,
        errors,
        imported,
        dry_run,
    })
}

/// Summary of review workload for plans, briefs and reports.
pub async fn review_load(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    project_id: Option<Uuid>,
) -> Result<(i64, i64, i64, i64), ServiceError> {
    let today = today_for(timezone);
    let settings = get_review_settings(pool, user_id).await?;
    let (new_limit, review_limit) = if let Some(project_id) = project_id {
        let project = get_project_review_settings(pool, user_id, project_id).await?;
        (
            project.effective_new_cards_per_day as i64,
            project.effective_reviews_per_day as i64,
        )
    } else {
        (
            settings.new_cards_per_day as i64,
            settings.reviews_per_day as i64,
        )
    };
    let due: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cards WHERE user_id = $1 AND state <> 'new' AND due_date <= $2 \
         AND ($3::uuid IS NULL OR project_id = $3)",
    )
    .bind(user_id)
    .bind(today)
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    let overdue: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cards WHERE user_id = $1 AND state <> 'new' AND due_date < $2 \
         AND ($3::uuid IS NULL OR project_id = $3)",
    )
    .bind(user_id)
    .bind(today)
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    let new_cards: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cards WHERE user_id = $1 AND state = 'new' AND due_date <= $2 \
         AND ($3::uuid IS NULL OR project_id = $3)",
    )
    .bind(user_id)
    .bind(today)
    .bind(project_id)
    .fetch_one(pool)
    .await?;
    Ok((
        due,
        overdue,
        new_cards.min(new_limit),
        (due + new_cards.min(new_limit)).min(review_limit),
    ))
}
