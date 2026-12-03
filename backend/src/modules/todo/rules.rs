//! 待办字段校验与筛选视图解析（纯函数 + 单测）。

use crate::shared::{AppError, AppResult};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TodoView {
    All,
    Today,
    Overdue,
}

pub fn parse_view(value: Option<&str>) -> AppResult<TodoView> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("all") => Ok(TodoView::All),
        Some("today") => Ok(TodoView::Today),
        Some("overdue") => Ok(TodoView::Overdue),
        Some(other) => Err(AppError::Validation(format!(
            "不支持的待办筛选: {other}（可选 all / today / overdue）"
        ))),
    }
}

pub fn normalize_title(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation("待办标题不能为空".to_string()));
    }
    if trimmed.chars().count() > 200 {
        return Err(AppError::Validation(
            "待办标题不能超过 200 字符".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

pub fn normalize_note(value: &str) -> AppResult<String> {
    let trimmed = value.trim();
    if trimmed.chars().count() > 1000 {
        return Err(AppError::Validation(
            "待办备注不能超过 1000 字符".to_string(),
        ));
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_defaults_to_all_and_rejects_unknown() {
        assert_eq!(parse_view(None).unwrap(), TodoView::All);
        assert_eq!(parse_view(Some(" ")).unwrap(), TodoView::All);
        assert_eq!(parse_view(Some("today")).unwrap(), TodoView::Today);
        assert_eq!(parse_view(Some("overdue")).unwrap(), TodoView::Overdue);
        assert!(parse_view(Some("week")).is_err());
    }

    #[test]
    fn title_and_note_are_trimmed_and_bounded() {
        assert_eq!(normalize_title("  买菜  ").unwrap(), "买菜");
        assert!(normalize_title("   ").is_err());
        assert!(normalize_title(&"a".repeat(201)).is_err());
        assert_eq!(normalize_note("  备注  ").unwrap(), "备注");
        assert!(normalize_note(&"a".repeat(1001)).is_err());
    }
}
