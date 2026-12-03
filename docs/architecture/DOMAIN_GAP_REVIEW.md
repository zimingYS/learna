# Domain Gap Review（P0-04）

**Task:** P0-04
**Status:** Design review, no schema/code change
**Inputs:** real migrations, ERD, workflow design, current services
**ADR drafts:** ADR-033 (TaskContent), ADR-034 (schedule project context), ADR-035 (schedule-session linkage)

---

## 1. LearningTask ↔ ProjectContent

**Current:** `learning_tasks` has project/stage/milestone; `project_contents` has project/content; no direct relation.
**Can current design satisfy flow 5?** No. Tasks cannot declare expected project content; users must infer from title or session links.
**Gap:** planning → content traceability.
**Candidate:** TaskContent many-to-many (`task_id`, `project_content_id`, `relation_type`, `sequence_no`).
**Cardinality:** task N:M ProjectContent; unique pair; same project required.
**Migration risk:** low; new table; no historical backfill required; existing tasks may have zero content.
**API impact:** add task-content list/add/remove; update OpenAPI.
**History:** relations are planning intent, not facts; cascade on task/project-content delete.
**Recommendation:** ADR-033, Phase 3, after approval.

## 2. ScheduledActivity Project Context

**Current:** `scheduled_activities` has task_id/review_item_id/content_id, no project_id; daily goal is user+date.
**Satisfies project schedule?** Partially: task/review can derive project; content-only can be shared by multiple projects; free learning has none.
**Gap:** stable project filtering and display.
**Candidates:**
- A. nullable `project_id` with consistency checks (recommended);
- B. derive only (insufficient for content-only);
- C. separate project activity table (rejected: duplicates data).
**Migration risk:** nullable column, no forced backfill; backfill only task/review-provable rows.
**API impact:** create/update/query project_id; ownership/consistency validation.
**History:** old rows remain null; display as unassigned; do not guess.
**Recommendation:** ADR-034, Phase 4, after approval.

## 3. ScheduledActivity ↔ LearningSession

**Current:** no link; `task_sessions` links tasks, `session_contents` links content, `review_records.learning_session_id` links review records.
**Satisfies flow 6/9?** No explicit plan→fact trace; users can only infer by task/content.
**Gap:** no way to answer which session completed which plan.
**Candidates:**
- A. FK `learning_sessions.scheduled_activity_id` (one-to-one; insufficient if a plan is split or one session covers many plans);
- B. link table `scheduled_activity_sessions` (recommended);
- C. rely on task/content (rejected: ambiguous).
**Cardinality:** plan 1:N sessions; session 1:N plans.
**Migration risk:** new table; no backfill (do not guess historical links).
**API impact:** link/unlink/list links; session filters by plan.
**History:** plan deletion removes link, keeps session; session soft delete leaves link or policy defined.
**Recommendation:** ADR-035, Phase 4, after approval.

## 4. Plan Split Across Multiple Sessions

Allowed. A plan may have multiple linked sessions; plan completion remains explicit user action. No automatic completion from session count.

## 5. One Session Covers Multiple Plans

Allowed by link table. Session primary project still decides duration; linked plans may belong to different projects only if the session has valid related projects; default is same project.

## 6. Task/Content/ReviewItem/ScheduledActivity Consistency

Rules:

- task.project_id = activity.project_id when both present and project_id is set;
- review_item.project_content.project_id = activity.project_id;
- content-only: content must be linked to activity.project_id if project_id is set;
- free learning: project_id optional;
- all referenced entities must belong to the current user;
- cross-project links rejected, not silently normalized.

Current backend validates ownership on create/update, but no project consistency because fields are absent.

## 7. Time Attribution

- `learning_sessions.primary_project_id` is the only project that counts duration;
- `session_projects` related projects do not duplicate minutes;
- M11 queries use primary project;
- project analytics must not sum related sessions twice;
- plan actual minutes are derived from sessions, not stored as a second fact.

## 8. Archived Project

- project archive stops new writes but keeps history;
- sessions/reviews/artifacts/content references remain readable;
- project filters still work;
- direct child routes render read-only state;
- no deletion of history on archive;
- purge remains controlled and audited.

Existing migration semantics support most of this; UI must not hide history when project archived.

## 9. Content Delete/Archive vs ProjectContent

Current FK: ProjectContent.content_id → LearningContent CASCADE; purge preconditions check references.
Rules:

- detaching a project link must not delete the asset;
- deleting an asset affects all project contexts (CASCADE); require reference warning and confirmation;
- archiving content should hide new use but keep project history; current content status supports archive;
- project page must distinguish “detach” from “archive/delete asset”.

## 10. Closed Project Modules

- `theory_enabled` / `practice_enabled` only stop new arrangements/content;
- history remains readable;
- no cascading deletion of sessions, content, mastery, reviews, artifacts;
- server-side enforcement is a later approved task;
- direct URL shows closed state, not 404.

## 11. Progress Metrics

Do not define one composite completion rate. Separate:

- planning: tasks/stages counts;
- content: ProjectContent status counts;
- mastery: recognized vs target;
- time: primary project minutes;
- outcomes: artifacts count.

A composite rate, if ever needed, requires a dedicated ADR with formula and data sources.

---

## 12. Other Gaps Found

- `theory_enabled` / `practice_enabled` are not in `ProjectItem` DTO/OpenAPI (Phase 1 contract).
- AI Task is not persisted as a standalone table; `change_proposals` has no ai_task_id/model/prompt fields. Project-aware AI needs a decision on task persistence/traceability (not required for Phase 1).
- Project-scoped random practice ignores project_id; questions have no project_id (Phase 5).
- ReviewItem has no question_id; wrong-question→review link needs Phase 5 design.
- Project overview aggregation currently requires several APIs; optional M11 aggregate endpoint.
- Global/project schedule uses same table but no project filter until ADR-034.

## 13. Approval Status

All three ADRs are **Proposed**, not approved:

- ADR-033 — TaskContent;
- ADR-034 — ScheduledActivity project context;
- ADR-035 — ScheduledActivity ↔ LearningSession linkage.

No Migration or API change may be implemented from this review alone.
