# Project Workspace Design

**Task:** P0-02
**Status:** Revised by `PRODUCT_BASELINE_V2.md` §5–§6 (2026-12-04)
**Related:** `PRODUCT_INFORMATION_ARCHITECTURE_V2.md`, `PRODUCT_BASELINE_V2.md`

> **2026-12-04 修订：** 普通模式不强制路线版本；阶段/里程碑/依赖为高级能力。8 个区域已全部落地；阶段目标已收敛为 `project_goals.stage_id` 单阶段归属（migration 0029），`goal_stages` 仅保留历史兼容。

---

## 1. Layout

```text
Global top bar: search / notifications / account
Project breadcrumb: My Projects / Project name
Project header: name, type, status, deadline, current stage, quick actions
Project secondary nav: Overview | Planning | Contents | Execution |
                       Mastery & Reviews | Practice & Outcomes | Analytics | Settings
Project content: RouterView
```

- One layout for all project routes.
- Project id comes from the route, not a global default.
- Project header does not duplicate analytics; metrics live in Overview/Analytics.
- Desktop: horizontal secondary nav; mobile: horizontally scrollable.

Suggested components (Phase 1 target, reuse existing components first):

```text
frontend/src/layouts/ProjectWorkspaceLayout.vue
frontend/src/components/projects/ProjectHeader.vue
frontend/src/components/navigation/ProjectNavigation.vue
frontend/src/components/projects/ProjectBreadcrumb.vue
frontend/src/components/projects/ProjectQuickActions.vue
frontend/src/composables/useProjectContext.ts
```

---

## 2. Project Header

Shows:

- name, description;
- type and status;
- importance and temporary priority;
- deadline type/value;
- current active stage;
- theory/practice module flags;
- lifecycle actions.

Quick actions:

| Action | Target | Preconditions |
|---|---|---|
| New task | Planning | project not archived/deleting |
| Plan today | Execution | project active/paused? follow current rules |
| Record learning | Execution / session form | project readable |
| AI suggestion | project AI card / `/ai?project=id` | AI configured; degrades |
| Project settings | Settings | always visible |

No quick action writes data directly; it opens the corresponding form/page.

---

## 3. Project Navigation

| Label | Route | Visibility | Notes |
|---|---|---|---|
| Overview | `/projects/:id` | always | project state and entry points |
| Planning | `/projects/:id/planning` | always | goals/routes/stages/tasks |
| Contents | `/projects/:id/contents` | theory enabled or history exists | project content context |
| Execution | `/projects/:id/execution` | always | project schedule + sessions |
| Mastery & Reviews | `/projects/:id/mastery` | theory enabled or history exists | project mastery/reviews |
| Practice & Outcomes | `/projects/:id/practice` | practice enabled or history exists | practice/wrong/artifacts |
| Analytics | `/projects/:id/analytics` | always | read-only |
| Settings | `/projects/:id/settings` | always | project config/lifecycle |

Deep links:

- `/projects/:id/reviews` → Mastery & Reviews review tab;
- `/projects/:id/artifacts` → Practice & Outcomes outcomes tab.

They are tab deep links, not new data ownership.

---

## 4. Context Rules

1. `projectId` from `route.params.projectId`.
2. Layout fetches `GET /projects/{id}` once and provides `project/loading/error/refresh`.
3. Invalid id, not found or forbidden → project-level error; do not leak existence.
4. No fallback to first active project.
5. Refreshing a deep route restores the same project and tab.
6. Switching projects only through explicit project switcher/list; preserve current subpage intent.
7. All requests use the current project id; stale responses from a previous project must not overwrite the new context.
8. Archived project: read-only mode; hide/disable new writes.
9. Closed module: show read-only history state; no fake data.

---

## 5. Overview Page

Five independent metric groups:

1. Planning: stage/task counts and completion; skipped/cancelled shown separately.
2. Content: status distribution; achieved count.
3. Mastery: recognized vs target; assessed count; weak content.
4. Time: total minutes, sessions, active days.
5. Outcomes: artifact count, attachments, linked content.

Other sections:

- Current stage card: name/status/progress/actions.
- Today's project work: scheduled activities, due tasks, due reviews.
- Recent activity: sessions filtered by `primary_project_id`.
- AI next step: project-scoped analysis/proposal; empty/degraded states.
- Quick links to all project pages.

Data sources:

