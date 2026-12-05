from __future__ import annotations

from fastapi import APIRouter, Depends

from app.api.internal import (
    chat,
    chat_tools,
    documents,
    goals,
    learning,
    llm_test,
    mastery,
    milestones,
    plans,
    priority,
    questions,
    reports,
    roadmaps,
    status,
    tasks,
)
from app.api.internal.auth import require_internal_token

router = APIRouter(
    prefix="/internal",
    dependencies=[Depends(require_internal_token)],
)

for sub in (
    roadmaps,
    questions,
    learning,
    plans,
    priority,
    reports,
    documents,
    goals,
    status,
    tasks,
    mastery,
    milestones,
    llm_test,
    chat,
    chat_tools,
):
    router.include_router(sub.router, tags=["internal"])
