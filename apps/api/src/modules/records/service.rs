use std::collections::{HashMap, HashSet};

use chrono::{NaiveDate, Utc};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects::{self, ProjectRef};
use crate::shared::clock::learning_date_in_timezone;
use crate::shared::error::{FieldError, ServiceError, is_unique_violation};
use crate::shared::id::new_id;
use crate::shared::parse::parse_learning_date;

use super::model::{
    Archive, ArchiveEntry, ArchiveSection, CreateRecordRequest, Record, RecordEntry,
    RecordEntryInput, UpdateRecordRequest,
};
use super::repo;

#[derive(Debug, Clone)]
struct PreparedEntry {
    id: Uuid,
    project_id: Uuid,
    content: String,
    minutes: i32,
    ai_excluded: bool,
}

#[derive(Debug)]
struct PreparedRecord {
    total_minutes: i32,
    created_via: String,
    entries: Vec<PreparedEntry>,
}

fn normalize_request_id(raw: Option<String>) -> Result<Option<String>, ServiceError> {
    match raw {
        None => Ok(None),
        Some(value) => {
            let value = value.trim().to_owned();
            if value.is_empty() {
                return Err(ServiceError::validation("requestId", "requestId 不能为空"));
            }
            if value.chars().count() > 128 {
                return Err(ServiceError::validation(
                    "requestId",
                    "requestId 不能超过 128 个字符",
                ));
            }
            Ok(Some(value))
        }
    }
}

fn prepare_record(
    total_minutes: Option<i32>,
    entries: Option<Vec<RecordEntryInput>>,
    created_via: Option<&str>,
) -> Result<PreparedRecord, ServiceError> {
    let mut errors = Vec::new();

    let created_via = match created_via {
        None => "manual".to_owned(),
        Some(value) if matches!(value, "manual" | "ai_assisted") => value.to_owned(),
        Some(_) => {
            errors.push(FieldError::new(
                "createdVia",
                "createdVia 只能是 manual 或 ai_assisted",
            ));
            "manual".to_owned()
        }
    };

    let total_minutes = match total_minutes {
        Some(value) if value > 0 => Some(value),
        Some(_) => {
            errors.push(FieldError::new(
                "totalMinutes",
                "totalMinutes 必须是大于 0 的整数",
            ));
            None
        }
        None => {
            errors.push(FieldError::new("totalMinutes", "totalMinutes 不能为空"));
            None
        }
    };

    let entries = match entries {
        Some(entries) if !entries.is_empty() => Some(entries),
        Some(_) => {
            errors.push(FieldError::new("entries", "entries 至少包含 1 条学习记录"));
            None
        }
        None => {
            errors.push(FieldError::new("entries", "entries 至少包含 1 条学习记录"));
            None
        }
    };

    let mut prepared = Vec::new();
    let mut seen_projects = HashSet::new();

    if let Some(entries) = entries {
        for (index, entry) in entries.into_iter().enumerate() {
            let project_id = match entry.project_id {
                Some(project_id) => Some(project_id),
                None => {
                    errors.push(FieldError::new(
                        format!("entries[{index}].projectId"),
                        "projectId 不能为空",
                    ));
                    None
                }
            };

            let content = match entry.content {
                Some(content) => {
                    let content = content.trim().to_owned();
                    if content.is_empty() {
                        errors.push(FieldError::new(
                            format!("entries[{index}].content"),
                            "内容不能为空",
                        ));
                        None
                    } else {
                        Some(content)
                    }
                }
                None => {
                    errors.push(FieldError::new(
                        format!("entries[{index}].content"),
                        "内容不能为空",
                    ));
                    None
                }
            };

            let minutes = match entry.minutes {
                Some(minutes) if minutes > 0 => Some(minutes),
                Some(_) => {
                    errors.push(FieldError::new(
                        format!("entries[{index}].minutes"),
                        "minutes 必须是大于 0 的整数",
                    ));
                    None
                }
                None => {
                    errors.push(FieldError::new(
                        format!("entries[{index}].minutes"),
                        "minutes 不能为空",
                    ));
                    None
                }
            };

            if let (Some(project_id), Some(content), Some(minutes)) = (project_id, content, minutes)
            {
                if seen_projects.insert(project_id) {
                    prepared.push(PreparedEntry {
                        id: new_id(),
                        project_id,
                        content,
                        minutes,
                        ai_excluded: entry.ai_excluded.unwrap_or(false),
                    });
                } else {
                    errors.push(FieldError::new(
                        format!("entries[{index}].projectId"),
                        "同一记录内同一项目只能出现一次",
                    ));
                }
            }
        }
    }

    if errors.is_empty() {
        let total_minutes = total_minutes.expect("validated totalMinutes");
        let entry_minutes: i64 = prepared.iter().map(|entry| i64::from(entry.minutes)).sum();
        if entry_minutes > i64::from(total_minutes) {
            errors.push(FieldError::new(
                "entries",
                "条目时长之和不能超过 totalMinutes",
            ));
        }

        if errors.is_empty() {
            return Ok(PreparedRecord {
                total_minutes,
                created_via,
                entries: prepared,
            });
        }
    }

    Err(ServiceError::Validation(errors))
}

