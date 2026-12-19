use chrono::NaiveDate;
use uuid::Uuid;

use crate::modules::attachments::model::AiAttachmentRow;
use crate::modules::kb::KbDocument;
use crate::modules::planning::PlanItem;
use crate::modules::projects::ProjectDetail;
use crate::modules::records::ArchiveEntry;
use crate::modules::reports::AnalysisReport;
use crate::modules::sharing::repo::AiSharedEntryRow;

use super::model::Citation;
use super::p0;

const MAX_CONTEXT_CHARS: usize = 16_000;
const MAX_GOALS: usize = 50;
const MAX_TASKS: usize = 100;
const MAX_PLAN_ITEMS: usize = 100;
const MAX_RECORD_ENTRIES: usize = 100;
const MAX_KB_DOCS: usize = 20;
const MAX_REPORTS: usize = 10;
const MAX_ATTACHMENTS: usize = 20;
const MAX_SHARED_ENTRIES: usize = 40;
const MAX_KB_CONTENT_CHARS: usize = 2_000;
const MAX_LABEL_CHARS: usize = 80;
const MAX_SHORT_TEXT_CHARS: usize = 200;

/// V0.5 context sources beyond the original project/planning/records/KB set.
#[derive(Default)]
pub struct ContextExtras<'a> {
    pub reports: &'a [AnalysisReport],
    pub attachments: &'a [AiAttachmentRow],
    pub shared_entries: &'a [AiSharedEntryRow],
}

#[derive(Debug, Clone)]
pub struct BuiltContext {
    pub sources: Vec<Citation>,
    pub prompt: String,
    pub redactions: Vec<&'static str>,
}

struct Builder {
    prompt: String,
    sources: Vec<Citation>,
    redactions: Vec<&'static str>,
    used_chars: usize,
    full: bool,
}

impl Builder {
    fn new(today: NaiveDate) -> Self {
        let prompt =
            format!("当前学习日：{today}\n\n以下是当前项目的只读上下文（方括号编号用于引用）：\n");
        let used_chars = prompt.chars().count();
        Self {
            prompt,
            sources: Vec::new(),
            redactions: Vec::new(),
            used_chars,
            full: false,
        }
    }

    fn push_source(
        &mut self,
        kind: &str,
        id: Uuid,
        label: &str,
        href: String,
        version: Option<i32>,
        raw_line: String,
    ) -> bool {
        if self.full {
            return false;
        }

        let redaction = p0::redact(&raw_line);
        p0::merge_categories(&mut self.redactions, &redaction.categories);

        let index = self.sources.len() + 1;
        let line = format!("[{index}] {}\n", redaction.text);
        let line_chars = line.chars().count();
        if self.used_chars + line_chars > MAX_CONTEXT_CHARS {
            self.full = true;
            return false;
        }

        self.sources.push(Citation {
            index: index as i32,
            kind: kind.to_owned(),
            id,
            label: clip_chars(label, MAX_LABEL_CHARS),
            href,
            version,
        });
        self.prompt.push_str(&line);
        self.used_chars += line_chars;
        true
    }
}

fn clip_chars(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_owned();
    }
    let clipped: String = value.chars().take(limit).collect();
    format!("{clipped}…")
}

