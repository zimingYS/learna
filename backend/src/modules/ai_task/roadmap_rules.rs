//! M12 Phase 2：路线生成草案的二次校验（纯函数）。

use std::collections::HashSet;

use crate::modules::ai_task::roadmap_dto::PythonRoadmapStage;
use crate::shared::{AppError, AppResult};

pub const MAX_STAGES: usize = 12;
pub const MAX_NAME_CHARS: usize = 160;
pub const MAX_DESCRIPTION_CHARS: usize = 2000;
pub const MAX_GOAL_CHARS: usize = 2000;

pub fn normalize_goal(value: &str) -> AppResult<String> {
    let goal = value.trim();
    if goal.is_empty() {
        return Err(AppError::Validation(
            "goal_description 不能为空".to_string(),
        ));
    }
    if goal.chars().count() > MAX_GOAL_CHARS {
        return Err(AppError::Validation(format!(
            "goal_description 不能超过 {MAX_GOAL_CHARS} 字"
        )));
    }
    Ok(goal.to_string())
}

/// Python 已做严格 schema；这里是第二道闸，防止端点错配或模型越界时把脏数据落库。
pub fn validate_stages(stages: &[PythonRoadmapStage]) -> AppResult<()> {
    if stages.is_empty() || stages.len() > MAX_STAGES {
        return Err(AppError::Upstream(format!(
            "ai-service 返回的阶段数量必须在 1–{MAX_STAGES} 之间"
        )));
    }

    let mut names = HashSet::with_capacity(stages.len());
    for stage in stages {
        let name = stage.name.trim();
        if name.is_empty() || name.chars().count() > MAX_NAME_CHARS {
            return Err(AppError::Upstream(
                "ai-service 返回了空的或过长的阶段名称".to_string(),
            ));
        }
        if !names.insert(name.to_string()) {
            return Err(AppError::Upstream(format!(
                "ai-service 返回了重复的阶段名称: {name}"
            )));
        }
        if let Some(description) = &stage.description
            && description.chars().count() > MAX_DESCRIPTION_CHARS
        {
            return Err(AppError::Upstream(
                "ai-service 返回的阶段描述超过长度上限".to_string(),
            ));
        }
    }

    Ok(())
}

pub fn normalize_summary(value: &str) -> String {
    value.trim().chars().take(2000).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(name: &str, description: Option<&str>) -> PythonRoadmapStage {
        PythonRoadmapStage {
            name: name.to_string(),
            description: description.map(str::to_string),
        }
    }

    #[test]
    fn validates_stage_count_and_names() {
        assert!(validate_stages(&[]).is_err());
        assert!(validate_stages(&[stage("阶段一", None), stage("阶段二", Some("描述"))]).is_ok());
        assert!(validate_stages(&[stage("", None)]).is_err());
        assert!(validate_stages(&[stage("阶段一", None), stage("阶段一", None)]).is_err());
    }

    #[test]
    fn normalizes_goal() {
        assert_eq!(normalize_goal("  学习 Rust  ").unwrap(), "学习 Rust");
        assert!(normalize_goal("   ").is_err());
    }
}
