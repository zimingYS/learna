use chrono::{NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::config::AiProviderConfig;
use crate::modules::automation;
use crate::modules::kb;
use crate::modules::projects::GoalProgress;
use crate::modules::stats::ProjectPeriodStats;
use crate::modules::stats::service as stats_service;
use crate::shared::clock::learning_date_in_timezone;
use crate::shared::error::ServiceError;

use super::model::{
    AnalysisReport, CreateReportRequest, ReportList, ReportSettings, UpdateReportSettingsRequest,
    WeeklyRunSummary,
};
use super::repo;

pub async fn list_reports(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<ReportList, ServiceError> {
    require_project(pool, user_id, project_id).await?;
    let items = repo::list_reports(pool, user_id, project_id).await?;
    Ok(ReportList { items })
}

pub async fn get_report(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    report_id: Uuid,
) -> Result<AnalysisReport, ServiceError> {
    require_project(pool, user_id, project_id).await?;
    repo::find_report(pool, user_id, project_id, report_id)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn get_settings(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<ReportSettings, ServiceError> {
    require_project(pool, user_id, project_id).await?;
    Ok(repo::get_settings(pool, user_id, project_id)
        .await?
        .unwrap_or(ReportSettings {
            project_id,
            weekly_enabled: false,
        }))
}

pub async fn update_settings(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    request: UpdateReportSettingsRequest,
) -> Result<ReportSettings, ServiceError> {
    require_project(pool, user_id, project_id).await?;
    Ok(repo::upsert_settings(
        pool,
        user_id,
        project_id,
        request.weekly_enabled,
        Utc::now(),
    )
    .await?)
}

pub async fn generate_report(
    pool: &PgPool,
    config: &AiProviderConfig,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    request: CreateReportRequest,
) -> Result<AnalysisReport, ServiceError> {
    let project = require_project(pool, user_id, project_id).await?;
    let now = Utc::now();
    let today = learning_date_in_timezone(timezone, now)
        .map_err(|error| ServiceError::internal(format!("account timezone invalid: {error}")))?;

    let detail = crate::modules::projects::get_project_detail(pool, user_id, project_id).await?;
    let stats = stats_service::project_stats(pool, user_id, timezone, project_id).await?;

    let (report_type, period, title_label, stage_name) = match request.report_type.as_str() {
        "weekly" => ("weekly", stats.week.clone(), "周报", None),
        "monthly" => ("monthly", stats.last30_days.clone(), "月度回顾", None),
        "project" => ("project", stats.last30_days.clone(), "项目回顾", None),
        "stage" => {
            let stage_id = request.stage_id.ok_or_else(|| {
                ServiceError::validation("stageId", "stage report requires stageId")
            })?;
            let stage = detail
                .stages
                .iter()
                .find(|stage| stage.id == stage_id)
                .ok_or_else(|| {
                    ServiceError::validation("stageId", "stage does not belong to project")
                })?;
            (
                "stage",
                stats.last30_days.clone(),
                "阶段回顾",
                Some(stage.name.clone()),
            )
        }
        _ => {
            return Err(ServiceError::validation(
                "reportType",
                "reportType must be weekly, monthly, stage or project",
            ));
        }
    };
    let period_start = period.from;
    let period_end = period.to;
    if let Some(existing) = repo::find_report_period(
        pool,
        user_id,
        project_id,
        report_type,
        request.stage_id,
        period_start,
        period_end,
    )
    .await?
    {
        return Ok(existing);
    }

    let title = match &stage_name {
        Some(stage) => format!(
            "{} · {}（{} 至 {}）",
            project.name, stage, period_start, period_end
        ),
        None => format!(
            "{} · {}（{} 至 {}）",
            project.name, title_label, period_start, period_end
        ),
    };
    let risks = collect_risks(&period, &detail.goals, today);
    let risks_for_notifications = risks.clone();
    let base_content_md = render_markdown(
        &title,
        &period,
        &stats.week,
        &detail.goals,
        &risks,
        today,
        stats.active_days7,
        stats.active_days7.min(7),
        &stats.mastery,
        &stats.review,
    );
    let mut content_md = base_content_md.clone();
    let mut citations = serde_json::json!([]);
    let mut ai_generated = false;
    let mut model = None;
    match crate::modules::ai::generate_report_analysis(
        pool,
        config,
        user_id,
        project_id,
        &base_content_md,
    )
    .await
    {
        Ok(Some(analysis)) => {
            content_md.push_str("\n\n## AI 分析（由 AI 生成）\n\n");
            content_md.push_str(analysis.content.trim());
            citations = serde_json::json!(analysis.citations);
            ai_generated = true;
            model = Some(analysis.model);
        }
        Ok(None) => {}
        Err(error) => {
            tracing::warn!(%error, %user_id, %project_id, "report AI analysis failed");
        }
    }
    let inserted = repo::insert_report(
        pool,
        Uuid::now_v7(),
        user_id,
        project_id,
        report_type,
        request.stage_id,
        period_start,
        period_end,
        &title,
        &content_md,
        &citations,
        &serde_json::Value::Array(risks),
        ai_generated,
        model.as_deref(),
        now,
    )
    .await?;
    match inserted {
        Some(report) => {
            if let Err(error) = notify_risks(
                pool,
                user_id,
                project_id,
                &risks_for_notifications,
                period_end,
            )
            .await
            {
                tracing::warn!(%error, %user_id, %project_id, "failed to create risk notifications");
            }
            if let Err(error) = store_report_in_kb(pool, user_id, project_id, &report).await {
                tracing::warn!(
                    %error,
                    %user_id,
                    %project_id,
                    report_id = %report.id,
                    "failed to store report in knowledge base"
                );
                return Ok(report);
            }
            repo::find_report(pool, user_id, project_id, report.id)
                .await?
                .ok_or(ServiceError::NotFound)
        }
        None => repo::find_report_period(
            pool,
            user_id,
            project_id,
            report_type,
            request.stage_id,
            period_start,
            period_end,
        )
        .await?
        .ok_or(ServiceError::NotFound),
    }
}

pub async fn run_weekly_reports(
    pool: &PgPool,
    config: &AiProviderConfig,
    user_id: Uuid,
    _today: NaiveDate,
) -> Result<WeeklyRunSummary, ServiceError> {
    let timezone: Option<String> = sqlx::query_scalar("SELECT timezone FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    let Some(timezone) = timezone else {
        return Ok(WeeklyRunSummary { generated: 0 });
    };
    let projects = repo::weekly_enabled_projects(pool, user_id).await?;
    let mut generated = 0;
    for project_id in projects {
        let before: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM analysis_reports \
             WHERE user_id = $1 AND project_id = $2 AND report_type = 'weekly'",
        )
        .bind(user_id)
        .bind(project_id)
        .fetch_one(pool)
        .await?;
        generate_report(
            pool,
            config,
            user_id,
            &timezone,
            project_id,
            CreateReportRequest {
                report_type: "weekly".to_owned(),
                stage_id: None,
            },
        )
        .await?;
        let after: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM analysis_reports \
             WHERE user_id = $1 AND project_id = $2 AND report_type = 'weekly'",
        )
        .bind(user_id)
        .bind(project_id)
        .fetch_one(pool)
        .await?;
        if after > before {
            generated += 1;
        }
    }
    Ok(WeeklyRunSummary { generated })
}

pub async fn run_monthly_reports(
    pool: &PgPool,
    config: &AiProviderConfig,
    user_id: Uuid,
) -> Result<WeeklyRunSummary, ServiceError> {
    let timezone: Option<String> = sqlx::query_scalar("SELECT timezone FROM users WHERE id = $1")
        .bind(user_id)
        .fetch_optional(pool)
        .await?;
    let Some(timezone) = timezone else {
        return Ok(WeeklyRunSummary { generated: 0 });
    };
    let projects = crate::modules::projects::list_projects(pool, user_id, Some("active")).await?;
    let mut generated = 0;
    for project in projects {
        let before: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM analysis_reports \
             WHERE user_id = $1 AND project_id = $2 AND report_type = 'monthly'",
        )
        .bind(user_id)
        .bind(project.id)
        .fetch_one(pool)
        .await?;
        generate_report(
            pool,
            config,
            user_id,
            &timezone,
            project.id,
            CreateReportRequest {
                report_type: "monthly".to_owned(),
                stage_id: None,
            },
        )
        .await?;
        let after: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM analysis_reports \
             WHERE user_id = $1 AND project_id = $2 AND report_type = 'monthly'",
        )
        .bind(user_id)
        .bind(project.id)
        .fetch_one(pool)
        .await?;
        if after > before {
            generated += 1;
        }
    }
    Ok(WeeklyRunSummary { generated })
}

