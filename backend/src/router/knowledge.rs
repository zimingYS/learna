//! 知识库域路由：知识库 / 多级目录节点 / 学习资料。
//!
//! 知识库与内容一样是用户级资源，不挂在 `/projects/{id}` 下；
//! 项目关联是独立子资源，解除关联不会删除内容资产。

use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::routing::{delete, get, patch, post};

use crate::app_state::AppState;
use crate::modules::artifact::asset_rules;
use crate::modules::knowledge::handler;

pub fn collections_router() -> Router<AppState> {
    Router::new()
        .route(
            "/",
            get(handler::list_collections).post(handler::create_collection),
        )
        .route(
            "/{collection_id}",
            get(handler::detail_collection)
                .patch(handler::update_collection)
                .delete(handler::delete_collection),
        )
        .route("/{collection_id}/tree", get(handler::node_tree))
        .route("/{collection_id}/nodes", post(handler::create_node))
        .route(
            "/{collection_id}/projects",
            get(handler::list_collection_projects).post(handler::link_collection_project),
        )
        .route(
            "/{collection_id}/projects/{project_id}",
            delete(handler::unlink_collection_project),
        )
}

pub fn nodes_router() -> Router<AppState> {
    Router::new()
        .route(
            "/{node_id}",
            patch(handler::update_node).delete(handler::delete_node),
        )
        .route(
            "/{node_id}/content",
            post(handler::create_node_content)
                .put(handler::attach_node_content)
                .delete(handler::detach_node_content),
        )
        .route(
            "/{node_id}/resources",
            get(handler::list_node_resources).post(handler::create_resource),
        )
        .route(
            "/{node_id}/resources/upload",
            post(handler::upload_resource),
        )
        .layer(DefaultBodyLimit::max(
            asset_rules::MAX_ASSET_BYTES + 1024 * 1024,
        ))
}

pub fn resources_router() -> Router<AppState> {
    Router::new()
        .route("/{resource_id}", delete(handler::delete_resource))
        .route("/{resource_id}/download", get(handler::download_resource))
}
