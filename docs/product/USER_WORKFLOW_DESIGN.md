# User Workflow and Cross-Feature Flow Design

**Task:** P0-03
**Status:** Design baseline for review
**Implementation:** none in this task

## 0. V2 修订（2026-12-04）

- 基础学习流程不再强制路线版本：项目 → 目标（可选）→ 任务 → 学习；路线/阶段/里程碑/依赖为高级能力。
- Todo 独立于 LearningTask；Todo 可显式转为正式任务（v1.0 基线要求，当前实现待补）。
- AI 对话与提案分离；AI 只读工具 + 写操作 proposal → 用户确认。
- 本文 §1–§20 与 `PRODUCT_BASELINE_V2.md` 冲突的旧流程，以基线 V2 为准。

Legend:

- **User** — explicit user action
- **Derived** — system-derived state
- **AI** — AI-suggested output
- **Confirmed** — applied only after user confirmation

---

## 1. Create Project → Goals → Roadmap

- Entry/actions: My Projects → create; activate; Planning → create goals; create/confirm roadmap or AI draft.
- Pages: My Projects, Project Overview, Project Planning.
- Modules/entities: M02 LearningProject; M04 ProjectGoal/Roadmap/Stage; M12 draft.
- API: `POST /projects`, `/projects/{id}/activate`, `/projects/{id}/goals`, `/projects/{id}/roadmaps`, `/ai/roadmaps/generate`.
- State: draft → active; roadmap draft → confirmed active.
- Permission: owner-only project/planning writes.
- Failure/cancel: keep form; failed confirmation stays draft; no partial project deletion.
- Transactions: project creation single statement; planning writes per resource.
- Audit/type: User project creation; AI roadmap is AI draft; confirmation is User.

## 2. Create Stages/Milestones → Tasks

- Entry/actions: Planning → roadmap → stages/milestones → tasks; dependencies.
- Pages: Project Planning.
- Modules/entities: M04 Stage, Milestone, LearningTask, TaskDependency.
- API: `/projects/{id}/roadmaps/{rid}/stages`, `/milestones`, `/tasks`, `/tasks/{tid}/dependencies`.
- State: stage pending/active/completed/skipped; task todo/in_progress/blocked/completed/cancelled.
- Permission: project owner; task/stage must belong to project.
- Failure/cancel: keep input; cannot attach task to another project.
- Transactions: one resource per command; dependency creation validates both tasks.
- Audit/type: User; stage transitions follow existing rules.

## 3. Global Knowledge → ProjectContent

- Entry/actions: Project Contents → search global library → select → attach.
- Pages: Project Contents, global Knowledge Library.
- Modules/entities: M03 LearningContent, ProjectContent.
- API: `GET /learning-contents?q=`, `POST /project-contents`.
- State: ProjectContent created with project-specific target/status/priority.
- Permission: content owner; project owner; no cross-user references.
- Failure/cancel: attach failure keeps selection; duplicate project+content rejected.
- Transactions: one ProjectContent insert; optional content creation separate or same orchestrated flow.
- Audit/type: User.

## 4. Create Content Inside Project → Link Current Project

- Entry/actions: Project Contents → create new → fill asset → auto-link current project.
- Pages: Project Contents / content form.
- Modules/entities: M03 LearningContent + ProjectContent.
- API: `POST /learning-contents`, `POST /project-contents`.
- State: asset created; project link created; target/status project-specific.
- Permission: owner; current project.
- Failure/cancel: if asset created but link fails, show explicit recovery; no duplicate asset on retry.
- Transactions: ideally backend composite endpoint or idempotent flow; until then two-step API with clear recovery.
- Audit/type: User.

## 5. Project Content → Stage/Task

- Entry/actions: Project Content or Planning → choose content → link task/stage.
- Pages: Project Planning, Project Contents.
- Modules/entities: M04 TaskContent (candidate), ProjectContent.
- API: TaskContent endpoints after ADR-033; current no direct relation.
- State: task-content relation; no automatic mastery/status change.
- Permission: same project only.
- Failure/cancel: cross-project link rejected; detach content leaves task.
- Transactions: relation insert/delete single transaction.
- Audit/type: User; **blocked until ADR-033 approved**.

