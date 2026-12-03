from __future__ import annotations

from fastapi import APIRouter, Depends

from app.api.internal import (
    chat,
    documents,
    learning,
    llm_test,
    mastery,
    plans,
    questions,
    reports,
    roadmaps,
    status,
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
    reports,
    documents,
    status,
    mastery,
    llm_test,
    chat,
):
    router.include_router(sub.router, tags=["internal"])
