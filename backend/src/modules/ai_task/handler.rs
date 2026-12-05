//! M12 AI 分析 HTTP 层。

use axum::Extension;
use axum::extract::State;

use crate::app_state::AppState;
use crate::modules::ai_task::dto::{AiStatusData, AnalysisData, AnalyzeRequest};
use crate::modules::ai_task::goal_suggest_dto::{GoalSuggestionData, GoalSuggestionRequest};
use crate::modules::ai_task::milestone_suggest_dto::{
    MilestoneSuggestionData, MilestoneSuggestionRequest,
};
use crate::modules::ai_task::priority_dto::{PrioritySuggestionData, PrioritySuggestionRequest};
use crate::modules::ai_task::question_dto::{GenerateQuestionsRequest, QuestionGenerationData};
use crate::modules::ai_task::roadmap_dto::{GenerateRoadmapRequest, RoadmapDraftData};
use crate::modules::ai_task::task_breakdown_dto::{TaskBreakdownData, TaskBreakdownRequest};
use crate::modules::ai_task::{
    goal_suggest, milestone_suggest, priority, question, roadmap, service, task_breakdown,
};
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

pub async fn analyze(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<AnalyzeRequest>,
) -> ApiReply<AnalysisData> {
    ApiReply(service::analyze(&state, user_id.0, payload).await, req_id)
}

pub async fn status(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<AiStatusData> {
    ApiReply(Ok(service::status(&state, user_id.0).await), req_id)
}
pub async fn generate_roadmap(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<GenerateRoadmapRequest>,
) -> ApiReply<RoadmapDraftData> {
    ApiReply(roadmap::generate(&state, user_id.0, payload).await, req_id)
}
pub async fn generate_questions(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<GenerateQuestionsRequest>,
) -> ApiReply<QuestionGenerationData> {
    ApiReply(question::generate(&state, user_id.0, payload).await, req_id)
}

pub async fn breakdown_tasks(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<TaskBreakdownRequest>,
) -> ApiReply<TaskBreakdownData> {
    ApiReply(
        task_breakdown::generate(&state, user_id.0, payload).await,
        req_id,
    )
}

pub async fn suggest_priority(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<PrioritySuggestionRequest>,
) -> ApiReply<PrioritySuggestionData> {
    ApiReply(priority::suggest(&state, user_id.0, payload).await, req_id)
}
pub async fn suggest_goals(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<GoalSuggestionRequest>,
) -> ApiReply<GoalSuggestionData> {
    ApiReply(
        goal_suggest::suggest(&state, user_id.0, payload).await,
        req_id,
    )
}
pub async fn suggest_milestones(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(payload): ApiJson<MilestoneSuggestionRequest>,
) -> ApiReply<MilestoneSuggestionData> {
    ApiReply(
        milestone_suggest::suggest(&state, user_id.0, payload).await,
        req_id,
    )
}