## 6. Task → ScheduledActivity

- Entry/actions: Task → plan today → date/time/minutes.
- Pages: Project Execution, global Today.
- Modules/entities: LearningTask, ScheduledActivity.
- API: `POST /scheduled-activities` with `task_id`.
- State: planned activity scheduled/proposed; task unchanged.
- Permission: task owner/project; project active for writes.
- Failure/cancel: conflict warning; user may override; cancel leaves task.
- Transactions: activity insert + conflict validation in one transaction.
- Audit/type: User; AI scheduling may create proposals, not direct writes.

## 7. Content → Learning Schedule

- Entry/actions: Project Content → arrange learning/review.
- Pages: Project Contents, Project Execution.
- Modules/entities: ProjectContent, ScheduledActivity, ReviewItem.
- API: `POST /scheduled-activities` with `content_id`; review creation via `/reviews`.
- State: planned learning/review; content status unchanged.
- Permission: content must be linked to current project if project context is explicit.
- Failure/cancel: ambiguous content across projects requires project choice; no silent project guess.
- Transactions: activity insert; review scheduling per M07.
- Audit/type: User.

## 8. Review Queue → Review Schedule

- Entry/actions: Review item → schedule on date/time.
- Pages: Project Mastery & Reviews, global Review Center, Today.
- Modules/entities: ReviewItem, ScheduledActivity.
- API: `POST /scheduled-activities` with `review_item_id`; review APIs.
- State: scheduled; review item not marked complete until actual review feedback.
- Permission: review owner/project context.
- Failure/cancel: no duplicate active review schedule; reschedule/cancel supported.
- Transactions: activity insert; no review history change.
- Audit/type: User.

## 9. Planned Activity → Start Learning

- Entry/actions: Activity → start timer/form.
- Pages: Project Execution, global Today.
- Modules/entities: ScheduledActivity, LearningSession.
- API: `POST /learning-sessions`; plan-session link after ADR-035.
- State: session in progress; plan remains planned until explicit completion.
- Permission: activity owner; session primary project must match/derive.
- Failure/cancel: timer draft preserved locally; no fake session on cancel.
- Transactions: session creation + links in one transaction.
- Audit/type: User; no automatic session from plan completion.

## 10. Record Actual Time, Summary, Evidence

- Entry/actions: finish timer/manual record → summary/problems/next steps/evidence.
- Pages: Project Execution, global Learning Records.
- Modules/entities: LearningSession, LearningEvidence.
- API: `POST/PATCH /learning-sessions`, `POST /evidence`.
- State: session saved; evidence saved; plan/task status unchanged.
- Permission: owner; primary project ownership.
- Failure/cancel: no success until API confirms; input preserved.
- Transactions: session writes; evidence separate by design.
- Audit/type: User.

## 11. One Session ↔ Multiple Tasks/Contents/Projects

- Entry/actions: session form → select multiple tasks/contents; one primary project, optional related projects.
- Pages: Project Execution, global Learning Records.
- Modules/entities: LearningSession, TaskSession, SessionContent, SessionProject.
- API: `PUT /learning-sessions/{id}/tasks|contents|projects`.
- State: links saved; duration counted only for primary project.
- Permission: all linked resources must belong to user; project links valid.
- Failure/cancel: invalid link rolls back replacement; input retained.
- Transactions: replacement sets in one transaction.
- Audit/type: User.

## 12. Evidence → Mastery Assessment

- Entry/actions: session evidence → project content assessment (self/system/AI).
- Pages: Project Mastery & Reviews.
- Modules/entities: LearningEvidence, MasteryAssessment, ProjectContent.
- API: mastery endpoints; project content patch.
- State: suggestion/assessment row; recognized level only after confirmation.
- Permission: project content owner; evidence belongs to user/project context.
- Failure/cancel: insufficient evidence keeps current level; reject only affects suggestion.
- Transactions: assessment insert; confirmation updates current recognition.
- Audit/type: Self = User; system = Derived; AI = AI; recognition = Confirmed.

## 13. Mastery → Project Review Scheduling

