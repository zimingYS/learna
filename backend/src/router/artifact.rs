//! 实践成果域路由。

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get};

use crate::app_state::AppState;
use crate::modules::artifact::{asset_rules, handler};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(handler::list).post(handler::create))
        .route(
            "/{id}",
            get(handler::fetch)
                .patch(handler::update)
                .delete(handler::delete),
        )
        .route(
            "/{id}/contents",
            get(handler::list_contents).put(handler::replace_contents),
        )
        .route(
            "/{id}/attachments",
            get(handler::list_attachments).post(handler::upload_attachment),
        )
        .route(
            "/{id}/attachments/{asset_id}",
            delete(handler::delete_attachment),
        )
        .route(
            "/{id}/attachments/{asset_id}/download",
            get(handler::download_attachment),
        )
        .layer(DefaultBodyLimit::max(
            asset_rules::MAX_ASSET_BYTES + 1024 * 1024,
        ))
}
