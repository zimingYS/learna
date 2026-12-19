use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post, put};
use axum::{Extension, Json, Router};
use serde::Deserialize;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    CreatePlanItemRequest, PlanItem, PlanResponse, SetQaModeRequest, UpdatePlanItemRequest,
};
use super::service;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PlanQuery {
    date: Option<String>,
    project_id: Option<String>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/plan", get(get_plan))
        .route("/plan/qa-mode", put(set_qa_mode))
        .route("/plan-items", post(create_plan_item))
        .route(
            "/plan-items/{plan_item_id}",
            patch(update_plan_item).delete(cancel_plan_item),
        )
        .route(
            "/plan-items/{plan_item_id}/complete",
            post(complete_plan_item),
        )
        .route(
            "/plan-items/{plan_item_id}/pin",
            post(pin_plan_item).delete(unpin_plan_item),
        )
}

async fn get_plan(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<PlanQuery>,
) -> Result<Json<PlanResponse>, ApiError> {
    let project_id = match query.project_id.as_deref() {
        Some(raw) => Some(
            parse_uuid(raw, "projectId")
                .map_err(|error| error.into_api_error(request_id.as_str()))?,
        ),
        None => None,
    };

    let response = service::get_plan(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        query.date.as_deref(),
        project_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;

    Ok(Json(response))
}

async fn set_qa_mode(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<SetQaModeRequest>,
) -> Result<Json<PlanResponse>, ApiError> {
    let response = service::set_qa_mode(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

async fn create_plan_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreatePlanItemRequest>,
) -> Result<(StatusCode, Json<PlanItem>), ApiError> {
    let item = service::create_plan_item(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(item)))
}

async fn update_plan_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(plan_item_id): Path<String>,
    ApiJson(request): ApiJson<UpdatePlanItemRequest>,
) -> Result<Json<PlanItem>, ApiError> {
    let plan_item_id = parse_uuid(&plan_item_id, "planItemId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let item = service::update_plan_item(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        plan_item_id,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(item))
}

async fn complete_plan_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(plan_item_id): Path<String>,
) -> Result<Json<PlanItem>, ApiError> {
    let plan_item_id = parse_uuid(&plan_item_id, "planItemId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let item = service::complete_plan_item(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        plan_item_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(item))
}

async fn pin_plan_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(plan_item_id): Path<String>,
) -> Result<Json<PlanItem>, ApiError> {
    let plan_item_id = parse_uuid(&plan_item_id, "planItemId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let item = service::pin_plan_item(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        plan_item_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(item))
}

async fn unpin_plan_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(plan_item_id): Path<String>,
) -> Result<Json<PlanItem>, ApiError> {
    let plan_item_id = parse_uuid(&plan_item_id, "planItemId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let item = service::unpin_plan_item(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        plan_item_id,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(item))
}

async fn cancel_plan_item(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(plan_item_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let plan_item_id = parse_uuid(&plan_item_id, "planItemId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::cancel_plan_item(state.pool(), current_user.user.id, plan_item_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}
