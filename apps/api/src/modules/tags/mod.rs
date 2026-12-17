mod model;
mod repo;
pub mod routes;
mod service;

pub use model::{
    AttachTagRequest, CreateTagCategoryRequest, CreateTagRequest, EntityTagsResponse, Tag,
    TagCategory, TagCategoryList, TagList, UpdateTagCategoryRequest, UpdateTagRequest,
};
pub use service::{attach_tag, detach_tag};
