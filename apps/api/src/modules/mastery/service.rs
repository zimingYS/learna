use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use chrono::{DateTime, NaiveDate, Utc};
use serde_json::{Value, json};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

use crate::shared::clock::learning_date_in_timezone;
use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;

use super::model::{
    AddEvidenceRequest, ChannelScores, CreateKnowledgePointRequest, EvidenceResponse,
    InvalidateEvidenceRequest, KnowledgePoint, KnowledgePointList, LinkKnowledgePointRequest,
    MasteryEvidence, MasteryView, ProjectMasteryView, SetGoalKnowledgePointsRequest,
    UpdateKnowledgePointRequest,
};
use crate::modules::projects::{GoalKnowledgePoint, GoalProgress};

pub const ALGORITHM_VERSION: &str = "mastery-v1";
const T_WEIGHT: f64 = 0.70;
const S_WEIGHT: f64 = 0.20;
const R_WEIGHT: f64 = 0.10;
const T_HALF_LIFE: f64 = 90.0;
const S_HALF_LIFE: f64 = 30.0;
const R_HALF_LIFE: f64 = 30.0;
const LEVEL_NAMES: [&str; 5] = ["未学习", "了解", "认识", "熟练", "完全掌握"];
const TARGET_THRESHOLDS: [f64; 5] = [0.0, 30.0, 60.0, 90.0, 90.0];

#[derive(Debug, Clone, FromRow)]
struct KpRow {
    id: Uuid,
    name: String,
    description: String,
    aliases: Value,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, FromRow)]
struct EvidenceRow {
    id: Uuid,
    knowledge_point_id: Uuid,
    channel: String,
    score_percent: f64,
    quality: f64,
    source: String,
    source_label: String,
    objective: bool,
    occurred_on: NaiveDate,
    status: String,
    invalid_reason: Option<String>,
    created_at: DateTime<Utc>,
}

#[derive(Debug, Clone)]
pub struct EvidencePoint {
    pub channel: String,
    pub score_percent: f64,
    pub quality: f64,
    pub occurred_on: NaiveDate,
    pub objective: bool,
}

#[derive(Debug, Clone)]
pub struct MasteryComputation {
    pub score: f64,
    pub level: &'static str,
    pub level_rank: i16,
    pub needs_review: bool,
    pub fully_mastered: bool,
    pub pending_retest: bool,
    pub evidence_count: i64,
    pub last_evidence_on: Option<NaiveDate>,
    pub channel_scores: [f64; 3],
}

fn aliases_to_vec(value: &Value) -> Vec<String> {
    value
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|item| !item.is_empty())
                .map(ToOwned::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

fn today_for(timezone: &str) -> NaiveDate {
    learning_date_in_timezone(timezone, Utc::now()).unwrap_or_else(|_| Utc::now().date_naive())
}

fn validate_name(raw: Option<&str>) -> Result<String, ServiceError> {
    let value = raw.unwrap_or("").trim();
    if value.is_empty() {
        return Err(ServiceError::validation("name", "知识点名称不能为空"));
    }
    if value.chars().count() > 100 {
        return Err(ServiceError::validation(
            "name",
            "知识点名称不能超过 100 个字符",
        ));
    }
    Ok(value.to_owned())
}

fn validate_description(raw: Option<&str>) -> Result<String, ServiceError> {
    let value = raw.unwrap_or("").trim();
    if value.chars().count() > 1000 {
        return Err(ServiceError::validation(
            "description",
            "描述不能超过 1000 个字符",
        ));
    }
    Ok(value.to_owned())
}

fn validate_aliases(raw: &[String]) -> Result<Vec<String>, ServiceError> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for alias in raw {
        let alias = alias.trim();
        if alias.is_empty() {
            continue;
        }
        if alias.chars().count() > 60 {
            return Err(ServiceError::validation(
                "aliases",
                "别名不能超过 60 个字符",
            ));
        }
        if seen.insert(alias.to_lowercase()) {
            result.push(alias.to_owned());
        }
    }
    if result.len() > 20 {
        return Err(ServiceError::validation("aliases", "别名不能超过 20 个"));
    }
    Ok(result)
}

fn kp_from_row(row: KpRow) -> KnowledgePoint {
    KnowledgePoint {
        id: row.id,
        name: row.name,
        description: row.description,
        aliases: aliases_to_vec(&row.aliases),
        created_at: row.created_at,
        updated_at: row.updated_at,
    }
}

fn evidence_from_row(row: EvidenceRow) -> MasteryEvidence {
    MasteryEvidence {
        id: row.id,
        knowledge_point_id: row.knowledge_point_id,
        channel: row.channel,
        score_percent: row.score_percent,
        quality: row.quality,
        source: row.source,
        source_label: row.source_label,
        objective: row.objective,
        occurred_on: row.occurred_on,
        status: row.status,
        invalid_reason: row.invalid_reason,
        created_at: row.created_at,
    }
}

