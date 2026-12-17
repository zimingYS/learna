//! Knowledge-base module: project folders and Markdown documents.
//!
//! Tables: `kb_folders`, `kb_documents`.

mod model;
mod repo;
pub mod routes;
pub(crate) mod service;

pub use model::{
    CreateDocumentRequest, CreateFolderRequest, KbDocument, KbDocumentSummary, KbFolder,
    KbSearchItem, KbSearchResponse, KbTreeResponse,
};
