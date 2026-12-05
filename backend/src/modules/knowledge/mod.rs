//! 知识库域（LearningCollection）：
//! 知识库容器 / 多级目录节点 / 学习资料 / 项目关联。
//!
//! 与 M03 内容域的分工：
//! - `learning_contents` 是可复用的学习文档，本模块只挂载引用，不复制正文；
//! - `collection_nodes` 是组织位置，删除目录不会删除文档；
//! - 项目级目标掌握等级仍在 `project_contents`，知识库不覆盖项目设置。

pub mod dto;
pub mod handler;
pub mod rules;
pub mod service;

pub use handler::{
    attach_node_content, create_collection, create_node, create_node_content, create_resource,
    delete_collection, delete_node, delete_resource, detach_node_content, detail_collection,
    download_resource, link_collection_project, list_collection_projects, list_collections,
    list_node_resources, node_tree, unlink_collection_project, update_collection, update_node,
    upload_resource,
};
