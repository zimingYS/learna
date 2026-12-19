use chrono::{NaiveDate, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::modules::projects;
use crate::shared::error::ServiceError;
use crate::shared::id::new_id;

use super::model::{
    AbilityEvidence, AddQuestionAttemptRequest, AttachmentRefRow, CreateQuestionRequest,
    KbDocRefRow, MaterialRef, MaterialRefInput, QaOverview, Question, QuestionAttempt, QuestionRow,
    ResolveQuestionRequest, UpdateQuestionMaterialsRequest,
};
use super::repo;

const MAX_MATERIALS: usize = 20;

fn required_text(
    value: Option<&str>,
    field: &str,
    max: usize,
    label: &str,
) -> Result<String, ServiceError> {
    let text = value.unwrap_or("").trim();
    if text.is_empty() {
        return Err(ServiceError::validation(field, format!("{label}不能为空")));
    }
    if text.chars().count() > max {
        return Err(ServiceError::validation(
            field,
            format!("{label}不能超过 {max} 个字符"),
        ));
    }
    Ok(text.to_string())
}

fn optional_text(
    value: Option<&str>,
    field: &str,
    max: usize,
    label: &str,
) -> Result<String, ServiceError> {
    let text = value.unwrap_or("").trim();
    if text.chars().count() > max {
        return Err(ServiceError::validation(
            field,
            format!("{label}不能超过 {max} 个字符"),
        ));
    }
    Ok(text.to_string())
}

async fn resolve_materials(
    pool: &PgPool,
    user_id: Uuid,
    inputs: &[MaterialRefInput],
) -> Result<Vec<MaterialRef>, ServiceError> {
    if inputs.len() > MAX_MATERIALS {
        return Err(ServiceError::validation(
            "materialRefs",
            format!("一次最多引用 {MAX_MATERIALS} 份资料"),
        ));
    }
    let mut refs = Vec::with_capacity(inputs.len());
    for input in inputs {
        let location = optional_text(input.location.as_deref(), "materialRefs", 200, "资料位置")?;
        let kind = input.kind.trim();
        if refs
            .iter()
            .any(|item: &MaterialRef| item.kind == kind && item.id == input.id)
        {
            continue;
        }
        let (title, project_id, version) = match kind {
            "kb_document" => {
                let row: KbDocRefRow = repo::find_kb_document(pool, user_id, input.id)
                    .await?
                    .ok_or_else(|| {
                        ServiceError::validation("materialRefs", "引用的知识库文档不存在或不可访问")
                    })?;
                (row.title, row.project_id, row.version)
            }
            "attachment" => {
                let row: AttachmentRefRow = repo::find_attachment(pool, user_id, input.id)
                    .await?
                    .ok_or_else(|| {
                    ServiceError::validation("materialRefs", "引用的附件不存在或不可访问")
                })?;
                (row.file_name, row.project_id, None)
            }
            _ => {
                return Err(ServiceError::validation(
                    "materialRefs",
                    "资料类型仅支持知识点文档或附件",
                ));
            }
        };
        refs.push(MaterialRef {
            kind: kind.to_string(),
            id: input.id,
            title,
            project_id,
            version,
            location,
        });
    }
    Ok(refs)
}

fn build_question(row: QuestionRow, attempts: Vec<QuestionAttempt>) -> Question {
    Question {
        id: row.id,
        project_id: row.project_id,
        project_name: row.project_name,
        task_id: row.task_id,
        task_title: row.task_title,
        question: row.question,
        attempted_methods: row.attempted_methods,
        status: row.status,
        answer_explanation: row.answer_explanation,
        verification_question: row.verification_question,
        verification_note: row.verification_note,
        material_refs: row.material_refs.0,
        attempts,
        created_at: row.created_at,
        updated_at: row.updated_at,
        resolved_at: row.resolved_at,
    }
}

async fn load_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
) -> Result<Question, ServiceError> {
    let row = repo::find_question(pool, user_id, question_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    let attempts = repo::list_attempts(pool, user_id, question_id).await?;
    Ok(build_question(row, attempts))
}

pub async fn get_overview(
    pool: &PgPool,
    user_id: Uuid,
    status: Option<&str>,
    project_id: Option<Uuid>,
) -> Result<QaOverview, ServiceError> {
    if let Some(status) = status
        && !matches!(status, "open" | "resolved")
    {
        return Err(ServiceError::validation(
            "status",
            "状态仅支持 open 或 resolved",
        ));
    }
    if let Some(project_id) = project_id
        && projects::fetch_project_ref(pool, user_id, project_id)
            .await?
            .is_none()
    {
        return Err(ServiceError::NotFound);
    }
    let rows = repo::list_questions(pool, user_id, status, project_id).await?;
    let mut questions = Vec::with_capacity(rows.len());
    for row in rows {
        let attempts = repo::list_attempts(pool, user_id, row.id).await?;
        questions.push(build_question(row, attempts));
    }
    let evidence = repo::list_evidence(pool, user_id, project_id)
        .await?
        .into_iter()
        .map(|row| AbilityEvidence {
            id: row.id,
            project_id: row.project_id,
            project_name: row.project_name,
            task_id: row.task_id,
            question_id: row.question_id,
            kind: row.kind,
            description: row.description,
            created_at: row.created_at,
        })
        .collect();
    Ok(QaOverview {
        questions,
        evidence,
    })
}

pub async fn create_question(
    pool: &PgPool,
    user_id: Uuid,
    request: CreateQuestionRequest,
) -> Result<Question, ServiceError> {
    let project_id = request
        .project_id
        .ok_or_else(|| ServiceError::validation("projectId", "请选择所属项目"))?;
    projects::ensure_project_writable(pool, user_id, project_id).await?;
    let question = required_text(request.question.as_deref(), "question", 2000, "疑问内容")?;
    let attempted_methods = optional_text(
        request.attempted_methods.as_deref(),
        "attemptedMethods",
        5000,
        "已尝试的方法",
    )?;
    let material_refs = match request.material_refs.as_deref() {
        Some(inputs) => resolve_materials(pool, user_id, inputs).await?,
        None => Vec::new(),
    };
    let task_id = request.task_id;
    if let Some(task_id) = task_id {
        let task = projects::fetch_task(pool, user_id, task_id)
            .await?
            .ok_or_else(|| ServiceError::validation("taskId", "关联任务不存在"))?;
        if task.project_id != project_id {
            return Err(ServiceError::validation(
                "taskId",
                "关联任务必须属于所选项目",
            ));
        }
    }
    let now = Utc::now();
    let id = new_id();
    repo::insert_question(
        pool,
        id,
        user_id,
        project_id,
        task_id,
        &question,
        &attempted_methods,
        &material_refs,
        now,
    )
    .await?;
    load_question(pool, user_id, id).await
}

pub async fn add_question_attempt(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
    request: AddQuestionAttemptRequest,
) -> Result<Question, ServiceError> {
    let row = repo::find_question(pool, user_id, question_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    projects::ensure_project_writable(pool, user_id, row.project_id).await?;
    if row.status != "open" {
        return Err(ServiceError::conflict(
            "question_already_resolved",
            "该疑问已解决，请先重新打开再继续尝试",
        ));
    }
    let note = required_text(request.note.as_deref(), "note", 2000, "尝试记录")?;
    let now = Utc::now();
    repo::insert_attempt(pool, new_id(), user_id, question_id, &note, now).await?;
    repo::touch_question(pool, user_id, question_id, now).await?;
    load_question(pool, user_id, question_id).await
}

pub async fn update_question_materials(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
    request: UpdateQuestionMaterialsRequest,
) -> Result<Question, ServiceError> {
    let row = repo::find_question(pool, user_id, question_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    projects::ensure_project_writable(pool, user_id, row.project_id).await?;
    let inputs = request
        .refs
        .ok_or_else(|| ServiceError::validation("refs", "资料列表不能为空"))?;
    let refs = resolve_materials(pool, user_id, &inputs).await?;
    let affected = repo::update_materials(pool, user_id, question_id, &refs, Utc::now()).await?;
    if affected == 0 {
        return Err(ServiceError::NotFound);
    }
    load_question(pool, user_id, question_id).await
}

pub async fn resolve_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
    request: ResolveQuestionRequest,
) -> Result<Question, ServiceError> {
    let explanation = required_text(
        request.answer_explanation.as_deref(),
        "answerExplanation",
        5000,
        "解决说明",
    )?;
    let verification_question = optional_text(
        request.verification_question.as_deref(),
        "verificationQuestion",
        1000,
        "验证题",
    )?;
    let verification_note = optional_text(
        request.verification_note.as_deref(),
        "verificationNote",
        2000,
        "验证说明",
    )?;
    let independently_verified = request.independently_verified.unwrap_or(false);
    if independently_verified && verification_question.is_empty() && verification_note.is_empty() {
        return Err(ServiceError::validation(
            "independentlyVerified",
            "记录独立验证时，请填写验证题或验证说明",
        ));
    }
    let row = repo::find_question(pool, user_id, question_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    projects::ensure_project_writable(pool, user_id, row.project_id).await?;
    let now = Utc::now();
    let mut tx = pool.begin().await?;
    let locked = repo::lock_question_tx(&mut tx, user_id, question_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if locked.status != "open" {
        return Err(ServiceError::conflict(
            "question_already_resolved",
            "该疑问已经解决，无需重复提交",
        ));
    }
    let affected = repo::resolve_question_tx(
        &mut tx,
        user_id,
        question_id,
        &explanation,
        &verification_question,
        &verification_note,
        now,
    )
    .await?;
    if affected == 0 {
        return Err(ServiceError::conflict(
            "question_already_resolved",
            "该疑问已经解决，无需重复提交",
        ));
    }
    if independently_verified {
        let description = if verification_note.is_empty() {
            format!("独立验证题：{verification_question}")
        } else {
            verification_note
        };
        repo::insert_evidence_tx(
            &mut tx,
            new_id(),
            user_id,
            locked.project_id,
            locked.task_id,
            question_id,
            "independent",
            &description,
            now,
        )
        .await?;
    }
    tx.commit().await?;
    load_question(pool, user_id, question_id).await
}

pub async fn reopen_question(
    pool: &PgPool,
    user_id: Uuid,
    question_id: Uuid,
) -> Result<Question, ServiceError> {
    let row = repo::find_question(pool, user_id, question_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    projects::ensure_project_writable(pool, user_id, row.project_id).await?;
    let now = Utc::now();
    let mut tx = pool.begin().await?;
    let locked = repo::lock_question_tx(&mut tx, user_id, question_id)
        .await?
        .ok_or(ServiceError::NotFound)?;
    if locked.status != "resolved" {
        return Err(ServiceError::conflict(
            "question_not_resolved",
            "只有已解决的疑问可以重新打开",
        ));
    }
    let affected = repo::reopen_question_tx(&mut tx, user_id, question_id, now).await?;
    if affected == 0 {
        return Err(ServiceError::conflict(
            "question_not_resolved",
            "只有已解决的疑问可以重新打开",
        ));
    }
    tx.commit().await?;
    load_question(pool, user_id, question_id).await
}

pub async fn qa_mode_for_date(
    pool: &PgPool,
    user_id: Uuid,
    learning_date: NaiveDate,
) -> Result<bool, ServiceError> {
    Ok(repo::qa_mode_for_date(pool, user_id, learning_date).await?)
}

pub async fn open_question_count(
    pool: &PgPool,
    user_id: Uuid,
    project_id: Option<Uuid>,
) -> Result<i64, ServiceError> {
    Ok(repo::count_open_questions(pool, user_id, project_id).await?)
}

pub async fn set_qa_mode(
    pool: &PgPool,
    user_id: Uuid,
    learning_date: NaiveDate,
    enabled: bool,
) -> Result<(), ServiceError> {
    repo::set_qa_mode(pool, user_id, learning_date, enabled, Utc::now()).await?;
    Ok(())
}
