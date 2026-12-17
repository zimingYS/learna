use axum::Router;
use uuid::Uuid;

use crate::app::AppState;
use crate::infra::telemetry::RequestId;
use crate::shared::error::ApiError;
use crate::shared::parse::parse_uuid;

mod goal;
mod project;
mod stage;
mod task;

pub fn router() -> Router<AppState> {
    Router::new()
        .merge(project::router())
        .merge(stage::router())
        .merge(goal::router())
        .merge(task::router())
}

pub(super) fn parse_path_id(
    raw: &str,
    field: &str,
    request_id: &RequestId,
) -> Result<Uuid, ApiError> {
    parse_uuid(raw, field).map_err(|error| error.into_api_error(request_id.as_str()))
}