/// Weighted mastery score for a set of valid evidence points and a reference day.
fn weighted_score(points: &[EvidencePoint], today: NaiveDate) -> (f64, [f64; 3]) {
    let channels = ["T", "S", "R"];
    let half_lives = [T_HALF_LIFE, S_HALF_LIFE, R_HALF_LIFE];
    let weights = [T_WEIGHT, S_WEIGHT, R_WEIGHT];
    let mut contributions = [0.0_f64; 3];
    for (index, channel) in channels.iter().enumerate() {
        let mut days: BTreeMap<NaiveDate, (f64, f64, i64)> = BTreeMap::new();
        for point in points.iter().filter(|point| point.channel == *channel) {
            let entry = days.entry(point.occurred_on).or_insert((0.0, 0.0, 0));
            let quality = point.quality.clamp(0.0, 1.0);
            entry.0 += quality;
            entry.1 += quality * point.score_percent;
            entry.2 += 1;
        }
        if days.is_empty() {
            continue;
        }
        let latest = *days.keys().last().expect("days is not empty");
        let mut numerator = 0.0;
        let mut denominator = 0.0;
        for (day, (sum_quality, weighted_sum, count)) in &days {
            if *count == 0 || *sum_quality <= 0.0 {
                continue;
            }
            let day_score = weighted_sum / sum_quality / 100.0;
            let day_quality = sum_quality / *count as f64;
            let age = (latest - *day).num_days() as f64;
            let factor = 2.0_f64.powf(-age / half_lives[index]);
            numerator += day_quality * factor * day_score;
            denominator += day_quality * factor;
        }
        if denominator <= 0.0 {
            continue;
        }
        let aggregated = numerator / denominator;
        let days_since = (today - latest).num_days().max(0) as f64;
        let decay = 2.0_f64.powf(-days_since / half_lives[index]);
        contributions[index] = weights[index] * aggregated * decay;
    }
    let score = (100.0 * contributions.iter().sum::<f64>()).clamp(0.0, 100.0);
    (score, contributions)
}

fn peak_score(points: &[EvidencePoint]) -> f64 {
    let dates: BTreeSet<NaiveDate> = points.iter().map(|point| point.occurred_on).collect();
    let mut peak = 0.0_f64;
    for date in dates {
        let subset: Vec<EvidencePoint> = points
            .iter()
            .filter(|point| point.occurred_on <= date)
            .cloned()
            .collect();
        if !subset.is_empty() {
            peak = peak.max(weighted_score(&subset, date).0);
        }
    }
    peak
}

/// Compute mastery from valid evidence points.
pub fn compute_mastery(points: &[EvidencePoint], today: NaiveDate) -> MasteryComputation {
    let valid: Vec<EvidencePoint> = points
        .iter()
        .filter(|point| point.score_percent.is_finite() && point.quality.is_finite())
        .cloned()
        .collect();
    if valid.is_empty() {
        return MasteryComputation {
            score: 0.0,
            level: LEVEL_NAMES[0],
            level_rank: 0,
            needs_review: false,
            fully_mastered: false,
            pending_retest: false,
            evidence_count: 0,
            last_evidence_on: None,
            channel_scores: [0.0; 3],
        };
    }
    let (score, contributions) = weighted_score(&valid, today);
    let t_dates: BTreeSet<NaiveDate> = valid
        .iter()
        .filter(|point| point.channel == "T")
        .map(|point| point.occurred_on)
        .collect();
    let has_objective_t = valid
        .iter()
        .any(|point| point.channel == "T" && point.objective);
    let t_span = match (t_dates.first(), t_dates.last()) {
        (Some(first), Some(last)) => (*last - *first).num_days(),
        _ => 0,
    };
    let full_gate = t_dates.len() >= 2 && t_span >= 7 && has_objective_t;
    let mut rank: i16 = if score < 30.0 {
        1
    } else if score < 60.0 {
        2
    } else if score < 90.0 {
        3
    } else {
        4
    };
    let mut fully_mastered = false;
    let mut pending_retest = false;
    if rank >= 4 {
        if full_gate {
            fully_mastered = true;
        } else {
            rank = 3;
            pending_retest = true;
        }
    }
    let last_t = t_dates.iter().next_back().copied();
    let old_test = last_t
        .map(|date| (today - date).num_days() > 90)
        .unwrap_or(false);
    let peak = peak_score(&valid);
    let needs_review = old_test || peak - score >= 10.0;
    let last_evidence_on = valid.iter().map(|point| point.occurred_on).max();
    MasteryComputation {
        score,
        level: LEVEL_NAMES[rank as usize],
        level_rank: rank,
        needs_review,
        fully_mastered,
        pending_retest,
        evidence_count: valid.len() as i64,
        last_evidence_on,
        channel_scores: [
            contributions[0] * 100.0,
            contributions[1] * 100.0,
            contributions[2] * 100.0,
        ],
    }
}