pub fn build_context(
    detail: &ProjectDetail,
    plan_items: &[PlanItem],
    record_entries: &[(NaiveDate, ArchiveEntry)],
    documents: &[KbDocument],
    extras: &ContextExtras<'_>,
    today: NaiveDate,
) -> BuiltContext {
    let mut builder = Builder::new(today);
    let project = &detail.project;

    builder.push_source(
        "project",
        project.id,
        &project.name,
        format!("/projects/{}", project.id),
        None,
        format!(
            "project id={} name=\"{}\" status={} description=\"{}\"",
            project.id,
            clip_chars(&project.name, 120),
            project.status,
            clip_chars(&project.description, 500)
        ),
    );

    let mut goals: Vec<_> = detail.goals.iter().collect();
    goals.sort_by(|left, right| {
        left.created_at
            .cmp(&right.created_at)
            .then_with(|| left.id.cmp(&right.id))
    });
    for goal in goals.into_iter().take(MAX_GOALS) {
        let progress_counts = match (goal.progress.done, goal.progress.total) {
            (Some(done), Some(total)) => format!(" ({done}/{total})"),
            _ => String::new(),
        };
        let description = if goal.description.trim().is_empty() {
            String::new()
        } else {
            format!(
                " description=\"{}\"",
                clip_chars(&goal.description, MAX_SHORT_TEXT_CHARS)
            )
        };
        let progress_percent = goal
            .progress
            .percent
            .map(|percent| format!("{percent}%"))
            .unwrap_or_else(|| "unknown".to_owned());
        let line = format!(
            "goal id={} title=\"{}\" criterion={} progress={} ({}/{} computable){}{}",
            goal.id,
            clip_chars(&goal.title, MAX_SHORT_TEXT_CHARS),
            goal.criterion_type,
            progress_percent,
            goal.progress.computable_count,
            goal.progress.total_count,
            progress_counts,
            description
        );
        if !builder.push_source(
            "goal",
            goal.id,
            &goal.title,
            format!("/projects/{}#goals", project.id),
            None,
            line,
        ) {
            break;
        }
    }

    let mut tasks: Vec<_> = detail.tasks.iter().collect();
    tasks.sort_by(|left, right| {
        left.created_at
            .cmp(&right.created_at)
            .then_with(|| left.id.cmp(&right.id))
    });
    for task in tasks.into_iter().take(MAX_TASKS) {
        let status = if task.completed_at.is_some() {
            "completed"
        } else {
            "open"
        };
        let goal_id = task
            .goal_id
            .map(|id| id.to_string())
            .unwrap_or_else(|| "none".to_owned());
        let notes = if task.notes.trim().is_empty() {
            String::new()
        } else {
            format!(
                " notes=\"{}\"",
                clip_chars(&task.notes, MAX_SHORT_TEXT_CHARS)
            )
        };
        let line = format!(
            "task id={} title=\"{}\" status={} goalId={}{}",
            task.id,
            clip_chars(&task.title, MAX_SHORT_TEXT_CHARS),
            status,
            goal_id,
            notes
        );
        if !builder.push_source(
            "task",
            task.id,
            &task.title,
            format!("/projects/{}#tasks", project.id),
            None,
            line,
        ) {
            break;
        }
    }

    let mut plans: Vec<_> = plan_items.iter().collect();
    plans.sort_by(|left, right| {
        left.planned_for
            .cmp(&right.planned_for)
            .then_with(|| left.created_at.cmp(&right.created_at))
            .then_with(|| left.id.cmp(&right.id))
    });
    for item in plans.into_iter().take(MAX_PLAN_ITEMS) {
        let line = format!(
            "plan_item id={} date={} status={} taskId={} taskTitle=\"{}\"",
            item.id,
            item.planned_for,
            item.status,
            item.task.id,
            clip_chars(&item.task.title, MAX_SHORT_TEXT_CHARS)
        );
        let label = format!("{} {}", item.planned_for, item.task.title);
        if !builder.push_source("plan_item", item.id, &label, "/".to_owned(), None, line) {
            break;
        }
    }

    let mut records: Vec<_> = record_entries
        .iter()
        .filter(|(_, entry)| !entry.ai_excluded)
        .collect();
    records.sort_by(|left, right| {
        left.0
            .cmp(&right.0)
            .then_with(|| left.1.occurred_at.cmp(&right.1.occurred_at))
            .then_with(|| left.1.id.cmp(&right.1.id))
    });
    for (date, entry) in records.into_iter().take(MAX_RECORD_ENTRIES) {
        let line = format!(
            "record_entry id={} date={} minutes={} content=\"{}\"",
            entry.id,
            date,
            entry.minutes,
            clip_chars(&entry.content, MAX_SHORT_TEXT_CHARS)
        );
        let label = format!("{} {}", date, clip_chars(&entry.content, 60));
        if !builder.push_source(
            "record_entry",
            entry.id,
            &label,
            format!("/archives/{date}"),
            None,
            line,
        ) {
            break;
        }
    }

    let mut docs: Vec<_> = documents
        .iter()
        .filter(|document| !document.ai_excluded)
        .collect();
    docs.sort_by(|left, right| {
        right
            .updated_at
            .cmp(&left.updated_at)
            .then_with(|| left.id.cmp(&right.id))
    });
    for document in docs.into_iter().take(MAX_KB_DOCS) {
        let version = document.current_version;
        let line = format!(
            "kb_document id={} title=\"{}\" version={} content=\"{}\"",
            document.id,
            clip_chars(&document.title, MAX_SHORT_TEXT_CHARS),
            version
                .map(|value| format!("v{value}"))
                .unwrap_or_else(|| "unknown".to_owned()),
            clip_chars(&document.content_md, MAX_KB_CONTENT_CHARS)
        );
        if !builder.push_source(
            "kb_document",
            document.id,
            &document.title,
            format!("/projects/{}/kb/documents/{}", project.id, document.id),
            version,
            line,
        ) {
            break;
        }
    }

    let mut reports: Vec<_> = extras.reports.iter().collect();
    reports.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| left.id.cmp(&right.id))
    });
    for report in reports.into_iter().take(MAX_REPORTS) {
        let line = format!(
            "analysis_report id={} title=\"{}\" type={} period={}..{} content=\"{}\"",
            report.id,
            clip_chars(&report.title, MAX_SHORT_TEXT_CHARS),
            report.report_type,
            report.period_start,
            report.period_end,
            clip_chars(&report.content_md, MAX_KB_CONTENT_CHARS)
        );
        if !builder.push_source(
            "analysis_report",
            report.id,
            &report.title,
            format!("/projects/{}/reports", project.id),
            None,
            line,
        ) {
            break;
        }
    }

    for attachment in extras.attachments.iter().take(MAX_ATTACHMENTS) {
        let Some(text) = attachment.extracted_text.as_deref() else {
            continue;
        };
        if text.trim().is_empty() {
            continue;
        }
        let line = format!(
            "attachment id={} fileName=\"{}\" extractedText=\"{}\"",
            attachment.id,
            clip_chars(&attachment.file_name, MAX_SHORT_TEXT_CHARS),
            clip_chars(text, MAX_KB_CONTENT_CHARS)
        );
        if !builder.push_source(
            "attachment",
            attachment.id,
            &attachment.file_name,
            format!("/projects/{}/kb", project.id),
            None,
            line,
        ) {
            break;
        }
    }

    for entry in extras.shared_entries.iter().take(MAX_SHARED_ENTRIES) {
        let line = format!(
            "shared_record id={} sourceProject=\"{}\" date={} minutes={} content=\"{}\"",
            entry.entry_id,
            clip_chars(&entry.source_project_name, MAX_SHORT_TEXT_CHARS),
            entry.learned_on,
            entry.minutes,
            clip_chars(&entry.content, MAX_SHORT_TEXT_CHARS)
        );
        if !builder.push_source(
            "shared_record",
            entry.entry_id,
            &entry.source_project_name,
            format!("/projects/{}", project.id),
            None,
            line,
        ) {
            break;
        }
    }

    BuiltContext {
        sources: builder.sources,
        prompt: builder.prompt,
        redactions: builder.redactions,
    }
}

