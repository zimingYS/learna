//! M09 Phase 2：附件的 MIME / 大小 / 文件名规则（纯函数）。
//!
//! 附件规格在 PRD §18 第 11 项尚未冻结，这里是 v1 的临时口径（ADR-025）：
//! 单文件 ≤ 20MB；只接受图片、文档、音频、视频与 zip；不做图片压缩。

use crate::shared::enums::ArtifactAssetRole;
use crate::shared::{AppError, AppResult};

pub const MAX_ASSET_BYTES: usize = 20 * 1024 * 1024;
pub const MAX_FILE_NAME_CHARS: usize = 255;

const ALLOWED_MIME: &[&str] = &[
    "image/jpeg",
    "image/png",
    "image/webp",
    "image/gif",
    "application/pdf",
    "application/msword",
    "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
    "text/plain",
    "text/markdown",
    "audio/mpeg",
    "audio/wav",
    "audio/mp4",
    "video/mp4",
    "video/webm",
    "application/zip",
];

pub fn validate_size(size: usize) -> AppResult<()> {
    if size == 0 {
        return Err(AppError::Validation("附件不能为空".to_string()));
    }
    if size > MAX_ASSET_BYTES {
        return Err(AppError::Validation(format!(
            "附件不能超过 {} MB",
            MAX_ASSET_BYTES / 1024 / 1024
        )));
    }
    Ok(())
}

pub fn validate_mime(mime: &str) -> AppResult<()> {
    if ALLOWED_MIME.contains(&mime) {
        Ok(())
    } else {
        Err(AppError::Validation(format!(
            "不支持的附件类型: {mime}；v1 支持图片/文档/音频/视频/zip"
        )))
    }
}

pub fn normalize_file_name(value: Option<&str>) -> AppResult<Option<String>> {
    let Some(raw) = value else {
        return Ok(None);
    };
    let name = raw
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or(raw)
        .trim()
        .to_string();
    if name.is_empty() {
        return Ok(None);
    }
    if name.chars().count() > MAX_FILE_NAME_CHARS {
        return Err(AppError::Validation("文件名不能超过 255 字".to_string()));
    }
    Ok(Some(name))
}

pub fn role_for_mime(mime: &str, requested: Option<&str>) -> AppResult<ArtifactAssetRole> {
    if let Some(value) = requested {
        return parse_role(value);
    }
    if mime.starts_with("image/") {
        Ok(ArtifactAssetRole::Screenshot)
    } else if mime.starts_with("audio/") {
        Ok(ArtifactAssetRole::Audio)
    } else if mime.starts_with("video/") {
        Ok(ArtifactAssetRole::Video)
    } else if mime == "application/zip" {
        Ok(ArtifactAssetRole::Archive)
    } else if mime.starts_with("text/") || mime.contains("word") || mime == "application/pdf" {
        Ok(ArtifactAssetRole::Document)
    } else {
        Ok(ArtifactAssetRole::Other)
    }
}

pub fn parse_role(value: &str) -> AppResult<ArtifactAssetRole> {
    ArtifactAssetRole::parse(value.trim())
        .map_err(|_| AppError::Validation(format!("未知附件角色: {}", value.trim())))
}

pub fn extension_for_mime(mime: &str) -> &'static str {
    match mime {
        "image/jpeg" => "jpg",
        "image/png" => "png",
        "image/webp" => "webp",
        "image/gif" => "gif",
        "application/pdf" => "pdf",
        "application/msword" => "doc",
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document" => "docx",
        "text/plain" => "txt",
        "text/markdown" => "md",
        "audio/mpeg" => "mp3",
        "audio/wav" => "wav",
        "audio/mp4" => "m4a",
        "video/mp4" => "mp4",
        "video/webm" => "webm",
        "application/zip" => "zip",
        _ => "bin",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn size_limits() {
        assert!(validate_size(0).is_err());
        assert!(validate_size(MAX_ASSET_BYTES + 1).is_err());
        assert!(validate_size(10).is_ok());
    }

    #[test]
    fn mime_whitelist_and_role() {
        assert!(validate_mime("image/png").is_ok());
        assert!(validate_mime("application/x-msdownload").is_err());
        assert_eq!(
            role_for_mime("image/png", None).unwrap(),
            ArtifactAssetRole::Screenshot
        );
        assert_eq!(
            role_for_mime("application/pdf", None).unwrap(),
            ArtifactAssetRole::Document
        );
        assert_eq!(
            role_for_mime("application/pdf", Some("other")).unwrap(),
            ArtifactAssetRole::Other
        );
    }

    #[test]
    fn file_name_strips_paths() {
        assert_eq!(
            normalize_file_name(Some("C:\\tmp\\a.png")).unwrap(),
            Some("a.png".to_string())
        );
    }
}