fn to_evidence_point(row: &EvidenceRow) -> EvidencePoint {
    EvidencePoint {
        channel: row.channel.clone(),
        score_percent: row.score_percent,
        quality: row.quality,
        occurred_on: row.occurred_on,
        objective: row.objective,
    }
}

fn to_mastery_view(kp: &KpRow, rows: &[EvidenceRow], today: NaiveDate) -> MasteryView {
    let points: Vec<EvidencePoint> = rows
        .iter()
        .filter(|row| row.status == "valid")
        .map(to_evidence_point)
        .collect();
    let computed = compute_mastery(&points, today);
    MasteryView {
        knowledge_point_id: kp.id,
        name: kp.name.clone(),
        score: computed.score,
        level: computed.level.to_owned(),
        level_rank: computed.level_rank,
        needs_review: computed.needs_review,
        fully_mastered: computed.fully_mastered,
        pending_retest: computed.pending_retest,
        evidence_count: computed.evidence_count,
        last_evidence_on: computed.last_evidence_on,
        channel_scores: ChannelScores {
            t: computed.channel_scores[0],
            s: computed.channel_scores[1],
            r: computed.channel_scores[2],
        },
        algorithm_version: ALGORITHM_VERSION.to_owned(),
    }
}

async fn find_kp(pool: &PgPool, user_id: Uuid, kp_id: Uuid) -> Result<KpRow, ServiceError> {
    sqlx::query_as::<_, KpRow>(
        "SELECT id, name, description, aliases, created_at, updated_at \
         FROM knowledge_points WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(kp_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?
    .ok_or(ServiceError::NotFound)
}

async fn evidence_rows(
    pool: &PgPool,
    user_id: Uuid,
    kp_id: Uuid,
) -> Result<Vec<EvidenceRow>, ServiceError> {
    Ok(sqlx::query_as::<_, EvidenceRow>(
        "SELECT id, knowledge_point_id, channel, score_percent, quality, source, source_label, \
                objective, occurred_on, status, invalid_reason, created_at \
         FROM mastery_evidence WHERE user_id = $1 AND knowledge_point_id = $2 \
         ORDER BY occurred_on, created_at",
    )
    .bind(user_id)
    .bind(kp_id)
    .fetch_all(pool)
    .await?)
}

async fn mastery_view(
    pool: &PgPool,
    user_id: Uuid,
    kp_id: Uuid,
    timezone: &str,
) -> Result<MasteryView, ServiceError> {
    let kp = find_kp(pool, user_id, kp_id).await?;
    let rows = evidence_rows(pool, user_id, kp_id).await?;
    Ok(to_mastery_view(&kp, &rows, today_for(timezone)))
}

pub async fn list_knowledge_points(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<KnowledgePointList, ServiceError> {
    let rows = sqlx::query_as::<_, KpRow>(
        "SELECT id, name, description, aliases, created_at, updated_at \
         FROM knowledge_points WHERE user_id = $1 AND deleted_at IS NULL ORDER BY name",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(KnowledgePointList {
        items: rows.into_iter().map(kp_from_row).collect(),
    })
}

pub async fn create_knowledge_point(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateKnowledgePointRequest,
) -> Result<KnowledgePoint, ServiceError> {
    let name = validate_name(request.name.as_deref())?;
    let description = validate_description(request.description.as_deref())?;
    let aliases = validate_aliases(&request.aliases.unwrap_or_default())?;
    let now = Utc::now();
    let id = new_id();
    let row = sqlx::query_as::<_, KpRow>(
        "INSERT INTO knowledge_points (id, user_id, name, description, aliases, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $6) \
         RETURNING id, name, description, aliases, created_at, updated_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(&name)
    .bind(&description)
    .bind(json!(aliases))
    .bind(now)
    .fetch_one(pool)
    .await
    .map_err(map_kp_write_error)?;
    Ok(kp_from_row(row))
}

fn map_kp_write_error(error: sqlx::Error) -> ServiceError {
    if is_unique_violation(&error) {
        ServiceError::conflict("knowledge_point_exists", "知识点名称已存在")
    } else {
        ServiceError::Database(error)
    }
}

pub async fn update_knowledge_point(
    pool: &PgPool,
    user_id: Uuid,
    kp_id: Uuid,
    request: UpdateKnowledgePointRequest,
) -> Result<KnowledgePoint, ServiceError> {
    let current = find_kp(pool, user_id, kp_id).await?;
    let name = match request.name {
        Some(value) => validate_name(Some(&value))?,
        None => current.name,
    };
    let description = match request.description {
        Some(value) => validate_description(Some(&value))?,
        None => current.description,
    };
    let aliases = match request.aliases {
        Some(value) => validate_aliases(&value)?,
        None => aliases_to_vec(&current.aliases),
    };
    let now = Utc::now();
    let row = sqlx::query_as::<_, KpRow>(
        "UPDATE knowledge_points SET name = $3, description = $4, aliases = $5, updated_at = $6 \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL \
         RETURNING id, name, description, aliases, created_at, updated_at",
    )
    .bind(kp_id)
    .bind(user_id)
    .bind(&name)
    .bind(&description)
    .bind(json!(aliases))
    .bind(now)
    .fetch_optional(pool)
    .await
    .map_err(map_kp_write_error)?
    .ok_or(ServiceError::NotFound)?;
    Ok(kp_from_row(row))
}

pub async fn delete_knowledge_point(
    pool: &PgPool,
    user_id: Uuid,
    kp_id: Uuid,
) -> Result<(), ServiceError> {
    let now = Utc::now();
    let result = sqlx::query(
        "UPDATE knowledge_points SET deleted_at = $3, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND deleted_at IS NULL",
    )
    .bind(kp_id)
    .bind(user_id)
    .bind(now)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

pub async fn add_evidence(
    pool: &PgPool,
    user_id: Uuid,
    kp_id: Uuid,
    request: AddEvidenceRequest,
    timezone: &str,
) -> Result<EvidenceResponse, ServiceError> {
    let kp = find_kp(pool, user_id, kp_id).await?;
    let channel = request.channel.unwrap_or_default().trim().to_uppercase();
    if !matches!(channel.as_str(), "T" | "S" | "R") {
        return Err(ServiceError::validation(
            "channel",
            "证据渠道必须为 T、S 或 R",
        ));
    }
    let score_percent = request
        .score_percent
        .ok_or_else(|| ServiceError::validation("scorePercent", "需要提供分数"))?;
    if !score_percent.is_finite() || !(0.0..=100.0).contains(&score_percent) {
        return Err(ServiceError::validation(
            "scorePercent",
            "分数必须在 0 到 100 之间",
        ));
    }
    let quality = request.quality.unwrap_or(1.0);
    if !quality.is_finite() || !(0.0..=1.0).contains(&quality) {
        return Err(ServiceError::validation(
            "quality",
            "质量系数必须在 0 到 1 之间",
        ));
    }
    let occurred_on = match request.occurred_on {
        Some(raw) => NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d")
            .map_err(|_| ServiceError::validation("occurredOn", "日期格式应为 YYYY-MM-DD"))?,
        None => today_for(timezone),
    };
    let source = request
        .source
        .unwrap_or_else(|| "manual".to_owned())
        .trim()
        .to_owned();
    let source_label = request.source_label.unwrap_or_default().trim().to_owned();
    if source_label.chars().count() > 200 {
        return Err(ServiceError::validation(
            "sourceLabel",
            "来源说明不能超过 200 个字符",
        ));
    }
    if let Some(confidence) = request.confidence
        && (!confidence.is_finite() || !(0.0..=1.0).contains(&confidence))
    {
        return Err(ServiceError::validation(
            "confidence",
            "置信度必须在 0 到 1 之间",
        ));
    }
    let ai_source = source.to_ascii_lowercase().starts_with("ai");
    let objective = request.objective.unwrap_or(channel == "T" && !ai_source);
    // AI 主观 T 证据在置信度不足或缺失时先进入待人工复核；确认前不计入掌握度。
    let status = if channel == "T"
        && ai_source
        && request.confidence.map(|value| value < 0.70).unwrap_or(true)
    {
        "pending_review"
    } else {
        "valid"
    };
    let now = Utc::now();
    let id = new_id();
    let row = sqlx::query_as::<_, EvidenceRow>(
        "INSERT INTO mastery_evidence \
         (id, user_id, knowledge_point_id, channel, score_percent, quality, source, source_label, \
          objective, occurred_on, status, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $12) \
         RETURNING id, knowledge_point_id, channel, score_percent, quality, source, source_label, \
                   objective, occurred_on, status, invalid_reason, created_at",
    )
    .bind(id)
    .bind(user_id)
    .bind(kp_id)
    .bind(&channel)
    .bind(score_percent)
    .bind(quality)
    .bind(&source)
    .bind(&source_label)
    .bind(objective)
    .bind(occurred_on)
    .bind(status)
    .bind(now)
    .fetch_one(pool)
    .await?;
    let view = mastery_view(pool, user_id, kp_id, timezone).await?;
    let _ = kp;
    Ok(EvidenceResponse {
        evidence: evidence_from_row(row),
        mastery: view,
    })
}

/// Confirm a pending-review AI evidence row so that it becomes countable.
pub async fn confirm_evidence(
    pool: &PgPool,
    user_id: Uuid,
    evidence_id: Uuid,
    timezone: &str,
) -> Result<EvidenceResponse, ServiceError> {
    let now = Utc::now();
    let row = sqlx::query_as::<_, EvidenceRow>(
        "UPDATE mastery_evidence SET status = 'valid', invalid_reason = NULL, updated_at = $3 \
         WHERE id = $1 AND user_id = $2 AND status = 'pending_review' \
         RETURNING id, knowledge_point_id, channel, score_percent, quality, source, source_label, \
                   objective, occurred_on, status, invalid_reason, created_at",
    )
    .bind(evidence_id)
    .bind(user_id)
    .bind(now)
    .fetch_optional(pool)
    .await?
    .ok_or(ServiceError::NotFound)?;
    let view = mastery_view(pool, user_id, row.knowledge_point_id, timezone).await?;
    Ok(EvidenceResponse {
        evidence: evidence_from_row(row),
        mastery: view,
    })
}

pub async fn invalidate_evidence(
    pool: &PgPool,
    user_id: Uuid,
    evidence_id: Uuid,
    request: InvalidateEvidenceRequest,
    timezone: &str,
) -> Result<EvidenceResponse, ServiceError> {
    let reason = request
        .reason
        .unwrap_or_else(|| "用户手动失效".to_owned())
        .trim()
        .to_owned();
    let now = Utc::now();
    let row = sqlx::query_as::<_, EvidenceRow>(
        "UPDATE mastery_evidence SET status = 'invalid', invalid_reason = $3, updated_at = $4 \
         WHERE id = $1 AND user_id = $2 \
         RETURNING id, knowledge_point_id, channel, score_percent, quality, source, source_label, \
                   objective, occurred_on, status, invalid_reason, created_at",
    )
    .bind(evidence_id)
    .bind(user_id)
    .bind(&reason)
    .bind(now)
    .fetch_optional(pool)
    .await?
    .ok_or(ServiceError::NotFound)?;
    let view = mastery_view(pool, user_id, row.knowledge_point_id, timezone).await?;
    Ok(EvidenceResponse {
        evidence: evidence_from_row(row),
        mastery: view,
    })
}

async fn all_mastery(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    only_ids: Option<&HashSet<Uuid>>,
) -> Result<Vec<MasteryView>, ServiceError> {
    let kp_rows = sqlx::query_as::<_, KpRow>(
        "SELECT id, name, description, aliases, created_at, updated_at \
         FROM knowledge_points WHERE user_id = $1 AND deleted_at IS NULL ORDER BY name",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let evidence = sqlx::query_as::<_, EvidenceRow>(
        "SELECT id, knowledge_point_id, channel, score_percent, quality, source, source_label, \
                objective, occurred_on, status, invalid_reason, created_at \
         FROM mastery_evidence WHERE user_id = $1 ORDER BY occurred_on, created_at",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let mut by_kp: HashMap<Uuid, Vec<EvidenceRow>> = HashMap::new();
    for row in evidence {
        by_kp.entry(row.knowledge_point_id).or_default().push(row);
    }
    let today = today_for(timezone);
    Ok(kp_rows
        .iter()
        .filter(|kp| only_ids.map(|ids| ids.contains(&kp.id)).unwrap_or(true))
        .map(|kp| {
            let rows = by_kp.get(&kp.id).map(Vec::as_slice).unwrap_or(&[]);
            to_mastery_view(kp, rows, today)
        })
        .collect())
}

pub async fn list_mastery(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
) -> Result<Vec<MasteryView>, ServiceError> {
    all_mastery(pool, user_id, timezone, None).await
}

async fn project_linked_kp_ids(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<HashSet<Uuid>, ServiceError> {
    let owned: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM projects WHERE id = $1 AND user_id = $2")
            .bind(project_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if owned.is_none() {
        return Err(ServiceError::NotFound);
    }
    let linked: Vec<Uuid> = sqlx::query_scalar(
        "SELECT knowledge_point_id FROM project_knowledge_states WHERE project_id = $1 \
         UNION \
         SELECT gkp.knowledge_point_id FROM goal_knowledge_points gkp \
         JOIN goals g ON g.id = gkp.goal_id WHERE g.project_id = $1 AND g.user_id = $2",
    )
    .bind(project_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(linked.into_iter().collect())
}

pub async fn project_mastery(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    timezone: &str,
) -> Result<ProjectMasteryView, ServiceError> {
    let ids = project_linked_kp_ids(pool, user_id, project_id).await?;
    let items = all_mastery(pool, user_id, timezone, Some(&ids)).await?;
    Ok(ProjectMasteryView { project_id, items })
}

pub async fn link_project_knowledge_point(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: LinkKnowledgePointRequest,
) -> Result<(), ServiceError> {
    let _ = project_linked_kp_ids(pool, user_id, project_id).await?;
    let kp_id = request
        .knowledge_point_id
        .ok_or_else(|| ServiceError::validation("knowledgePointId", "需要提供知识点"))?;
    let _ = find_kp(pool, user_id, kp_id).await?;
    let note = request.note.unwrap_or_default().trim().to_owned();
    if note.chars().count() > 500 {
        return Err(ServiceError::validation("note", "备注不能超过 500 个字符"));
    }
    let now = Utc::now();
    sqlx::query(
        "INSERT INTO project_knowledge_states (project_id, knowledge_point_id, note, created_at, updated_at) \
         VALUES ($1, $2, $3, $4, $4) \
         ON CONFLICT (project_id, knowledge_point_id) DO UPDATE SET note = EXCLUDED.note, updated_at = EXCLUDED.updated_at",
    )
    .bind(project_id)
    .bind(kp_id)
    .bind(&note)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn unlink_project_knowledge_point(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    kp_id: Uuid,
) -> Result<(), ServiceError> {
    let _ = project_linked_kp_ids(pool, user_id, project_id).await?;
    sqlx::query(
        "DELETE FROM project_knowledge_states WHERE project_id = $1 AND knowledge_point_id = $2",
    )
    .bind(project_id)
    .bind(kp_id)
    .execute(pool)
    .await?;
    Ok(())
}

/// Mastery data required by project/goal progress computation.
pub struct GoalMasteryData {
    pub progress: HashMap<Uuid, GoalProgress>,
    pub points: HashMap<Uuid, Vec<GoalKnowledgePoint>>,
}

pub async fn goal_mastery_data(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<GoalMasteryData, sqlx::Error> {
    goal_mastery_data_at(pool, user_id, today_for("UTC")).await
}

async fn goal_mastery_data_at(
    pool: &PgPool,
    user_id: Uuid,
    today: NaiveDate,
) -> Result<GoalMasteryData, sqlx::Error> {
    let kp_rows = sqlx::query_as::<_, KpRow>(
        "SELECT id, name, description, aliases, created_at, updated_at \
         FROM knowledge_points WHERE user_id = $1 AND deleted_at IS NULL",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let evidence = sqlx::query_as::<_, EvidenceRow>(
        "SELECT id, knowledge_point_id, channel, score_percent, quality, source, source_label, \
                objective, occurred_on, status, invalid_reason, created_at \
         FROM mastery_evidence WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let mut evidence_by_kp: HashMap<Uuid, Vec<EvidenceRow>> = HashMap::new();
    for row in evidence {
        evidence_by_kp
            .entry(row.knowledge_point_id)
            .or_default()
            .push(row);
    }
    let mut mastery_by_kp: HashMap<Uuid, MasteryView> = HashMap::new();
    for kp in &kp_rows {
        let rows = evidence_by_kp.get(&kp.id).map(Vec::as_slice).unwrap_or(&[]);
        mastery_by_kp.insert(kp.id, to_mastery_view(kp, rows, today));
    }
    let goals: Vec<(Uuid, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT id, completed_at FROM goals WHERE user_id = $1 AND criterion_type = 'mastery'",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let rows: Vec<(Uuid, Uuid, String, i16, f64)> = sqlx::query_as(
        "SELECT gkp.goal_id, kp.id, kp.name, gkp.target_level, gkp.weight \
         FROM goal_knowledge_points gkp \
         JOIN goals g ON g.id = gkp.goal_id \
         JOIN knowledge_points kp ON kp.id = gkp.knowledge_point_id \
         WHERE g.user_id = $1 AND kp.deleted_at IS NULL ORDER BY kp.name",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let mut grouped: HashMap<Uuid, Vec<(Uuid, String, i16, f64)>> = HashMap::new();
    for (goal_id, kp_id, name, target_level, weight) in rows {
        grouped
            .entry(goal_id)
            .or_default()
            .push((kp_id, name, target_level, weight));
    }
    let mut data = GoalMasteryData {
        progress: HashMap::new(),
        points: HashMap::new(),
    };
    for (goal_id, completed_at) in goals {
        let Some(entries) = grouped.remove(&goal_id) else {
            continue;
        };
        let mut views = Vec::new();
        let mut weight_sum = 0.0;
        let mut achieved_weight = 0.0;
        let mut all_achieved = true;
        for (kp_id, name, target_level, weight) in &entries {
            let Some(mastery) = mastery_by_kp.get(kp_id) else {
                continue;
            };
            let threshold = TARGET_THRESHOLDS[(*target_level).clamp(1, 4) as usize];
            let achieved = mastery.level_rank >= *target_level;
            let ratio = if achieved {
                100.0
            } else if threshold > 0.0 {
                (mastery.score / threshold * 100.0).clamp(0.0, 100.0)
            } else {
                0.0
            };
            weight_sum += *weight;
            achieved_weight += weight * ratio;
            all_achieved &= achieved;
            views.push(GoalKnowledgePoint {
                knowledge_point_id: *kp_id,
                name: name.clone(),
                target_level: *target_level,
                weight: *weight,
                current_score: Some(mastery.score),
                current_level: mastery.level.clone(),
                needs_review: mastery.needs_review,
                achieved,
            });
        }
        if views.is_empty() || weight_sum <= 0.0 {
            continue;
        }
        let percent = (achieved_weight / weight_sum).round().clamp(0.0, 100.0) as i32;
        let progress = GoalProgress {
            percent: Some(percent),
            computable_count: views.len() as i64,
            total_count: views.len() as i64,
            done: None,
            total: None,
            achieved: all_achieved,
            pending_confirmation: all_achieved && completed_at.is_none(),
            ai_estimated: false,
        };
        data.points.insert(goal_id, views);
        data.progress.insert(goal_id, progress);
    }
    Ok(data)
}

async fn goal_knowledge_points_for_goal(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    timezone: &str,
) -> Result<Vec<GoalKnowledgePoint>, ServiceError> {
    let today = today_for(timezone);
    let kp_rows = sqlx::query_as::<_, KpRow>(
        "SELECT kp.id, kp.name, kp.description, kp.aliases, kp.created_at, kp.updated_at \
         FROM knowledge_points kp \
         JOIN goal_knowledge_points gkp ON gkp.knowledge_point_id = kp.id \
         JOIN goals g ON g.id = gkp.goal_id \
         WHERE gkp.goal_id = $1 AND g.user_id = $2 AND kp.deleted_at IS NULL \
         ORDER BY kp.name",
    )
    .bind(goal_id)
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    let mut result = Vec::new();
    for kp in kp_rows {
        let evidence = evidence_rows(pool, user_id, kp.id).await?;
        let view = to_mastery_view(&kp, &evidence, today);
        let (target_level, weight): (i16, f64) = sqlx::query_as(
            "SELECT target_level, weight FROM goal_knowledge_points \
             WHERE goal_id = $1 AND knowledge_point_id = $2",
        )
        .bind(goal_id)
        .bind(kp.id)
        .fetch_one(pool)
        .await?;
        result.push(GoalKnowledgePoint {
            knowledge_point_id: kp.id,
            name: kp.name,
            target_level,
            weight,
            current_score: Some(view.score),
            current_level: view.level,
            needs_review: view.needs_review,
            achieved: view.level_rank >= target_level,
        });
    }
    Ok(result)
}

pub async fn set_goal_knowledge_points(
    pool: &PgPool,
    user_id: Uuid,
    goal_id: Uuid,
    request: SetGoalKnowledgePointsRequest,
    timezone: &str,
) -> Result<Vec<GoalKnowledgePoint>, ServiceError> {
    let goal: Option<(String, Option<DateTime<Utc>>)> = sqlx::query_as(
        "SELECT criterion_type, completed_at FROM goals WHERE id = $1 AND user_id = $2",
    )
    .bind(goal_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;
    let (criterion_type, completed_at) = goal.ok_or(ServiceError::NotFound)?;
    if criterion_type != "mastery" {
        return Err(ServiceError::validation(
            "criterionType",
            "只有掌握度型目标可以设置知识点",
        ));
    }
    if completed_at.is_some() {
        return Err(ServiceError::conflict(
            "goal_completed",
            "已完成的目标请先重开后再修改",
        ));
    }
    let items = request.items.unwrap_or_default();
    if items.is_empty() {
        return Err(ServiceError::validation(
            "items",
            "掌握度目标至少需要一个知识点",
        ));
    }
    if items.len() > 100 {
        return Err(ServiceError::validation("items", "知识点不能超过 100 个"));
    }
    let mut seen = HashSet::new();
    let mut normalized = Vec::new();
    for item in &items {
        if !seen.insert(item.knowledge_point_id) {
            return Err(ServiceError::validation("items", "知识点不能重复"));
        }
        let _ = find_kp(pool, user_id, item.knowledge_point_id).await?;
        let target_level = item.target_level.unwrap_or(3);
        if !(1..=4).contains(&target_level) {
            return Err(ServiceError::validation(
                "targetLevel",
                "目标等级必须在 1 到 4 之间",
            ));
        }
        let weight = item.weight.unwrap_or(1.0);
        if !weight.is_finite() || weight <= 0.0 {
            return Err(ServiceError::validation("weight", "权重必须大于 0"));
        }
        normalized.push((item.knowledge_point_id, target_level, weight));
    }
    let now = Utc::now();
    let mut tx = pool.begin().await?;
    sqlx::query("DELETE FROM goal_knowledge_points WHERE goal_id = $1")
        .bind(goal_id)
        .execute(&mut *tx)
        .await?;
    for (kp_id, target_level, weight) in normalized {
        sqlx::query(
            "INSERT INTO goal_knowledge_points \
             (goal_id, knowledge_point_id, target_level, weight, created_at) \
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(goal_id)
        .bind(kp_id)
        .bind(target_level)
        .bind(weight)
        .bind(now)
        .execute(&mut *tx)
        .await?;
    }
    tx.commit().await?;
    goal_knowledge_points_for_goal(pool, user_id, goal_id, timezone).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(offset: i64) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 1, 1).expect("valid date") + chrono::Duration::days(offset)
    }

    fn point(
        channel: &str,
        score_percent: f64,
        quality: f64,
        occurred_on: NaiveDate,
        objective: bool,
    ) -> EvidencePoint {
        EvidencePoint {
            channel: channel.to_owned(),
            score_percent,
            quality,
            occurred_on,
            objective,
        }
    }

    #[test]
    fn same_day_evidence_is_quality_weighted_and_zero_is_not_neutral() {
        let today = day(0);
        let computation = compute_mastery(
            &[
                point("T", 100.0, 1.0, today, true),
                point("T", 0.0, 1.0, today, true),
                point("T", 60.0, 0.5, today, true),
            ],
            today,
        );
        // (100*1 + 0*1 + 60*0.5) / 2.5 = 52 -> M = 0.7 * 52 = 36.4
        assert!((computation.score - 36.4).abs() < 0.01);
        assert_eq!(computation.level_rank, 2);
    }

    #[test]
    fn channel_half_life_decays_after_90_days() {
        let today = day(0);
        let computation = compute_mastery(&[point("T", 100.0, 1.0, day(-90), true)], today);
        assert!((computation.score - 35.0).abs() < 0.01);
        assert_eq!(computation.level, "认识");
        assert!(computation.needs_review);
    }

    #[test]
    fn channels_are_weighted_t70_s20_r10() {
        let today = day(0);
        let computation = compute_mastery(
            &[
                point("T", 100.0, 1.0, today, true),
                point("S", 100.0, 1.0, today, false),
                point("R", 100.0, 1.0, today, false),
            ],
            today,
        );
        assert!((computation.score - 100.0).abs() < 0.01);
        assert_eq!(
            (
                computation.channel_scores[0],
                computation.channel_scores[1],
                computation.channel_scores[2]
            ),
            (70.0, 20.0, 10.0)
        );
        // 只有一次检验，即使总分达到 90 也只能是“熟练 · 待复测”。
        assert!(!computation.fully_mastered);
        assert!(computation.pending_retest);
        assert_eq!(computation.level_rank, 3);
    }

    #[test]
    fn full_mastery_requires_two_test_dates_seven_days_apart_and_an_objective_test() {
        let today = day(7);
        let eligible = compute_mastery(
            &[
                point("T", 100.0, 1.0, day(0), true),
                point("T", 100.0, 1.0, today, true),
                point("S", 100.0, 1.0, today, false),
                point("R", 100.0, 1.0, today, false),
            ],
            today,
        );
        assert!(eligible.fully_mastered);
        assert!(!eligible.pending_retest);
        assert_eq!(eligible.level, "完全掌握");

        let too_close = compute_mastery(
            &[
                point("T", 100.0, 1.0, day(0), true),
                point("T", 100.0, 1.0, day(6), true),
                point("S", 100.0, 1.0, day(6), false),
                point("R", 100.0, 1.0, day(6), false),
            ],
            day(6),
        );
        assert!(!too_close.fully_mastered);
        assert!(too_close.pending_retest);

        let no_objective = compute_mastery(
            &[
                point("T", 100.0, 1.0, day(0), false),
                point("T", 100.0, 1.0, today, false),
                point("S", 100.0, 1.0, today, false),
                point("R", 100.0, 1.0, today, false),
            ],
            today,
        );
        assert!(!no_objective.fully_mastered);
        assert!(no_objective.pending_retest);
    }

    #[test]
    fn a_ten_point_drop_from_peak_marks_needs_review() {
        // 最近一次检验恰好 90 天前：未触发“超过 90 天”，但相对峰值下降超过 10 分。
        let old_day = day(-90);
        let aged = compute_mastery(
            &[
                point("T", 100.0, 1.0, old_day, true),
                point("S", 100.0, 1.0, old_day, false),
                point("R", 100.0, 1.0, old_day, false),
            ],
            day(0),
        );
        assert!(aged.score < 90.0);
        assert!(aged.needs_review);
    }
}
