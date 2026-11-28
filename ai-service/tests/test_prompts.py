"""Prompt 渲染与模板完整性测试。

模板是「内容», 但它一旦缺占位符就会让整个分析静默失去数据, 所以要有测试兜住。
"""

from __future__ import annotations

import pytest
from app.prompts import (
    DEFAULT_FOCUS,
    PromptTemplateMissing,
    assert_templates_present,
    render_user_prompt,
    system_prompt,
)
from app.prompts.registry import TEMPLATE_DIR, user_template
from app.schemas.analysis import AnalysisType


def test_templates_present() -> None:
    assert_templates_present()


def test_system_prompt_forbids_fabrication() -> None:
    text = system_prompt()
    assert "JSON" in text
    # 这三条是防幻觉的底线约束, 被改动时应显式失败而不是静默生效
    assert "不得编造" in text
    assert "data_note" in text
    assert "简化中文" in text or "简体中文" in text


@pytest.mark.parametrize("analysis_type", list(AnalysisType))
def test_render_injects_context_and_period(analysis_type: AnalysisType) -> None:
    rendered = render_user_prompt(
        analysis_type=analysis_type,
        context_json='{"sessions": ["真实数据"]}',
        period_days=14,
        focus="关注 408",
    )

    assert '{"sessions": ["真实数据"]}' in rendered
    assert "14" in rendered
    assert "关注 408" in rendered
    assert "{{context}}" not in rendered
    assert "{{period_days}}" not in rendered
    assert "{{focus}}" not in rendered


@pytest.mark.parametrize("analysis_type", list(AnalysisType))
def test_render_without_focus_uses_default(analysis_type: AnalysisType) -> None:
    rendered = render_user_prompt(
        analysis_type=analysis_type,
        context_json="{}",
        period_days=30,
        focus=None,
    )

    assert DEFAULT_FOCUS in rendered


def test_context_placeholder_not_replaced_twice() -> None:
    # 先替换短占位符再塞 context, 学习文本里出现 {{period_days}} 不应被二次替换
    rendered = render_user_prompt(
        analysis_type=AnalysisType.SESSION_SUMMARY,
        context_json='{"note": "{{period_days}}"}',
        period_days=7,
        focus=None,
    )

    assert '{"note": "{{period_days}}"}' in rendered


@pytest.mark.parametrize("analysis_type", list(AnalysisType))
def test_every_template_mentions_json_structure(analysis_type: AnalysisType) -> None:
    # json_object 模式下多数 provider 要求提示词里出现 JSON 字样与结构说明
    text = user_template(analysis_type)
    assert "JSON" in text.upper()
    assert "headline" in text
    assert "findings" in text


def test_missing_template_dir_raises(tmp_path, monkeypatch) -> None:
    import app.prompts.registry as registry

    monkeypatch.setattr(registry, "TEMPLATE_DIR", tmp_path)
    with pytest.raises(PromptTemplateMissing):
        registry.assert_templates_present()


def test_template_dir_is_inside_app_package() -> None:
    # 模板必须随 app 一起打包(Dockerfile COPY app ./app), 不能放到仓库根
    assert TEMPLATE_DIR.parent.name == "prompts"
    assert (TEMPLATE_DIR / "_system.md").is_file()