- Entry/actions: confirmed level → review item creation/update; optional manual review.
- Pages: Project Mastery & Reviews, global Review Center.
- Modules/entities: ProjectContent, ReviewItem, ReviewPolicy.
- API: `/reviews`, `/review-policies`.
- State: review active/paused; next date computed by M07.
- Permission: project content owner.
- Failure/cancel: no review if content not in project; no cross-project sync.
- Transactions: review item upsert; history append.
- Audit/type: Derived scheduling + User review actions.

## 14. Practice → Wrong Question → Review

- Entry/actions: practice → wrong question → add review.
- Pages: Project Practice & Outcomes, global question bank/review center.
- Modules/entities: PracticeSession, PracticeAnswer, WrongQuestionState, ReviewItem.
- API: practice endpoints, wrong-question API, review create.
- State: wrong state active/mastered/ignored; review item active.
- Permission: project/user.
- Failure/cancel: no duplicate review; wrong question remains independent.
- Transactions: practice completion; wrong update; review creation separate.
- Audit/type: User practice; review link **partially blocked**: current ReviewItem has no question_id; Phase 5 must define.

## 15. Practice Activity → Artifact

- Entry/actions: project practice → create artifact → links/contents/attachments.
- Pages: Project Practice & Outcomes, global artifacts.
- Modules/entities: Artifact, ArtifactContent, ArtifactAsset, ProjectContent.
- API: `/artifacts`, contents, attachments.
- State: artifact saved; evidence attached; mastery unchanged.
- Permission: project/user; file MIME/size checks.
- Failure/cancel: upload errors keep artifact draft; no fake success.
- Transactions: artifact metadata; file storage atomic commit.
- Audit/type: User.

## 16. Project Schedule → Global Today

- Entry/actions: project plans same activities; global view aggregates.
- Pages: Project Execution, global Today.
- Modules/entities: ScheduledActivity, DailyLearningGoal.
- API: `/scheduled-activities`, `/daily-goals`, `/scheduling/suggestions`.
- State: same activity rows; no duplicate global copy.
- Permission: owner; project filter only current project.
- Failure/cancel: overload is advisory; no auto delete.
- Transactions: per-activity writes.
- Audit/type: User; AI suggestions via Proposal.

## 17. Project Data → Global Analytics

- Entry/actions: project analytics/global reports.
- Pages: Project Analytics, global Analytics.
- Modules/entities: M11 aggregations, sessions, tasks, stages, mastery, reviews.
- API: `/analytics/*`.
- State: read-only; no writes.
- Permission: owner; project drilldown constrained.
- Failure/cancel: partial data marked; no fake numbers.
- Transactions: read-only snapshot where available.
- Audit/type: Derived.

## 18. Project Context → AI → Proposal → Confirm

- Entry/actions: project AI → analysis/roadmap/plan proposal → diff → accept/reject.
- Pages: Project Overview/Execution/Analytics, AI Assistant, Proposal Center.
- Modules/entities: AI request, Proposal, target domain.
- API: `/ai/*`, `/proposals`, accept/reject.
- State: pending → accepted/applied or rejected; expired/conflict handled.
- Permission: project context validated by Rust; proposal owner only.
- Failure/cancel: AI failure no writes; apply failure no partial writes.
- Transactions: accept revalidates target and applies in domain transaction.
- Audit/type: AI suggestion; user Confirmed.

## 19. Archived Project Historical View

- Entry/actions: open archived project/global history filters.
- Pages: project pages read-only, global Learning Records/Review Center/Analytics.
- Modules/entities: project/archived flags and all history.
- API: existing reads; no new write.
- State: project archived; new writes disabled; history retained.
- Permission: owner.
- Failure/cancel: archived project direct write returns conflict.
- Transactions: archive single statement; history untouched.
- Audit/type: User archive; Derived read-only.

---

## 20. Common Rules

1. Every project flow uses `projectId` from route; server re-checks ownership.
2. Plan, task and session statuses remain independent.
3. Only primary project duration counts.
4. AI never writes facts directly.
5. No fake data, no empty placeholders.
6. Failures preserve input and show actionable errors.
7. Audit/history is required for destructive or application actions.
8. TaskContent and schedule linkage are blocked on ADR approval (P0-04).