| Block | API |
|---|---|
| Project | `GET /projects/{id}` |
| Planning/time | `GET /analytics/projects/{id}` |
| Content/mastery | `GET /analytics/contents?project_id`, `GET /project-contents?project_id` |
| Today | `GET /scheduled-activities?from&to` (project filter pending Phase 4), `GET /reviews?project_id` |
| Recent | `GET /learning-sessions?primary_project_id` |
| Outcomes | `GET /artifacts?project_id` |
| AI | `/ai/status`, `/ai/analysis`, `/ai/plans/propose` |

No hard-coded numbers. Each block has loading/empty/error states. A failed block must not blank the whole page.

---

## 6. Planning Page

- Goals, roadmap versions, stages, milestones, tasks, dependencies.
- Reuse current `GoalPanel`, `RoadmapPanel`, `StageBoard`, `TaskPanel`.
- Project id from route, not a page-local project selector.
- AI roadmap generation carries project id; draft only, user confirms.
- Task may have no stage/milestone.
- Stage lifecycle follows existing rules.
- Task content association arrives in Phase 3 after ADR-033.
- Do not put task state machine in frontend; use existing APIs.

---

## 7. Contents Page

- List current project ProjectContent.
- Add from global knowledge library (`q` search) or create new asset + link.
- Edit project target/status/priority/auto-review.
- Open asset body/tags/relations; link to global Knowledge Library.
- Detach project link without deleting LearningContent.
- Show linked tasks (Phase 3).
- Warn that editing shared asset affects other projects.
- Similar-title hint, not blocking.

---

## 8. Execution Page

- Project schedule, today's tasks, due reviews, unscheduled tasks.
- Timer/manual session creation; prefill project/task/content.
- Session evidence and links.
- Planned vs actual minutes.
- Plan status and actual learning status separate.
- Project schedule uses same ScheduledActivity as global Today.
- Phase 4 needs `ScheduledActivity.project_id` and plan-session linkage (ADR-034/035).

---

## 9. Mastery & Reviews Page

- Project content mastery list and assessment history.
- Self/system/AI assessment and confirm/reject.
- Project review queue filtered by project.
- Review feedback, pause/resume/archive, reschedule, policy, share.
- Review result only affects this project context by default.
- No "learn once, level up automatically".

---

## 10. Practice & Outcomes Page

- Project question sets, practice sessions, wrong questions, artifacts.
- Practice results trace to question/content/project.
- Wrong questions remain independent.
- Artifacts link to project/content/task/skill.
- Phase 5 must define project question pool filtering; current random practice ignores projectId.
- Global question library remains available as a shared asset.

---

## 11. Analytics Page

- Time, task/stage, content mastery, review, practice/wrong, artifacts, trend.
- Reuse M11 read-only APIs.
- No composite completion rate.
- No statistics SQL duplicated in project module.
- Metric cards link to the corresponding project page.

---

## 12. Settings Page

- Basic info, type, importance, deadline.
- Theory/practice flags (contract exposure in Phase 1).
- Priority overrides, commitment rules, scheduling.
- Lifecycle and controlled purge.
- Project events timeline.

Module flags:

- Closing a module stops new theory/practice scheduling and content;
- Historical data remains read-only;
- Direct URL shows closed state, not 404;
- Server-side enforcement is a later task.

---

## 13. States

| State | Behavior |
|---|---|
| Loading | Skeleton per block; project header skeleton |
| Project missing/forbidden | Project-level error + back to projects |
| Archived | Read-only banner; hide/disable new actions |
| Closed module | Read-only module banner + history; no new entry |
| Empty data | Actionable empty state; no fake numbers |
| Partial API failure | Local error + retry; other blocks remain |
| AI unavailable | Degraded status; manual learning unaffected |
| Request race | Ignore stale project responses |

---

## 14. Reuse and Migration

- Start from existing `ProjectDetailView`, `RoadmapsView`, `ContentsView`, `SessionsView`, `MasteryView`, `ReviewView`, `PracticeView`, `ArtifactsView`, `ReportsView`.
- Do not rebuild same business logic.
- Move page shells first; migrate components incrementally.
- Keep old global routes until Phase 6/7 acceptance.
- Do not delete old pages to simplify migration.

---

## 15. Acceptance

- Shared project header/nav on every project subpage.
- Refreshing/direct-opening deep routes restores the same project.
- Switching projects never reuses stale data.
- Missing/unauthorized projects do not expose data.
- Module flags hide new-entry nav but keep history.
- Overview metrics have real sources and definitions.
- Global Knowledge Library/Today/Review Center still work independently.
- No second data store; no domain/API change in this task.
