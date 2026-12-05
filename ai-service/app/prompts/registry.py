"""Prompt 管理: 模板落文件, 代码只负责渲染。

放文件而不是拼在代码里的原因: 提示词是「内容」不是「逻辑」, 改措辞不该动 Python;
且 5 个类型的差异能被一眼看清, 也能被非开发协作者直接 review。
"""

from __future__ import annotations

from functools import lru_cache
from pathlib import Path

from app.schemas.analysis import AnalysisType

TEMPLATE_DIR = Path(__file__).parent / "templates"
SYSTEM_TEMPLATE = "_system.md"
MASTERY_TEMPLATE = "mastery_suggest.md"
PROPOSAL_TEMPLATE = "plan_propose.md"
ROADMAP_TEMPLATE = "roadmap_generate.md"
TASK_BREAKDOWN_TEMPLATE = "tasks_breakdown.md"
PRIORITY_TEMPLATE = "priority_suggest.md"
GOALS_TEMPLATE = "goals_suggest.md"
MILESTONES_TEMPLATE = "milestones_suggest.md"
QUESTION_TEMPLATE = "questions_generate.md"
CONTEXT_PLACEHOLDER = "{{context}}"
PERIOD_PLACEHOLDER = "{{period_days}}"
FOCUS_PLACEHOLDER = "{{focus}}"
DEFAULT_FOCUS = "(用户未指定额外关注点, 按该类型的通用视角分析)"


class PromptTemplateMissing(RuntimeError):
    """模板缺失 / 为空 / 缺关键占位符; 属部署缺陷, 必须在启动期暴露"""


@lru_cache(maxsize=1)
def system_prompt() -> str:
    return _read(SYSTEM_TEMPLATE)


@lru_cache(maxsize=8)
def user_template(analysis_type: AnalysisType) -> str:
    return _read(f"{analysis_type.value}.md")


def render_user_prompt(
    *,
    analysis_type: AnalysisType,
    context_json: str,
    period_days: int,
    focus: str | None,
) -> str:
    # 先替换短占位符, 最后塞 context: 学习文本里若含 {{...}} 不会被二次替换
    return (
        user_template(analysis_type)
        .replace(PERIOD_PLACEHOLDER, str(period_days))
        .replace(FOCUS_PLACEHOLDER, focus or DEFAULT_FOCUS)
        .replace(CONTEXT_PLACEHOLDER, context_json)
    )


@lru_cache(maxsize=1)
def mastery_template() -> str:
    return _read(MASTERY_TEMPLATE)


def render_mastery_prompt(*, context_json: str) -> str:
    """Mastery template: one context placeholder (M06 phase 2 / ADR-011 D8)."""
    return mastery_template().replace(CONTEXT_PLACEHOLDER, context_json)


@lru_cache(maxsize=1)
def proposal_template() -> str:
    """提案模板: 一个 context 占位符 (M12 Phase 1 / ADR-020)。"""
    return _read(PROPOSAL_TEMPLATE)


@lru_cache(maxsize=1)
def roadmap_template() -> str:
    """路线生成模板: 一个 context 占位符 (M12 Phase 2 / ADR-024)。"""
    return _read(ROADMAP_TEMPLATE)


def render_roadmap_prompt(*, context_json: str) -> str:
    return roadmap_template().replace(CONTEXT_PLACEHOLDER, context_json)


@lru_cache(maxsize=1)
def task_breakdown_template() -> str:
    """阶段目标拆解任务模板: 一个 context 占位符。"""
    return _read(TASK_BREAKDOWN_TEMPLATE)


def render_task_breakdown_prompt(*, context_json: str) -> str:
    return task_breakdown_template().replace(CONTEXT_PLACEHOLDER, context_json)


@lru_cache(maxsize=1)
def priority_template() -> str:
    """项目优先级建议模板。"""
    return _read(PRIORITY_TEMPLATE)


def render_priority_prompt(*, context_json: str) -> str:
    return priority_template().replace(CONTEXT_PLACEHOLDER, context_json)


@lru_cache(maxsize=1)
def goals_template() -> str:
    """阶段目标建议模板。"""
    return _read(GOALS_TEMPLATE)


def render_goals_prompt(*, context_json: str) -> str:
    return goals_template().replace(CONTEXT_PLACEHOLDER, context_json)


@lru_cache(maxsize=1)
def milestones_template() -> str:
    """阶段里程碑建议模板。"""
    return _read(MILESTONES_TEMPLATE)


def render_milestones_prompt(*, context_json: str) -> str:
    return milestones_template().replace(CONTEXT_PLACEHOLDER, context_json)


@lru_cache(maxsize=1)
def question_template() -> str:
    """生成练习题模板: 一个 context 占位符 (M08 Phase 3)。"""
    return _read(QUESTION_TEMPLATE)


def render_question_prompt(*, context_json: str) -> str:
    return question_template().replace(CONTEXT_PLACEHOLDER, context_json)


def assert_templates_present() -> None:
    """启动闸门: 缺模板直接让服务起不来, 而不是等用户点分析时才 500"""
    names = [
        SYSTEM_TEMPLATE,
        MASTERY_TEMPLATE,
        PROPOSAL_TEMPLATE,
        ROADMAP_TEMPLATE,
        TASK_BREAKDOWN_TEMPLATE,
        PRIORITY_TEMPLATE,
        GOALS_TEMPLATE,
        MILESTONES_TEMPLATE,
        QUESTION_TEMPLATE,
        *(f"{item.value}.md" for item in AnalysisType),
    ]
    absent = [name for name in names if not (TEMPLATE_DIR / name).is_file()]
    if absent:
        raise PromptTemplateMissing(
            f"prompt templates missing: {', '.join(absent)} (dir={TEMPLATE_DIR})"
        )

    for name in names:
        if not _read(name):
            raise PromptTemplateMissing(f"prompt template empty: {name}")

    # 用户模板缺 context 占位符就意味着学习数据永远进不了提示词, 必须拦
    no_context = [name for name in names[1:] if CONTEXT_PLACEHOLDER not in _read(name)]
    if no_context:
        raise PromptTemplateMissing(
            f"prompt templates missing {CONTEXT_PLACEHOLDER}: {', '.join(no_context)}"
        )


def _read(name: str) -> str:
    try:
        return (TEMPLATE_DIR / name).read_text(encoding="utf-8").strip()
    except OSError as exc:
        raise PromptTemplateMissing(f"cannot read prompt template {name}") from exc
