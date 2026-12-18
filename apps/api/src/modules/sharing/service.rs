use std::collections::{BTreeMap, HashMap};

use chrono::{DateTime, Duration, NaiveDate, Timelike, Utc};
use serde_json::json;
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::{projects, records};
use crate::shared::error::{ServiceError, is_unique_violation};
use crate::shared::id::new_id;

use super::model::{
    ArchiveAnnotation, ArchiveAnnotationList, ArchiveAnnotationView, ArchiveShare,
    ArchiveShareList, CopySharedEntryRequest, CopySharedEntryResult, CreateAnnotationRequest,
    CreateArchiveShareRequest, CreateExportRequest, ExportAttachmentRow, ExportEntryRow, ExportJob,
    ExportJobList, SharedEntryList, SharedEntryView, UnavailableSharedEntry,
};
use super::repo;
use super::zip::{ZipEntry, build_zip};

pub async fn create_share(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateArchiveShareRequest,
) -> Result<ArchiveShare, ServiceError> {
    let source_project_id = request
        .source_project_id
        .ok_or_else(|| ServiceError::validation("sourceProjectId", "缺少来源项目"))?;
    let target_project_id = request
        .target_project_id
        .ok_or_else(|| ServiceError::validation("targetProjectId", "缺少目标项目"))?;
    if source_project_id == target_project_id {
        return Err(ServiceError::validation(
            "targetProjectId",
            "来源项目和目标项目不能相同",
        ));
    }
    let raw_entry_ids = request
        .entry_ids
        .ok_or_else(|| ServiceError::validation("entryIds", "至少选择一条记录条目"))?;
    let mut entry_ids: Vec<Uuid> = Vec::new();
    for entry_id in raw_entry_ids {
        if !entry_ids.contains(&entry_id) {
            entry_ids.push(entry_id);
        }
    }
    if entry_ids.is_empty() {
        return Err(ServiceError::validation("entryIds", "至少选择一条记录条目"));
    }
    if entry_ids.len() > 5000 {
        return Err(ServiceError::validation(
            "entryIds",
            "一次最多共享 5000 条记录条目",
        ));
    }

    projects::fetch_project_ref(pool, source_project_id, user_id).await?;
    projects::ensure_project_writable(pool, user_id, target_project_id).await?;

    let rows = repo::check_entries(pool, user_id, &entry_ids).await?;
    if rows.len() != entry_ids.len() {
        return Err(ServiceError::validation(
            "entryIds",
            "部分记录条目不存在或不属于当前账户",
        ));
    }
    if rows.iter().any(|row| row.project_id != source_project_id) {
        return Err(ServiceError::validation(
            "entryIds",
            "所选记录条目必须全部来自来源项目",
        ));
    }
    if rows.iter().any(|row| row.ai_excluded) {
        return Err(ServiceError::validation(
            "entryIds",
            "已排除 AI 的记录条目不得共享",
        ));
    }

    let id = new_id();
    let now = Utc::now();
    let mut transaction = pool.begin().await?;
    if let Err(error) = repo::insert_share_tx(
        &mut transaction,
        id,
        user_id,
        source_project_id,
        target_project_id,
        request.ai_read.unwrap_or(false),
        now,
    )
    .await
    {
        if is_unique_violation(&error) {
            return Err(ServiceError::conflict(
                "archive_share_exists",
                "这两个项目之间已有生效中的共享",
            ));
        }
        return Err(error.into());
    }
    for entry_id in &entry_ids {
        repo::insert_share_entry_tx(&mut transaction, id, *entry_id).await?;
    }
    transaction.commit().await?;

    repo::find_share(pool, user_id, id)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn list_shares(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    include_revoked: bool,
) -> Result<ArchiveShareList, ServiceError> {
    projects::fetch_project_ref(pool, project_id, user_id).await?;
    let items = repo::list_shares(pool, user_id, project_id, include_revoked).await?;
    Ok(ArchiveShareList { items })
}

pub async fn revoke_share(
    pool: &PgPool,
    user_id: Uuid,
    share_id: Uuid,
) -> Result<ArchiveShare, ServiceError> {
    repo::revoke_share(pool, user_id, share_id, Utc::now())
        .await?
        .ok_or(ServiceError::NotFound)
}

fn annotation_from_view(view: ArchiveAnnotationView) -> ArchiveAnnotation {
    ArchiveAnnotation {
        id: view.id,
        project_id: view.project_id,
        share_id: view.share_id,
        entry_id: view.entry_id,
        body: view.body,
        created_at: view.created_at,
        updated_at: view.updated_at,
    }
}

pub async fn list_shared_entries(
    pool: &PgPool,
    user_id: Uuid,
    target_project_id: Uuid,
) -> Result<SharedEntryList, ServiceError> {
    projects::fetch_project_ref(pool, target_project_id, user_id).await?;
    let rows = repo::list_shared_entries(pool, user_id, target_project_id).await?;
    let annotations = repo::list_annotations(pool, user_id, target_project_id, None).await?;
    let mut by_entry: HashMap<(Uuid, Uuid), Vec<ArchiveAnnotation>> = HashMap::new();
    for annotation in annotations {
        let Some(share_id) = annotation.share_id else {
            continue;
        };
        by_entry
            .entry((share_id, annotation.entry_id))
            .or_default()
            .push(annotation_from_view(annotation));
    }

    let mut active_keys: HashMap<(Uuid, Uuid), bool> = HashMap::new();
    let mut items = Vec::with_capacity(rows.len());
    for row in rows {
        let key = (row.share_id, row.entry_id);
        active_keys.insert(key, true);
        let entry_annotations = by_entry.remove(&key).unwrap_or_default();
        items.push(SharedEntryView {
            share_id: row.share_id,
            source_project_id: row.source_project_id,
            source_project_name: row.source_project_name,
            ai_read: row.ai_read,
            record_id: row.record_id,
            entry_id: row.entry_id,
            content: row.content,
            minutes: row.minutes,
            learned_on: row.learned_on,
            occurred_at: row.occurred_at,
            annotations: entry_annotations,
        });
    }

    let source_rows = repo::list_annotation_sources(pool, user_id, target_project_id).await?;
    let mut unavailable: Vec<UnavailableSharedEntry> = Vec::new();
    let mut unavailable_index: HashMap<(Option<Uuid>, Uuid), usize> = HashMap::new();
    for row in source_rows {
        let key = (row.share_id, row.entry_id);
        if let (Some(share_id), _) = key
            && active_keys.contains_key(&(share_id, row.entry_id))
        {
            continue;
        }
        if let Some(index) = unavailable_index.get(&key) {
            unavailable[*index].annotations.push(ArchiveAnnotation {
                id: row.id,
                project_id: row.project_id,
                share_id: row.share_id,
                entry_id: row.entry_id,
                body: row.body.clone(),
                created_at: row.created_at,
                updated_at: row.updated_at,
            });
            continue;
        }
        unavailable_index.insert(key, unavailable.len());
        unavailable.push(UnavailableSharedEntry {
            share_id: row.share_id,
            source_project_id: row.source_project_id,
            source_project_name: row.source_project_name,
            entry_id: row.entry_id,
            annotations: vec![ArchiveAnnotation {
                id: row.id,
                project_id: row.project_id,
                share_id: row.share_id,
                entry_id: row.entry_id,
                body: row.body,
                created_at: row.created_at,
                updated_at: row.updated_at,
            }],
        });
    }

    Ok(SharedEntryList { items, unavailable })
}

fn validate_annotation_body(
    request: &CreateAnnotationRequest,
) -> Result<(Uuid, String), ServiceError> {
    let entry_id = request
        .entry_id
        .ok_or_else(|| ServiceError::validation("entryId", "缺少记录条目"))?;
    let body = request
        .body
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| ServiceError::validation("body", "批注内容不能为空"))?
        .to_owned();
    if body.chars().count() > 2000 {
        return Err(ServiceError::validation(
            "body",
            "批注内容不能超过 2000 个字符",
        ));
    }
    Ok((entry_id, body))
}