#[cfg(test)]
mod tests {
    use crate::modules::kb::KbDocument;
    use crate::modules::projects::{GoalProgress, Project};
    use crate::modules::records::ArchiveEntry;
    use chrono::Utc;

    use super::*;

    fn project_without_goals_or_tasks() -> ProjectDetail {
        let now = Utc::now();
        ProjectDetail {
            project: Project {
                id: Uuid::now_v7(),
                name: "考研复习".to_owned(),
                description: String::new(),
                outcome: String::new(),
                current_level: String::new(),
                weekly_minutes: None,
                status: "active".to_owned(),
                ai_excluded: false,
                project_type: "other".to_owned(),
                parent_project_id: None,
                start_date: None,
                due_date: None,
                priority: None,
                is_required: true,
                weight: 1.0,
                template_id: None,
                template_version: None,
                effective_priority: 3,
                created_at: now,
                updated_at: now,
            },
            stages: Vec::new(),
            goals: Vec::new(),
            tasks: Vec::new(),
            subprojects: Vec::new(),
            project_progress: GoalProgress::unknown(),
        }
    }

    #[test]
    fn redacts_document_text_and_numbers_sources() {
        let detail = project_without_goals_or_tasks();
        let now = Utc::now();
        let document = KbDocument {
            id: Uuid::now_v7(),
            project_id: Some(detail.project.id),
            folder_id: None,
            title: "联系方式".to_owned(),
            content_md: "请联系 13812345678".to_owned(),
            ai_excluded: false,
            scope: "project".to_owned(),
            draft_revision: 1,
            current_version_id: None,
            current_version: Some(1),
            created_at: now,
            updated_at: now,
        };

        let context = build_context(
            &detail,
            &[],
            &[],
            std::slice::from_ref(&document),
            &ContextExtras::default(),
            NaiveDate::from_ymd_opt(2026, 12, 17).unwrap(),
        );

        assert_eq!(context.sources.len(), 2);
        assert_eq!(context.sources[0].index, 1);
        assert_eq!(context.sources[1].kind, "kb_document");
        assert_eq!(context.sources[1].version, Some(1));
        assert!(context.prompt.contains("version=v1"));
        assert!(!context.prompt.contains("13812345678"));
        assert!(context.prompt.contains("[REDACTED]"));
        assert!(context.redactions.contains(&"phone_number"));
    }

