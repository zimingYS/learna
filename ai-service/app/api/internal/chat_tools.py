from __future__ import annotations

import logging
from typing import Any, Literal

from fastapi import APIRouter, Depends
from pydantic import BaseModel, ConfigDict, Field

from app.api.internal.chat import ProjectContext, _system_prompt
from app.api.internal.deps import get_llm_client
from app.llm import LlmClient
from app.schemas.base import ApiResponse

router = APIRouter()
logger = logging.getLogger(__name__)


class ToolFunction(BaseModel):
    model_config = ConfigDict(extra="forbid")

    name: str
    description: str
    parameters: dict[str, Any]


class ToolDefinition(BaseModel):
    model_config = ConfigDict(extra="forbid")

    type: Literal["function"] = "function"
    function: ToolFunction


class ToolMessage(BaseModel):
    model_config = ConfigDict(extra="forbid")

    role: Literal["user", "assistant", "tool"]
    content: str | None = None
    tool_call_id: str | None = None
    tool_calls: list[dict[str, Any]] | None = None


class ToolsChatRequest(BaseModel):
    model_config = ConfigDict(extra="forbid")

    messages: list[ToolMessage] = Field(min_length=1, max_length=32)
    tools: list[ToolDefinition] = Field(min_length=1, max_length=20)
    project: ProjectContext | None = None


@router.post("/chat/tools")
async def chat_tools(
    payload: ToolsChatRequest,
    llm: LlmClient = Depends(get_llm_client),  # noqa: B008  FastAPI 依赖注入标准写法
) -> ApiResponse:
    """带只读工具的对话补全: 返回最终文本或 tool_calls, Rust 负责执行工具。

    Python 不接触数据库; 工具定义来自 Rust 注册表, 工具结果也由 Rust 以 tool 消息回传。
    """
    messages = [_message_payload(message) for message in payload.messages]
    system_prompt = (
        _system_prompt(payload.project)
        + "\n你可以调用提供的只读工具查询用户真实学习数据。"
        "回答涉及用户数据的问题前必须先调用工具, 不得编造数据。"
        "涉及创建学习任务等写操作时, 必须调用 propose_create_task 生成提案, "
        "绝不能声称已经直接创建或修改了业务数据。"
    )
    reply = await llm.complete_with_tools(
        system_prompt=system_prompt,
        messages=messages,
        tools=[tool.model_dump(exclude_none=True) for tool in payload.tools],
    )

    logger.info(
        "chat tools done: messages=%s calls=%s",
        len(messages),
        len(reply.tool_calls),
    )
    return ApiResponse.ok(
        {
            "reply": reply.content,
            "tool_calls": [
                {"id": call.id, "name": call.name, "arguments": call.arguments}
                for call in reply.tool_calls
            ],
            "model": reply.model,
        }
    )


def _message_payload(message: ToolMessage) -> dict[str, Any]:
    payload: dict[str, Any] = {"role": message.role, "content": message.content}
    if message.role == "tool":
        payload["tool_call_id"] = message.tool_call_id
    if message.tool_calls:
        payload["tool_calls"] = message.tool_calls
    return payload