pub async fn create_annotation(
    pool: &PgPool,
    user_id: Uuid,
    share_id: Uuid,
    request: CreateAnnotationRequest,
) -> Result<ArchiveAnnotation, ServiceError> {
    let (entry_id, body) = validate_annotation_body(&request)?;
    let share = repo::find_share(pool, user_id, share_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if share.revoked_at.is_some() {
        return Err(ServiceError::conflict(
            "archive_share_revoked",
            "共享已撤销，不能再添加批注",
        ));
    }
    projects::ensure_project_writable(pool, user_id, share.target_project_id).await?;
    if !repo::share_has_entry(pool, share_id, entry_id).await? {
        return Err(ServiceError::validation("entryId", "条目不在该共享中"));
    }
    repo::insert_annotation(
        pool,
        new_id(),
        user_id,
        share.target_project_id,
        share_id,
        entry_id,
        &body,
        Utc::now(),
    )
    .await
    .map_err(Into::into)
}

pub async fn list_annotations(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Uuid,
    entry_id: Option<Uuid>,
) -> Result<ArchiveAnnotationList, ServiceError> {
    projects::fetch_project_ref(pool, project_id, user_id).await?;
    let items = repo::list_annotations(pool, user_id, project_id, entry_id).await?;
    Ok(ArchiveAnnotationList { items })
}

pub async fn delete_annotation(
    pool: &PgPool,
    user_id: Uuid,
    annotation_id: Uuid,
) -> Result<(), ServiceError> {
    let project_id = repo::annotation_project(pool, user_id, annotation_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    projects::ensure_project_writable(pool, user_id, project_id).await?;
    if !repo::delete_annotation(pool, user_id, annotation_id).await? {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}

fn parse_optional_date(raw: Option<&str>, field: &str) -> Result<Option<NaiveDate>, ServiceError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(None),
        Some(value) => NaiveDate::parse_from_str(value, "%Y-%m-%d")
            .map(Some)
            .map_err(|_| ServiceError::validation(field, "日期格式必须是 YYYY-MM-DD")),
    }
}

pub async fn copy_shared_entry(
    pool: &PgPool,
    user_id: Uuid,
    target_project_id: Uuid,
    request: CopySharedEntryRequest,
) -> Result<CopySharedEntryResult, ServiceError> {
    let entry_id = request
        .entry_id
        .ok_or_else(|| ServiceError::validation("entryId", "缺少记录条目"))?;
    let learned_on = parse_optional_date(request.learned_on.as_deref(), "learnedOn")?
        .ok_or_else(|| ServiceError::validation("learnedOn", "缺少复制到的日期"))?;
    projects::ensure_project_writable(pool, user_id, target_project_id).await?;
    let source = repo::find_shared_entry_for_target(pool, user_id, target_project_id, entry_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let record = records::create_copied_record(
        pool,
        user_id,
        target_project_id,
        learned_on,
        &source.content,
        source.minutes,
        entry_id,
        source.source_project_id,
    )
    .await?;
    let copied = record
        .entries
        .iter()
        .find(|entry| entry.copied_from_entry_id == Some(entry_id))
        .ok_or(ServiceError::NotFound)?;
    Ok(CopySharedEntryResult {
        record_id: record.id,
        entry_id: copied.id,
        learned_on: record.learned_on,
    })
}

fn safe_zip_segment(value: &str) -> String {
    let cleaned: String = value
        .chars()
        .map(|character| {
            if character.is_alphanumeric() || matches!(character, '.' | '-' | '_') {
                character
            } else {
                '_'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('.');
    if trimmed.is_empty() {
        "file".to_owned()
    } else {
        trimmed.chars().take(120).collect()
    }
}

pub async fn create_export(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateExportRequest,
) -> Result<ExportJob, ServiceError> {
    let from = parse_optional_date(request.from.as_deref(), "from")?;
    let to = parse_optional_date(request.to.as_deref(), "to")?;
    if let (Some(from), Some(to)) = (from, to)
        && from > to
    {
        return Err(ServiceError::validation("from", "开始日期不能晚于结束日期"));
    }
    if let Some(project_id) = request.project_id {
        projects::fetch_project_ref(pool, project_id, user_id).await?;
    }
    let include_p0 = request.include_p0.unwrap_or(false);
    let now = Utc::now();
    repo::cleanup_expired_exports(pool, now).await?;

    let entries =
        repo::export_entries(pool, user_id, request.project_id, from, to, include_p0).await?;
    let entry_ids: Vec<Uuid> = entries.iter().map(|entry| entry.entry_id).collect();
    let attachments = if entry_ids.is_empty() {
        Vec::new()
    } else {
        repo::export_entry_attachments(pool, user_id, &entry_ids, include_p0).await?
    };

    let filters = json!({
        "projectId": request.project_id,
        "from": from.map(|date| date.to_string()),
        "to": to.map(|date| date.to_string()),
        "includeP0": include_p0,
        "recordCount": entries
            .iter()
            .map(|entry| entry.record_id)
            .collect::<std::collections::HashSet<_>>()
            .len(),
        "entryCount": entries.len(),
        "attachmentCount": attachments.len(),
    });
    let file_name = format!("learna-export-{}.zip", now.format("%Y%m%dT%H%M%SZ"));
    let data = build_export_zip(&entries, &attachments, from, to, include_p0, now)?;
    let size_bytes = data.len() as i64;
    let expires_at = now + Duration::hours(24);
    let id = new_id();
    repo::insert_export(
        pool,
        id,
        user_id,
        request.project_id,
        &file_name,
        &filters,
        &data,
        now,
        expires_at,
    )
    .await?;
    Ok(ExportJob {
        id,
        project_id: request.project_id,
        file_name,
        status: "ready".to_owned(),
        filters,
        size_bytes,
        created_at: now,
        expires_at,
    })
}

fn build_export_zip(
    entries: &[ExportEntryRow],
    attachments: &[ExportAttachmentRow],
    from: Option<NaiveDate>,
    to: Option<NaiveDate>,
    include_p0: bool,
    now: DateTime<Utc>,
) -> Result<Vec<u8>, ServiceError> {
    let mut entries_by_record: BTreeMap<Uuid, Vec<&ExportEntryRow>> = BTreeMap::new();
    let mut entries_by_day: BTreeMap<NaiveDate, Vec<&ExportEntryRow>> = BTreeMap::new();
    for entry in entries {
        entries_by_record
            .entry(entry.record_id)
            .or_default()
            .push(entry);
        entries_by_day
            .entry(entry.learned_on)
            .or_default()
            .push(entry);
    }
    let mut attachments_by_entry: HashMap<Uuid, Vec<&ExportAttachmentRow>> = HashMap::new();
    for attachment in attachments {
        attachments_by_entry
            .entry(attachment.entry_id)
            .or_default()
            .push(attachment);
    }

    let mut files: Vec<ZipEntry> = Vec::new();
    let mut attachment_paths: HashMap<(Uuid, Uuid), String> = HashMap::new();
    for attachment in attachments {
        let path = format!(
            "attachments/{}-{}",
            attachment.id,
            safe_zip_segment(&attachment.file_name)
        );
        attachment_paths.insert((attachment.entry_id, attachment.id), path.clone());
        files.push(ZipEntry::new(path, attachment.data.clone()));
    }

    let mut records_json = Vec::with_capacity(entries_by_record.len());
    for (record_id, record_entries) in &entries_by_record {
        let first = record_entries[0];
        let mut json_entries = Vec::with_capacity(record_entries.len());
        for entry in record_entries {
            let entry_attachments: Vec<_> = attachments_by_entry
                .get(&entry.entry_id)
                .map(|items| {
                    items
                        .iter()
                        .map(|attachment| {
                            json!({
                                "id": attachment.id,
                                "fileName": attachment.file_name,
                                "mimeType": attachment.mime_type,
                                "sizeBytes": attachment.size_bytes,
                                "privacyLevel": attachment.privacy_level,
                                "path": attachment_paths.get(&(entry.entry_id, attachment.id)),
                            })
                        })
                        .collect()
                })
                .unwrap_or_default();
            json_entries.push(json!({
                "id": entry.entry_id,
                "projectId": entry.project_id,
                "projectName": entry.project_name,
                "content": entry.content,
                "minutes": entry.minutes,
                "aiExcluded": entry.ai_excluded,
                "copiedFromEntryId": entry.copied_from_entry_id,
                "copiedFromProjectId": entry.copied_from_project_id,
                "attachments": entry_attachments,
            }));
        }
        let total_minutes: i32 = record_entries.iter().map(|entry| entry.minutes).sum();
        records_json.push(json!({
            "id": record_id,
            "learnedOn": first.learned_on,
            "occurredAt": first.occurred_at,
            "createdVia": first.created_via,
            "totalMinutes": total_minutes,
            "entries": json_entries,
        }));
    }

    let archive_json = json!({
        "formatVersion": "1.0",
        "exportedAt": now,
        "records": records_json,
    });
    files.push(ZipEntry::new(
        "archive.json",
        serde_json::to_vec_pretty(&archive_json)
            .map_err(|error| ServiceError::internal(format!("serialize export: {error}")))?,
    ));

    for (day, day_entries) in &entries_by_day {
        let mut markdown = format!("# {} 学习存档\n\n", day.format("%Y-%m-%d"));
        let mut day_records: BTreeMap<Uuid, Vec<&ExportEntryRow>> = BTreeMap::new();
        for entry in day_entries {
            day_records.entry(entry.record_id).or_default().push(entry);
        }
        for record_entries in day_records.values() {
            let first = record_entries[0];
            let time = first.occurred_at.with_timezone(&chrono::Local);
            let total_minutes: i32 = record_entries.iter().map(|entry| entry.minutes).sum();
            markdown.push_str(&format!(
                "## 记录 · {:02}:{:02} · 共 {} 分钟\n\n",
                time.hour(),
                time.minute(),
                total_minutes
            ));
            for entry in record_entries {
                markdown.push_str(&format!(
                    "### {} · {} 分钟\n\n{}\n\n",
                    entry.project_name, entry.minutes, entry.content
                ));
                if let Some(items) = attachments_by_entry.get(&entry.entry_id) {
                    for attachment in items {
                        if let Some(path) = attachment_paths.get(&(entry.entry_id, attachment.id)) {
                            markdown.push_str(&format!(
                                "- 附件：{}（{}，{} 字节，{}）\n",
                                attachment.file_name,
                                attachment.mime_type,
                                attachment.size_bytes,
                                path
                            ));
                        }
                    }
                    markdown.push('\n');
                }
            }
        }
        files.push(ZipEntry::new(
            format!("records/{}.md", day.format("%Y-%m-%d")),
            markdown.into_bytes(),
        ));
    }

    let file_names: Vec<String> = files.iter().map(|entry| entry.name.clone()).collect();
    let manifest = json!({
        "formatVersion": "1.0",
        "exportedAt": now,
        "generator": "learna",
        "filters": {
            "from": from.map(|date| date.to_string()),
            "to": to.map(|date| date.to_string()),
            "includeP0": include_p0,
        },
        "fileCount": file_names.len() + 1,
        "files": {
            "manifest": "manifest.json",
            "archive": "archive.json",
            "entries": file_names,
        },
    });
    files.push(ZipEntry::new(
        "manifest.json",
        serde_json::to_vec_pretty(&manifest)
            .map_err(|error| ServiceError::internal(format!("serialize manifest: {error}")))?,
    ));
    Ok(build_zip(&files))
}

pub async fn list_exports(pool: &PgPool, user_id: Uuid) -> Result<ExportJobList, ServiceError> {
    let now = Utc::now();
    repo::cleanup_expired_exports(pool, now).await?;
    let items = repo::list_exports(pool, user_id, now).await?;
    Ok(ExportJobList { items })
}

pub async fn download_export(
    pool: &PgPool,
    user_id: Uuid,
    export_id: Uuid,
) -> Result<(String, Vec<u8>), ServiceError> {
    let now = Utc::now();
    repo::cleanup_expired_exports(pool, now).await?;
    repo::find_export_data(pool, user_id, export_id, now)
        .await?
        .ok_or(ServiceError::NotFound)
}

pub async fn delete_export(
    pool: &PgPool,
    user_id: Uuid,
    export_id: Uuid,
) -> Result<(), ServiceError> {
    if !repo::delete_export(pool, user_id, export_id).await? {
        return Err(ServiceError::NotFound);
    }
    Ok(())
}
