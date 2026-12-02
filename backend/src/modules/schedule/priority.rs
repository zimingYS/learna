//! M04 动态优先级：可解释规则评分 + 按日超载建议。
//!
//! 规则评分只做「推荐值」，不覆盖用户设置的 `importance_level`。所有分数与原因
//! 都能从项目截止日期、阶段/任务、近 7 天投入与 M02 调度配置回溯；不引入黑盒模型。

use std::collections::HashMap;

use chrono::{DateTime, Duration, Utc};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use super::priority_dto::{PriorityItem, PriorityListData, ScheduleSuggestionData, SuggestionItem};
use super::rules;

#[derive(Debug, sqlx::FromRow)]
struct ProjectMetrics {
    project_id: Uuid,
    project_name: String,
    status: String,
    importance_level: i16,

    deadline_at: Option<DateTime<Utc>>,
    total_stages: i64,
    completed_stages: i64,
    open_tasks: i64,
    recent_minutes: i64,
    recent_active_days: i64,
    last_started_at: Option<DateTime<Utc>>,
}

pub async fn list(pool: &PgPool, owner_id: Uuid) -> crate::shared::AppResult<PriorityListData> {
    let metrics = sqlx::query_as::<_, ProjectMetrics>(
        r#"
        SELECT p.id AS project_id, p.name AS project_name, p.status,
               p.importance_level, p.deadline_at,
               (SELECT COUNT(*) FROM stages s
                    JOIN roadmaps r ON r.id = s.roadmap_id
                    WHERE r.project_id = p.id) AS total_stages,
               (SELECT COUNT(*) FROM stages s
                    JOIN roadmaps r ON r.id = s.roadmap_id
                    WHERE r.project_id = p.id AND s.status = 'completed') AS completed_stages,
               (SELECT COUNT(*) FROM learning_tasks t
                    WHERE t.project_id = p.id AND t.deleted_at IS NULL
                      AND t.status NOT IN ('completed', 'cancelled')) AS open_tasks,
               (SELECT COALESCE(SUM(duration_minutes), 0)::bigint
                    FROM learning_sessions ls
                    WHERE ls.owner_id = p.owner_id AND ls.primary_project_id = p.id
                      AND ls.deleted_at IS NULL
                      AND ls.started_at >= now() - interval '7 days') AS recent_minutes,
               (SELECT COUNT(DISTINCT (ls.started_at AT TIME ZONE 'Asia/Shanghai')::date)::bigint
                    FROM learning_sessions ls
                    WHERE ls.owner_id = p.owner_id AND ls.primary_project_id = p.id
                      AND ls.deleted_at IS NULL
                      AND ls.started_at >= now() - interval '7 days') AS recent_active_days,
               (SELECT MAX(ls.started_at) FROM learning_sessions ls
                    WHERE ls.owner_id = p.owner_id AND ls.primary_project_id = p.id
                      AND ls.deleted_at IS NULL) AS last_started_at
        FROM learning_projects p
        WHERE p.owner_id = $1 AND p.status IN ('active', 'paused')
        ORDER BY p.updated_at DESC, p.id DESC
        "#,
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;

    let markers = load_markers(pool, owner_id).await?;
    let commitment_rules = load_commitment_rules(pool, owner_id).await?;

    let now = Utc::now();
    let mut items = Vec::with_capacity(metrics.len());
    for metric in metrics {
        let mut score = i32::from(metric.importance_level - 1) * 10;
        let mut reasons = vec![format!("基础重要程度 I{}", metric.importance_level)];

        let deadline_risk = deadline_points(metric.deadline_at, now, &mut score, &mut reasons);
        if metric.total_stages > 0 {
            let gap = (metric.total_stages - metric.completed_stages) as i32;
            let points = (gap * 10 / metric.total_stages.max(1) as i32).min(10);
            score += points;
            reasons.push(format!("阶段未完成 {}/{}", gap, metric.total_stages));
        }
        if metric.open_tasks > 0 {
            score += i32::try_from(metric.open_tasks.min(10)).unwrap_or(10);
            reasons.push(format!("未完成任务 {} 个", metric.open_tasks));
        }
        let inactive = metric
            .last_started_at
            .is_none_or(|last| last < now - Duration::days(7));
        if inactive {
            score += 5;
            reasons.push("近 7 天无投入".to_string());
        } else {
            score += ((metric.recent_minutes / 60).min(10)) as i32;
            reasons.push(format!("近 7 天投入 {} 分钟", metric.recent_minutes));
        }

        let mut project_markers = markers.get(&metric.project_id).cloned().unwrap_or_default();
        project_markers.sort();
        for marker in &project_markers {
            match marker.as_str() {
                "this_week_focus" => {
                    score += 15;
                    reasons.push("本周重点 +15".to_string());
                }
                "sprint" => {
                    score += 20;
                    reasons.push("冲刺项目 +20".to_string());
                }
                "minimum_commitment" => {
                    score -= 10;
                    reasons.push("保持最低投入 -10".to_string());
                }
                "reduced_commitment" => {
                    score -= 15;
                    reasons.push("降低投入 -15".to_string());
                }
                "paused_commitment" => {
                    score -= 40;
                    reasons.push("暂停投入 -40".to_string());
                }
                _ => {}
            }
        }

        let (commitment_risk, commitment_note) = commitment_risk(
            commitment_rules.get(&metric.project_id),
            metric.recent_minutes,
            metric.recent_active_days,
        );
        if let Some(note) = commitment_note {
            reasons.push(note);
        }

        score = score.clamp(0, 100);
        let confidence =
            if metric.total_stages + metric.open_tasks > 0 || metric.last_started_at.is_some() {
                "medium"
            } else {
                "low"
            };

        items.push(PriorityItem {
            project_id: metric.project_id,
            project_name: metric.project_name,
            status: metric.status,
            importance_level: metric.importance_level,
            priority_score: score,
            priority_reasons: reasons,
            deadline_risk,
            commitment_risk,
            confidence: confidence.to_string(),
        });
    }

    items.sort_by(|left, right| {
        right
            .priority_score
            .cmp(&left.priority_score)
            .then_with(|| left.project_name.cmp(&right.project_name))
    });

    Ok(PriorityListData {
        items,
        generated_at: now,
    })
}

pub async fn suggestions(
    pool: &PgPool,
    owner_id: Uuid,
    date: Option<&str>,
) -> crate::shared::AppResult<ScheduleSuggestionData> {
    let date = match date {
        Some(value) => rules::parse_date_arg(value)?,
        None => rules::china_today(),
    };
    let priorities = list(pool, owner_id).await?;

    let target_minutes: i32 = sqlx::query_scalar(
        "SELECT target_minutes FROM daily_learning_goals WHERE owner_id = $1 AND goal_date = $2",
    )
    .bind(owner_id)
    .bind(date)
    .fetch_optional(pool)
    .await?
    .unwrap_or(0);

    let scheduled_minutes: i32 = sqlx::query_scalar(
        "SELECT COALESCE(SUM(planned_minutes), 0)::int FROM scheduled_activities \
         WHERE owner_id = $1 AND scheduled_date = $2 AND status IN ('proposed', 'scheduled')",
    )
    .bind(owner_id)
    .bind(date)
    .fetch_one(pool)
    .await?;

    let remaining_minutes = (target_minutes - scheduled_minutes).max(0);
    let total_score: i32 = priorities
        .items
        .iter()
        .map(|item| item.priority_score)
        .sum();
    let mut items = Vec::new();
    for item in &priorities.items {
        let suggested_minutes = if remaining_minutes > 0 && total_score > 0 {
            ((remaining_minutes as i64 * i64::from(item.priority_score)) / i64::from(total_score))
                .max(0) as i32
        } else {
            0
        };
        items.push(SuggestionItem {
            project_id: item.project_id,
            project_name: item.project_name.clone(),
            priority_score: item.priority_score,
            suggested_minutes,
            reason: item.priority_reasons.first().cloned().unwrap_or_default(),
        });
    }

    let over_budget = target_minutes > 0 && scheduled_minutes > target_minutes;
    let mut advice = Vec::new();
    if target_minutes == 0 {
        advice.push("尚未设置当日学习目标，建议先在「学习计划」设置目标分钟数".to_string());
    }
    if over_budget {
        advice.push(format!(
            "已安排 {scheduled_minutes} 分钟，超出目标 {} 分钟；建议顺延低优先级项目或调整目标",
            scheduled_minutes - target_minutes
        ));
    }
    if priorities.items.is_empty() {
        advice.push("没有进行中的项目，无法生成建议".to_string());
    }

    Ok(ScheduleSuggestionData {
        date,
        target_minutes,
        scheduled_minutes,
        remaining_minutes,
        over_budget,
        items,
        advice,
        generated_at: Utc::now(),
    })
}

fn deadline_points(
    deadline_at: Option<DateTime<Utc>>,
    now: DateTime<Utc>,
    score: &mut i32,
    reasons: &mut Vec<String>,
) -> String {
    let Some(deadline) = deadline_at else {
        return "none".to_string();
    };
    let days = (deadline - now).num_days();
    let (points, risk, label) = if days < 0 {
        (35, "high", "已逾期")
    } else if days <= 3 {
        (30, "high", "3 天内截止")
    } else if days <= 7 {
        (25, "medium", "7 天内截止")
    } else if days <= 14 {
        (15, "medium", "14 天内截止")
    } else if days <= 30 {
        (10, "low", "30 天内截止")
    } else {
        (5, "low", "远期截止")
    };
    *score += points;
    reasons.push(format!("{label} +{points}"));
    risk.to_string()
}

async fn load_markers(
    pool: &PgPool,
    owner_id: Uuid,
) -> crate::shared::AppResult<HashMap<Uuid, Vec<String>>> {
    let rows = sqlx::query(
        "SELECT project_id, marker_type FROM project_priority_overrides \
         WHERE owner_id = $1 AND status = 'active'",
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;
    let mut result: HashMap<Uuid, Vec<String>> = HashMap::new();
    for row in rows {
        let project_id: Uuid = row.get("project_id");
        let marker: String = row.get("marker_type");
        result.entry(project_id).or_default().push(marker);
    }
    Ok(result)
}

async fn load_commitment_rules(
    pool: &PgPool,
    owner_id: Uuid,
) -> crate::shared::AppResult<HashMap<Uuid, Vec<(String, String, i32)>>> {
    let rows = sqlx::query(
        "SELECT project_id, period_type, metric_type, target_value \
         FROM project_commitment_rules WHERE owner_id = $1 AND enabled = true",
    )
    .bind(owner_id)
    .fetch_all(pool)
    .await?;
    let mut result: HashMap<Uuid, Vec<(String, String, i32)>> = HashMap::new();
    for row in rows {
        let project_id: Uuid = row.get("project_id");
        result.entry(project_id).or_default().push((
            row.get("period_type"),
            row.get("metric_type"),
            row.get("target_value"),
        ));
    }
    Ok(result)
}

fn commitment_risk(
    rules: Option<&Vec<(String, String, i32)>>,
    recent_minutes: i64,
    recent_days: i64,
) -> (String, Option<String>) {
    let Some(rules) = rules else {
        return ("none".to_string(), None);
    };
    if rules.is_empty() {
        return ("none".to_string(), None);
    }

    let mut risk = "low";
    for (period, metric, target) in rules {
        // v1 只近似评估周/日/月目标的最近投入，解释中明示是“近 7 天”口径。
        let weekly_target = match period.as_str() {
            "daily" => i64::from(*target) * 7,
            "monthly" => (i64::from(*target) / 4).max(1),
            _ => i64::from(*target),
        };
        let achieved = if metric == "learning_days" {
            recent_days
        } else {
            recent_minutes
        };
        if achieved * 2 < weekly_target {
            risk = "high";
        } else if achieved < weekly_target && risk != "high" {
            risk = "medium";
        }
    }
    (
        risk.to_string(),
        Some("存在投入保障规则，按近 7 天投入估算风险".to_string()),
    )
}