async fn require_project(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
) -> Result<crate::modules::projects::ProjectRef, ServiceError> {
    crate::modules::projects::fetch_project_ref(pool, user_id, project_id)
        .await?
        .ok_or(ServiceError::NotFound)
}

async fn store_report_in_kb(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    report: &AnalysisReport,
) -> Result<(), ServiceError> {
    let tree = kb::service::get_tree(pool, user_id, project_id).await?;
    let folder_id = match tree
        .folders
        .into_iter()
        .find(|folder| folder.parent_id.is_none() && folder.name == "分析报告")
    {
        Some(folder) => folder.id,
        None => {
            let folder = kb::service::create_folder(
                pool,
                user_id,
                project_id,
                kb::CreateFolderRequest {
                    name: Some("分析报告".to_owned()),
                    parent_id: None,
                },
            )
            .await?;
            folder.id
        }
    };
    let document = kb::service::create_document(
        pool,
        user_id,
        project_id,
        kb::CreateDocumentRequest {
            title: Some(report.title.clone()),
            folder_id: Some(folder_id),
            content_md: Some(report.content_md.clone()),
            ai_excluded: Some(false),
        },
    )
    .await?;
    repo::set_report_kb_document(pool, user_id, report.id, document.id, Utc::now()).await?;
    Ok(())
}

