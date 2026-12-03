from __future__ import annotations

import json
import logging
from collections.abc import AsyncIterator
from typing import Literal

from fastapi import APIRouter, Depends
from fastapi.responses import StreamingResponse
from pydantic import BaseModel, ConfigDict, Field, ValidationError

from app.api.internal.deps import get_llm_client
from app.llm import LlmClient, LlmError, LlmOutputInvalid
from app.schemas.base import ApiResponse

router = APIRouter()
logger = logging.getLogger(__name__)

MAX_HISTORY = 20
MAX_REPLY = 20_000


class ChatMessage(BaseModel):
    model_config = ConfigDict(extra="forbid")

    role: Literal["user", "assistant"]
    content: str = Field(min_length=1, max_length=4000)


class ProjectContext(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str
    description: str | None = None


class ChatRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    messages: list[ChatMessage] = Field(min_length=1, max_length=MAX_HISTORY + 1)
    project: ProjectContext | None = None


class ChatReply(BaseModel):
    """LLM 必须返回的唯一合法形态; 多一个字段即校验失败"""

    model_config = ConfigDict(extra="forbid")

    reply: str = Field(min_length=1, max_length=MAX_REPLY)


@router.post("/chat")
async def chat(
    payload: ChatRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    """一次对话回复: 历史消息与项目上下文均由 Rust 侧过滤后传入, Python 不查库。

    M12-B 只做自然语言回复, 不执行任何工具; 工具调用与写操作提案在后续阶段接入。
    """
    transcript = "\n\n".join(
        f"{message.role}: {message.content}" for message in payload.messages
    )
    completion = await llm.complete_json(
        system_prompt=_system_prompt(payload.project),
        user_prompt=(
            "以下是用户与助手的对话记录。请以助手身份回复最后一条用户消息。\n\n"
            f"{transcript}\n\n"
            '只返回 JSON 对象 {"reply": "..."}, reply 使用简体中文、简洁可执行。'
        ),
    )

    try:
        result = ChatReply.model_validate(completion.content)
    except ValidationError as exc:
        summary = "; ".join(
            f"{'.'.join(str(item) for item in error['loc'])}: {error['msg']}"
            for error in exc.errors()[:3]
        )
        raise LlmOutputInvalid(
            f"模型输出结构不符合约定: {summary}", detail=summary
        ) from exc

    logger.info(
        "chat done: messages=%s reply_chars=%s",
        len(payload.messages),
        len(result.reply),
    )
    return ApiResponse.ok({"reply": result.reply.strip(), "model": completion.model})


@router.post("/chat/stream")
async def chat_stream(
    payload: ChatRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> StreamingResponse:
    """SSE 流式对话: 逐段推 `{"delta": "..."}`, 结束推 `{"done": true}`。

    M12-B2 只流式输出文本; 工具调用仍走后续阶段。错误以 `{"error": "..."}` 事件返回。
    """
    transcript = "\n\n".join(
        f"{message.role}: {message.content}" for message in payload.messages
    )
    system_prompt = _system_prompt(payload.project)
    user_prompt = (
        "以下是用户与助手的对话记录。请以助手身份回复最后一条用户消息。\n\n"
        f"{transcript}\n\n"
        "直接用简体中文回答, 简洁可执行, 不要输出 JSON。"
    )

    async def event_stream() -> AsyncIterator[str]:
        try:
            async for delta in llm.stream_text(
                system_prompt=system_prompt, user_prompt=user_prompt
            ):
                yield f"data: {json.dumps({'delta': delta}, ensure_ascii=False)}\n\n"
            yield (
                "data: "
                + json.dumps(
                    {"done": True, "model": llm.model_name or None},
                    ensure_ascii=False,
                )
                + "\n\n"
            )
        except LlmError as exc:
            yield (
                "data: "
                + json.dumps({"error": exc.message}, ensure_ascii=False)
                + "\n\n"
            )

    return StreamingResponse(
        event_stream(),
        media_type="text/event-stream",
        headers={"Cache-Control": "no-cache", "X-Accel-Buffering": "no"},
    )


def _system_prompt(project: ProjectContext | None) -> str:
    prompt = (
        "你是 Learna 的学习助手。你帮助用户理解学习数据、规划学习任务、解释产品功能。"
        "回答必须基于用户提供的信息, 不要编造不存在的数据或进度。"
        "当前版本只做对话与建议, 不直接修改任何业务数据。"
    )
    if project is not None:
        prompt += f"\n当前项目: {project.name}"
        if project.description:
            prompt += f" ({project.description})"
    return prompt