async fn ensure_projects_owned(
    pool: &PgPool,
    user_id: Uuid,
    entries: &[PreparedEntry],
) -> Result<(), ServiceError> {
    let mut checked = HashSet::new();
    for entry in entries {
        if checked.insert(entry.project_id) {
            projects::ensure_project_writable(pool, user_id, entry.project_id).await?;
        }
    }
    Ok(())
}

fn revision_snapshot(total_minutes: i32, entries: &[PreparedEntry]) -> Value {
    let entries: Vec<Value> = entries
        .iter()
        .map(|entry| {
            json!({
                "projectId": entry.project_id,
                "content": entry.content,
                "minutes": entry.minutes,
                "aiExcluded": entry.ai_excluded,
            })
        })
        .collect();

    json!({
        "totalMinutes": total_minutes,
        "entries": entries,
    })
}

async fn load_record(
    pool: &PgPool,
    user_id: Uuid,
    record_id: Uuid,
) -> Result<Record, ServiceError> {
    let row = repo::find_record(pool, user_id, record_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let entry_rows = repo::list_record_entries(pool, user_id, record_id).await?;

    let mut projects = HashMap::<Uuid, ProjectRef>::new();
    let mut entries = Vec::with_capacity(entry_rows.len());

    for entry in entry_rows {
        let project = if let Some(project) = projects.get(&entry.project_id) {
            project.clone()
        } else {
            let project = projects::fetch_project_ref(pool, user_id, entry.project_id)
                .await?
                .ok_or_else(|| {
                    ServiceError::internal(format!(
                        "project {} missing for record {}",
                        entry.project_id, record_id
                    ))
                })?;
            projects.insert(project.id, project.clone());
            project
        };

        entries.push(RecordEntry {
            id: entry.id,
            project_id: entry.project_id,
            project_name: project.name,
            content: entry.content,
            minutes: entry.minutes,
            ai_excluded: entry.ai_excluded,
            copied_from_entry_id: entry.copied_from_entry_id,
            copied_from_project_id: entry.copied_from_project_id,
        });
    }

    Ok(Record {
        id: row.id,
        learned_on: row.learned_on,
        occurred_at: row.occurred_at,
        total_minutes: row.total_minutes,
        created_via: row.created_via,
        entries,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}

pub async fn create_record(
    pool: &PgPool,
    user_id: Uuid,
    timezone: &str,
    request: CreateRecordRequest,
) -> Result<Record, ServiceError> {
    let request_id = normalize_request_id(request.request_id)?;
    if let Some(request_id) = request_id.as_deref()
        && let Some(record_id) =
            repo::find_record_id_by_request_id(pool, user_id, request_id).await?
    {
        return load_record(pool, user_id, record_id).await;
    }

    let prepared = prepare_record(
        request.total_minutes,
        request.entries,
        request.created_via.as_deref(),
    )?;
    ensure_projects_owned(pool, user_id, &prepared.entries).await?;

    let now = Utc::now();
    let archive_date = learning_date_in_timezone(timezone, now)
        .map_err(|error| ServiceError::internal(format!("account timezone invalid: {error}")))?;
    let record_id = new_id();
    let snapshot = revision_snapshot(prepared.total_minutes, &prepared.entries);

    let mut transaction = pool.begin().await?;
    let archive_id =
        repo::ensure_archive_tx(&mut transaction, user_id, new_id(), archive_date, now).await?;
    if let Err(error) = repo::insert_record_tx(
        &mut transaction,
        user_id,
        record_id,
        archive_id,
        prepared.total_minutes,
        &prepared.created_via,
        request_id.as_deref(),
        now,
        now,
    )
    .await
    {
        if is_unique_violation(&error) {
            transaction.rollback().await.ok();
            if let Some(request_id) = request_id.as_deref()
                && let Some(existing_id) =
                    repo::find_record_id_by_request_id(pool, user_id, request_id).await?
            {
                return load_record(pool, user_id, existing_id).await;
            }
        }
        return Err(ServiceError::Database(error));
    }

    for entry in &prepared.entries {
        repo::insert_entry_tx(
            &mut transaction,
            entry.id,
            record_id,
            entry.project_id,
            &entry.content,
            entry.minutes,
            entry.ai_excluded,
            None,
            None,
            now,
        )
        .await?;
    }

    repo::insert_revision_tx(
        &mut transaction,
        new_id(),
        record_id,
        1,
        "created",
        &snapshot,
        user_id,
        now,
    )
    .await?;
    transaction.commit().await?;

    load_record(pool, user_id, record_id).await
}

pub async fn get_record(
    pool: &PgPool,
    user_id: Uuid,
    record_id: Uuid,
) -> Result<Record, ServiceError> {
    load_record(pool, user_id, record_id).await
}

pub async fn update_record(
    pool: &PgPool,
    user_id: Uuid,
    record_id: Uuid,
    request: UpdateRecordRequest,
) -> Result<Record, ServiceError> {
    let prepared = prepare_record(request.total_minutes, request.entries, None)?;
    ensure_projects_owned(pool, user_id, &prepared.entries).await?;

    let now = Utc::now();
    let snapshot = revision_snapshot(prepared.total_minutes, &prepared.entries);

    let mut transaction = pool.begin().await?;
    if repo::lock_record_tx(&mut transaction, user_id, record_id)
        .await?
        .is_none()
    {
        return Err(ServiceError::NotFound);
    }

    let existing_entries =
        repo::list_record_entries_tx(&mut transaction, user_id, record_id).await?;
    let existing_by_project: HashMap<Uuid, Uuid> = existing_entries
        .iter()
        .map(|entry| (entry.project_id, entry.id))
        .collect();
    let new_projects: HashSet<Uuid> = prepared
        .entries
        .iter()
        .map(|entry| entry.project_id)
        .collect();
    let mut affected: Vec<Uuid> = existing_entries
        .iter()
        .filter(|entry| !new_projects.contains(&entry.project_id))
        .map(|entry| entry.id)
        .collect();
    for entry in &prepared.entries {
        if entry.ai_excluded
            && let Some(existing_id) = existing_by_project.get(&entry.project_id)
        {
            affected.push(*existing_id);
        }
    }
    affected.sort();
    affected.dedup();
    repo::revoke_shares_for_entries_tx(&mut transaction, &affected, now).await?;

    let revision_no = repo::next_revision_no_tx(&mut transaction, record_id).await?;
    repo::insert_revision_tx(
        &mut transaction,
        new_id(),
        record_id,
        revision_no,
        "edited",
        &snapshot,
        user_id,
        now,
    )
    .await?;

    for entry in &existing_entries {
        if !new_projects.contains(&entry.project_id) {
            repo::delete_entry_tx(&mut transaction, entry.id).await?;
        }
    }

    for entry in &prepared.entries {
        if let Some(existing_id) = existing_by_project.get(&entry.project_id) {
            repo::update_entry_tx(
                &mut transaction,
                *existing_id,
                &entry.content,
                entry.minutes,
                entry.ai_excluded,
                now,
            )
            .await?;
        } else {
            repo::insert_entry_tx(
                &mut transaction,
                entry.id,
                record_id,
                entry.project_id,
                &entry.content,
                entry.minutes,
                entry.ai_excluded,
                None,
                None,
                now,
            )
            .await?;
        }
    }

    let updated = repo::update_record_tx(
        &mut transaction,
        user_id,
        record_id,
        prepared.total_minutes,
        now,
    )
    .await?;
    if !updated {
        return Err(ServiceError::NotFound);
    }
    transaction.commit().await?;

    load_record(pool, user_id, record_id).await
}

pub async fn get_archive(
    pool: &PgPool,
    user_id: Uuid,
    date: &str,
) -> Result<Archive, ServiceError> {
    let archive_date = parse_learning_date(date, "date")?;
    load_archive(pool, user_id, archive_date).await
}

async fn load_archive(
    pool: &PgPool,
    user_id: Uuid,
    archive_date: NaiveDate,
) -> Result<Archive, ServiceError> {
    let records = repo::list_archive_records(pool, user_id, archive_date).await?;
    let total_minutes: i64 = records
        .iter()
        .map(|record| i64::from(record.total_minutes))
        .sum();

    let rows = repo::list_archive_entries(pool, user_id, archive_date).await?;
    let mut grouped: HashMap<Uuid, Vec<ArchiveEntry>> = HashMap::new();
    for row in rows {
        grouped
            .entry(row.project_id)
            .or_default()
            .push(ArchiveEntry {
                id: row.id,
                record_id: row.record_id,
                content: row.content,
                minutes: row.minutes,
                ai_excluded: row.ai_excluded,
                occurred_at: row.occurred_at,
            });
    }

    let mut sections = Vec::with_capacity(grouped.len());
    for (project_id, entries) in grouped {
        let project = projects::fetch_project_ref(pool, user_id, project_id)
            .await?
            .ok_or_else(|| {
                ServiceError::internal(format!("project {project_id} missing for archive"))
            })?;
        let section_minutes: i64 = entries.iter().map(|entry| i64::from(entry.minutes)).sum();
        sections.push(ArchiveSection {
            project,
            total_minutes: section_minutes,
            entries,
        });
    }
    sections.sort_by(|left, right| {
        left.project
            .name
            .cmp(&right.project.name)
            .then_with(|| left.project.id.cmp(&right.project.id))
    });

    Ok(Archive {
        date: archive_date,
        total_minutes,
        sections,
    })
}

/// Writes a single-entry focus record inside the caller's transaction.
///
/// Used by focus-session completion so the session status, learning record and
/// record revision commit atomically.
#[allow(clippy::too_many_arguments)]
pub async fn create_focus_record_tx(
    connection: &mut sqlx::PgConnection,
    user_id: Uuid,
    timezone: &str,
    project_id: Uuid,
    content: String,
    minutes: i32,
    request_id: Option<&str>,
    now: chrono::DateTime<Utc>,
) -> Result<Uuid, ServiceError> {
    if minutes <= 0 {
        return Err(ServiceError::validation(
            "minutes",
            "minutes 必须是大于 0 的整数",
        ));
    }
    let content = content.trim().to_owned();
    if content.is_empty() {
        return Err(ServiceError::validation("content", "内容不能为空"));
    }

    let archive_date = learning_date_in_timezone(timezone, now)
        .map_err(|error| ServiceError::internal(format!("account timezone invalid: {error}")))?;
    let record_id = new_id();
    let entry = PreparedEntry {
        id: new_id(),
        project_id,
        content,
        minutes,
        ai_excluded: false,
    };
    let snapshot = revision_snapshot(minutes, std::slice::from_ref(&entry));

    let archive_id =
        repo::ensure_archive_tx(connection, user_id, new_id(), archive_date, now).await?;
    repo::insert_record_tx(
        connection, user_id, record_id, archive_id, minutes, "manual", request_id, now, now,
    )
    .await?;
    repo::insert_entry_tx(
        connection,
        entry.id,
        record_id,
        project_id,
        &entry.content,
        minutes,
        entry.ai_excluded,
        None,
        None,
        now,
    )
    .await?;
    repo::insert_revision_tx(
        connection,
        new_id(),
        record_id,
        1,
        "created",
        &snapshot,
        user_id,
        now,
    )
    .await?;
    Ok(record_id)
}

/// Copy a shared entry into a project as a new record on an explicit study day.
#[allow(clippy::too_many_arguments)]
pub async fn create_copied_record(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    learned_on: NaiveDate,
    content: &str,
    minutes: i32,
    copied_from_entry_id: Uuid,
    copied_from_project_id: Uuid,
) -> Result<Record, ServiceError> {
    projects::ensure_project_writable(pool, user_id, project_id).await?;
    let content = content.trim().to_owned();
    if content.is_empty() {
        return Err(ServiceError::validation("content", "内容不能为空"));
    }
    if minutes <= 0 {
        return Err(ServiceError::validation(
            "minutes",
            "minutes 必须是大于 0 的整数",
        ));
    }
    let now = Utc::now();
    let record_id = new_id();
    let entry_id = new_id();
    let entry = PreparedEntry {
        id: entry_id,
        project_id,
        content: content.clone(),
        minutes,
        ai_excluded: false,
    };
    let snapshot = revision_snapshot(minutes, std::slice::from_ref(&entry));

    let mut transaction = pool.begin().await?;
    let archive_id =
        repo::ensure_archive_tx(&mut transaction, user_id, new_id(), learned_on, now).await?;
    repo::insert_record_tx(
        &mut transaction,
        user_id,
        record_id,
        archive_id,
        minutes,
        "manual",
        None,
        now,
        now,
    )
    .await?;
    repo::insert_entry_tx(
        &mut transaction,
        entry_id,
        record_id,
        project_id,
        &content,
        minutes,
        false,
        Some(copied_from_entry_id),
        Some(copied_from_project_id),
        now,
    )
    .await?;
    repo::insert_revision_tx(
        &mut transaction,
        new_id(),
        record_id,
        1,
        "created",
        &snapshot,
        user_id,
        now,
    )
    .await?;
    transaction.commit().await?;
    load_record(pool, user_id, record_id).await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(project_id: Uuid, minutes: i32) -> RecordEntryInput {
        RecordEntryInput {
            project_id: Some(project_id),
            content: Some("学习内容".to_owned()),
            minutes: Some(minutes),
            ai_excluded: None,
        }
    }

    #[test]
    fn validates_record_shape_and_sum() {
        let a = Uuid::now_v7();
        let b = Uuid::now_v7();

        let prepared =
            prepare_record(Some(90), Some(vec![entry(a, 40), entry(b, 30)]), None).unwrap();
        assert_eq!(prepared.total_minutes, 90);
        assert_eq!(prepared.entries.len(), 2);
        assert_eq!(prepared.created_via, "manual");

        let too_much = prepare_record(Some(60), Some(vec![entry(a, 40), entry(b, 30)]), None);
        assert!(too_much.is_err());

        let duplicate = prepare_record(Some(90), Some(vec![entry(a, 20), entry(a, 20)]), None);
        assert!(duplicate.is_err());

        let empty = prepare_record(Some(30), Some(vec![]), None);
        assert!(empty.is_err());
    }
}