/// Create one in-app risk notification per risk kind/goal, deduplicated for
/// seven days per project (and per goal when the risk belongs to a goal).
async fn notify_risks(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    risks: &[serde_json::Value],
    period_end: NaiveDate,
) -> Result<(), sqlx::Error> {
    for risk in risks {
        let Some(code) = risk["code"].as_str() else {
            continue;
        };
        let goal_id = risk["goalId"]
            .as_str()
            .and_then(|raw| Uuid::parse_str(raw).ok());
        let recent: bool = sqlx::query_scalar(
            "SELECT EXISTS(SELECT 1 FROM notifications \
             WHERE user_id = $1 AND project_id = $2 AND kind = 'risk' \
               AND related_type = $3 AND related_id IS NOT DISTINCT FROM $4 \
               AND created_at > now() - interval '7 days')",
        )
        .bind(user_id)
        .bind(project_id)
        .bind(code)
        .bind(goal_id)
        .fetch_one(pool)
        .await?;
        if recent {
            continue;
        }
        let subject = goal_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "project".to_owned());
        let dedupe_key = format!("risk:{project_id}:{code}:{subject}:{period_end}");
        automation::service::insert_notification(
            pool,
            user_id,
            Some(project_id),
            "risk",
            "学习风险提醒",
            risk["message"].as_str().unwrap_or("发现需要关注的学习风险"),
            Some(code),
            goal_id,
            &dedupe_key,
        )
        .await?;
    }
    Ok(())
}

fn collect_risks(
    period: &ProjectPeriodStats,
    goals: &[crate::modules::projects::Goal],
    today: NaiveDate,
) -> Vec<serde_json::Value> {
    let mut risks = Vec::new();
    for goal in goals {
        if goal.completed_at.is_none()
            && goal.due_date.map(|due| due <= today).unwrap_or(false)
            && goal.progress.percent != Some(100)
        {
            risks.push(serde_json::json!({
                "code": "goal_deadline_passed",
                "goalId": goal.id,
                "message": format!("目标「{}」已过截止日期且尚未达成", goal.title),
            }));
        }
        if goal.completed_at.is_none() && goal.due_date.is_none() && goal.progress.percent.is_none()
        {
            risks.push(serde_json::json!({
                "code": "goal_progress_unknown",
                "goalId": goal.id,
                "message": format!("目标「{}」当前进度未知，建议补充证据或调整标准", goal.title),
            }));
        }
    }
    if let Some(percent) = period.plan_completion.percent
        && percent < 50
        && period.plan_completion.planned > 0
    {
        risks.push(serde_json::json!({
            "code": "plan_completion_low",
            "message": format!("计划完成率偏低（{percent}%），可检查任务粒度与安排"),
        }));
    }
    if let Some(percent) = period.plan_adjustment.percent
        && percent > 20.0
    {
        risks.push(serde_json::json!({
            "code": "plan_adjustment_high",
            "message": format!("计划调整率偏高（{percent:.1}%），建议减少同日排期或拆分任务"),
        }));
    }
    if let Some(ratio) = period.estimate_variance.median_ratio
        && ratio > 1.5
    {
        risks.push(serde_json::json!({
            "code": "estimate_variance_high",
            "message": format!("实际用时中位数为估时的 {ratio:.2} 倍，建议提高估时"),
        }));
    }
    risks
}

fn progress_text(progress: &GoalProgress) -> String {
    let Some(percent) = progress.percent else {
        return "未知/待评估".to_owned();
    };
    match (progress.done, progress.total) {
        (Some(done), Some(total)) => format!("{percent}%（{done}/{total}）"),
        _ => format!("{percent}%"),
    }
}

