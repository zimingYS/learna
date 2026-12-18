use axum::extract::{Query, State};
use axum::routing::get;
use axum::{Extension, Json, Router};
use serde::Deserialize;
use uuid::Uuid;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::modules::accounts::CurrentUser;
use crate::shared::error::ApiError;
use crate::shared::parse::parse_uuid;

use super::model::SearchResponse;
use super::service;

#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SearchQuery {
    q: Option<String>,
    types: Option<String>,
    project_id: Option<String>,
    tag_id: Option<String>,
    include_archived: Option<bool>,
}

pub fn router() -> Router<AppState> {
    Router::new().route("/search", get(search))
}

async fn search(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    current_user: CurrentUser,
    Query(query): Query<SearchQuery>,
) -> Result<Json<SearchResponse>, ApiError> {
    let project_id = parse_optional_id(query.project_id.as_deref(), "projectId", &request_id)?;
    let tag_id = parse_optional_id(query.tag_id.as_deref(), "tagId", &request_id)?;
    let response = service::search(
        state.pool(),
        current_user.user.id,
        query.q.as_deref(),
        query.types.as_deref(),
        project_id,
        tag_id,
        query.include_archived.unwrap_or(false),
    )
    .await
    .map_err(|error| error.into_api_error(request_id.as_str()))?;
    Ok(Json(response))
}

fn parse_optional_id(
    raw: Option<&str>,
    field: &str,
    request_id: &RequestId,
) -> Result<Option<Uuid>, ApiError> {
    match raw.map(str::trim).filter(|value| !value.is_empty()) {
        Some(value) => parse_uuid(value, field)
            .map(Some)
            .map_err(|error| error.into_api_error(request_id.as_str())),
        None => Ok(None),
    }
}
