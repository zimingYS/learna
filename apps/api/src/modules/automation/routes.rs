use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::routing::{get, patch, post};
use axum::{Extension, Json, Router};
use serde::Deserialize;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::http::ApiJson;
use crate::shared::parse::parse_uuid;

use super::model::{
    CreateVacationRequest, MarkAllResult, NotificationList, ReminderSettings,
    UpdateReminderSettingsRequest, UpdateVacationRequest, Vacation, VacationList,
};
use super::service;

pub fn router() -> Router<AppState> {
    Router::new()
        .route(
            "/account/reminder-settings",
            get(get_reminder_settings).put(update_reminder_settings),
        )
        .route("/vacations", get(list_vacations).post(create_vacation))
        .route(
            "/vacations/{vacation_id}",
            patch(update_vacation).delete(delete_vacation),
        )
        .route("/notifications", get(list_notifications))
        .route("/notifications/read-all", post(mark_all_read))
        .route("/notifications/{notification_id}/read", post(mark_read))
}

async fn get_reminder_settings(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<ReminderSettings>, ApiError> {
    let settings = service::get_reminder_settings(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(settings))
}

async fn update_reminder_settings(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<UpdateReminderSettingsRequest>,
) -> Result<Json<ReminderSettings>, ApiError> {
    let settings = service::update_reminder_settings(state.pool(), current_user.user.id, request)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(settings))
}

async fn list_vacations(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<VacationList>, ApiError> {
    let vacations = service::list_vacations(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(vacations))
}

async fn create_vacation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    ApiJson(request): ApiJson<CreateVacationRequest>,
) -> Result<(StatusCode, Json<Vacation>), ApiError> {
    let vacation = service::create_vacation(
        state.pool(),
        current_user.user.id,
        &current_user.user.timezone,
        request,
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok((StatusCode::CREATED, Json(vacation)))
}

async fn update_vacation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(vacation_id): Path<String>,
    ApiJson(request): ApiJson<UpdateVacationRequest>,
) -> Result<Json<Vacation>, ApiError> {
    let vacation_id = parse_uuid(&vacation_id, "vacationId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    let vacation =
        service::update_vacation(state.pool(), current_user.user.id, vacation_id, request)
            .await
            .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(vacation))
}

async fn delete_vacation(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(vacation_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let vacation_id = parse_uuid(&vacation_id, "vacationId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::delete_vacation(state.pool(), current_user.user.id, vacation_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct NotificationQuery {
    unread_only: Option<bool>,
}

async fn list_notifications(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<NotificationQuery>,
) -> Result<Json<NotificationList>, ApiError> {
    let notifications = service::list_notifications(
        state.pool(),
        current_user.user.id,
        query.unread_only.unwrap_or(false),
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(notifications))
}

async fn mark_read(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Path(notification_id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let notification_id = parse_uuid(&notification_id, "notificationId")
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    service::mark_notification_read(state.pool(), current_user.user.id, notification_id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(StatusCode::NO_CONTENT)
}

async fn mark_all_read(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
) -> Result<Json<MarkAllResult>, ApiError> {
    let result = service::mark_all_read(state.pool(), current_user.user.id)
        .await
        .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(result))
}