fn percent_text(percent: Option<i64>) -> String {
    percent
        .map(|value| format!("{value}%"))
        .unwrap_or_else(|| "暂无样本".to_owned())
}

#[allow(clippy::too_many_arguments)]
fn render_markdown(
    title: &str,
    period: &ProjectPeriodStats,
    week: &ProjectPeriodStats,
    goals: &[crate::modules::projects::Goal],
    risks: &[serde_json::Value],
    today: NaiveDate,
    active_days7: i64,
    active_days_in_period: i64,
    mastery: &crate::modules::stats::MasteryOverview,
    review: &crate::modules::stats::ReviewOverview,
) -> String {
    let mut lines = Vec::new();
    lines.push(format!("# {title}"));
    lines.push(String::new());
    lines.push(format!(
        "- 周期：{} 至 {}\n- 生成日期：{today}\n- 数据来源：Learna 学习档案与计划记录",
        period.from, period.to
    ));
    lines.push(String::new());
    lines.push("## 学习投入".to_owned());
    lines.push(format!(
        "- 项目学习时长：{} 分钟（约 {:.1} 小时）",
        period.total_minutes,
        period.total_minutes as f64 / 60.0
    ));
    lines.push(format!(
        "- 近 7 天活跃天数：{active_days7} 天内 {active_days_in_period} 天"
    ));
    lines.push(format!(
        "- 本周（{} 至 {}）学习时长：{} 分钟",
        week.from, week.to, week.total_minutes
    ));
    lines.push(String::new());
    lines.push("## 计划执行".to_owned());
    lines.push(format!(
        "- 计划完成：{}/{}（完成率 {}）",
        period.plan_completion.done,
        period.plan_completion.planned,
        percent_text(period.plan_completion.percent)
    ));
    lines.push(format!(
        "- 计划调整：{}/{}（调整率 {}）",
        period.plan_adjustment.adjusted,
        period.plan_adjustment.planned,
        period
            .plan_adjustment
            .percent
            .map(|value| format!("{value:.1}%"))
            .unwrap_or_else(|| "暂无样本".to_owned())
    ));
    lines.push(String::new());
    lines.push("## 估时校准".to_owned());
    lines.push(format!(
        "- 估时偏差：{}（样本 {}）",
        period
            .estimate_variance
            .median_ratio
            .map(|ratio| format!("实际用时约为估时的 {ratio:.2} 倍"))
            .unwrap_or_else(|| "暂无样本".to_owned()),
        period.estimate_variance.sample_count
    ));
    lines.push(String::new());
    lines.push("## 目标进度".to_owned());
    if goals.is_empty() {
        lines.push("- 暂无目标数据".to_owned());
    } else {
        for goal in goals {
            let due = goal
                .due_date
                .map(|date| format!("，截止 {date}"))
                .unwrap_or_default();
            let status = if goal.completed_at.is_some() {
                "已完成"
            } else {
                "进行中"
            };
            lines.push(format!(
                "- {}：{}（{status}{due}）",
                goal.title,
                progress_text(&goal.progress)
            ));
        }
    }
    lines.push(String::new());
    lines.push("## 掌握度与复习".to_owned());
    if mastery.knowledge_points == 0 {
        lines.push("- 暂无知识点数据".to_owned());
    } else {
        lines.push(format!(
            "- 知识点：{} 个，平均掌握度 {}，完全掌握 {} 个，需复习 {} 个",
            mastery.knowledge_points,
            mastery
                .average_score
                .map(|score| format!("{score:.1}"))
                .unwrap_or_else(|| "未知".to_owned()),
            mastery.fully_mastered,
            mastery.needs_review
        ));
    }
    lines.push(format!(
        "- 复习卡：今日到期 {} 张，逾期 {} 张，今日新卡可学 {} 张，今日已复习 {} 张",
        review.due_today, review.overdue, review.new_available, review.reviews_today
    ));
    lines.push(format!(
        "- 按时复习率：{}",
        review
            .on_time_rate
            .map(|rate| format!("{rate:.1}%"))
            .unwrap_or_else(|| "暂无样本".to_owned())
    ));
    lines.push(String::new());
    lines.push("## 风险与建议".to_owned());
    if risks.is_empty() {
        lines.push("- 暂无显著风险，保持当前节奏。".to_owned());
    } else {
        for risk in risks {
            lines.push(format!(
                "- {}",
                risk["message"].as_str().unwrap_or("发现需要关注的事项")
            ));
        }
    }
    lines.push(String::new());
    lines.push("> 本报告由 Learna 基于档案与计划数据生成；风险提示仅供参考。".to_owned());
    lines.join("\n")
}
