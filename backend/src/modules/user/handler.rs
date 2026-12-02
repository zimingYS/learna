//! M01 用户资料与账号数据权利 HTTP handler。

use axum::Extension;
use axum::extract::State;

use crate::app_state::AppState;
use crate::modules::user::dto::{
    ChangePasswordRequest, DeleteAccountRequest, UpdateProfileRequest, UserExportData,
    UserProfileDto,
};
use crate::modules::user::service;
use crate::shared::types::UserId;
use crate::shared::{ApiJson, ApiReply, RequestId};

/// GET /users/me
pub async fn get_me(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<UserProfileDto> {
    ApiReply(service::profile(&state.db, user_id.0).await, req_id)
}

/// PATCH /users/me
pub async fn update_me(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(req): ApiJson<UpdateProfileRequest>,
) -> ApiReply<UserProfileDto> {
    ApiReply(
        service::update_profile(&state.db, user_id.0, req).await,
        req_id,
    )
}

/// POST /users/me/password
pub async fn change_password(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(req): ApiJson<ChangePasswordRequest>,
) -> ApiReply<()> {
    ApiReply(
        service::change_password(&state.db, user_id.0, req).await,
        req_id,
    )
}

/// DELETE /users/me
pub async fn delete_me(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
    ApiJson(req): ApiJson<DeleteAccountRequest>,
) -> ApiReply<()> {
    ApiReply(
        service::delete_account(&state.db, user_id.0, req, req_id.as_str()).await,
        req_id,
    )
}

/// GET /users/me/export
pub async fn export(
    State(state): State<AppState>,
    Extension(user_id): Extension<UserId>,
    Extension(req_id): Extension<RequestId>,
) -> ApiReply<UserExportData> {
    ApiReply(service::export(&state.db, user_id.0).await, req_id)
}
