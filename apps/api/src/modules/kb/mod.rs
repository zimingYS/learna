//! Knowledge-base module: account-wide public library, project folders,
//! versioned documents, references, annotations and search.
//!
//! Tables: `kb_folders`, `kb_documents`, `kb_document_versions`,
//! `kb_document_refs`, `kb_document_annotations`.

mod model;
mod repo;
pub mod routes;
pub(crate) mod service;

pub use model::{
    CreateAnnotationRequest, CreateDocumentRequest, CreateFolderRequest, CreateReferenceRequest,
    KbAnnotation, KbAnnotationList, KbDocument, KbDocumentList, KbDocumentRef,
    KbDocumentReferenceList, KbDocumentReferencingProject, KbDocumentSummary, KbDocumentVersion,
    KbFolder, KbSearchItem, KbSearchResponse, KbTreeResponse, KbVersionList,
    PublishDocumentRequest, RestoreVersionRequest, UpdateAnnotationRequest, UpdateDocumentRequest,
    UpdateFolderRequest,
};