    #[test]
    fn excludes_ai_disabled_entries_and_documents() {
        let detail = project_without_goals_or_tasks();
        let now = Utc::now();
        let project_id = detail.project.id;
        let today = NaiveDate::from_ymd_opt(2026, 12, 17).unwrap();
        let record_id = Uuid::now_v7();

        let visible_entry = ArchiveEntry {
            id: Uuid::now_v7(),
            record_id,
            content: "可见记录正文".to_owned(),
            minutes: 25,
            ai_excluded: false,
            occurred_at: now,
        };
        let hidden_entry = ArchiveEntry {
            id: Uuid::now_v7(),
            record_id,
            content: "秘密记录正文".to_owned(),
            minutes: 25,
            ai_excluded: true,
            occurred_at: now,
        };
        let visible_document = KbDocument {
            id: Uuid::now_v7(),
            project_id: Some(project_id),
            folder_id: None,
            title: "可见文档".to_owned(),
            content_md: "可见文档正文".to_owned(),
            ai_excluded: false,
            scope: "project".to_owned(),
            draft_revision: 1,
            current_version_id: None,
            current_version: Some(1),
            created_at: now,
            updated_at: now,
        };
        let hidden_document = KbDocument {
            id: Uuid::now_v7(),
            project_id: Some(project_id),
            folder_id: None,
            title: "隐藏文档".to_owned(),
            content_md: "隐藏文档正文".to_owned(),
            ai_excluded: true,
            scope: "project".to_owned(),
            draft_revision: 1,
            current_version_id: None,
            current_version: Some(1),
            created_at: now,
            updated_at: now,
        };

        let context = build_context(
            &detail,
            &[],
            &[(today, visible_entry), (today, hidden_entry)],
            &[visible_document, hidden_document],
            &ContextExtras::default(),
            today,
        );

        assert!(context.prompt.contains("可见记录正文"));
        assert!(context.prompt.contains("可见文档正文"));
        assert!(!context.prompt.contains("秘密记录正文"));
        assert!(!context.prompt.contains("隐藏文档正文"));
        assert_eq!(
            context
                .sources
                .iter()
                .filter(|source| source.kind == "record_entry")
                .count(),
            1
        );
        assert_eq!(
            context
                .sources
                .iter()
                .filter(|source| source.kind == "kb_document")
                .count(),
            1
        );
    }

    #[test]
    fn clips_long_labels() {
        assert_eq!(clip_chars("短文本", 10), "短文本");
        assert_eq!(clip_chars("123456", 3), "123…");
    }
}
