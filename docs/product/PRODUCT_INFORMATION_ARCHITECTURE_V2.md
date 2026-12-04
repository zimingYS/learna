# Product Information Architecture V2

**Task:** P0-02
**Status:** Superseded by `PRODUCT_BASELINE_V2.md` (2026-12-04); retained as historical reference
**Date:** 2026-12-02
**Direction:** Project-Centered Learning Workspace
**Implementation:** Rebuild frontend partial; see `PRODUCT_BASELINE_V2.md` §4/§8

> **2026-12-04 修订：** 全局信息架构、AI 与 Todo 均以 `PRODUCT_BASELINE_V2.md` 为准；本文 §3 的入口划分仅作历史参考。

---

## 1. Confirmed Decisions

The following are fixed and must not be re-opened:

1. Project workspace = project detail + internal secondary navigation.
2. Learning content = hybrid: global knowledge library + project-linked content with independent project learning state.
3. Plan/execution = hybrid: project tasks and project schedule inside the project; a global Today view schedules all projects.
4. Global functions = both: cross-project overview remains, while each project has complete internal management.

---

## 2. Two-Layer Model

```text
Learna
├── Global layer (cross-project)
│   ├── Home
│   ├── My Projects
│   ├── Today Plan
│   ├── Review Center
│   ├── Knowledge Library
│   ├── Learning Records
│   ├── Analytics
│   ├── Life Records
│   ├── AI Assistant
│   ├── Proposal Center
│   └── Settings
│
└── Project Workspace (single project)
    ├── Overview
    ├── Planning
    ├── Learning Contents
    ├── Learning Execution
    ├── Mastery & Reviews
    ├── Practice & Outcomes
    ├── Project Analytics
    └── Project Settings
```

Global and project views use the same business facts. No duplicated project/schedule/content state.

---

## 3. Global Layer

### 3.1 Home

- Purpose: cross-project status at a glance and a starting point for today.
- Information: total/this-week learning, active projects, overall mastery, project completion counts, today's tasks, recent activity, AI entry.
- Actions: enter a project, open Today, open Review Center, open Analytics.
- Scope: all owned projects; personal overall mastery.
- Modules/APIs: M02, M05, M06, M11; `/analytics/dashboard`, `/projects`, `/learning-sessions`, `/daily-goals`, `/scheduled-activities`, `/overall-mastery`.
- States: partial data (single request failure only hides that block); empty projects; no sessions; AI unavailable.
- Navigation: project cards link to project routes; no project filtering inherited.
- Project flags: only reflected as project-level summaries.

### 3.2 My Projects

- Purpose: create, browse, manage, archive projects.
- Information: name, type, status, importance, deadline, module flags, recent activity.
- Actions: create/edit, activate/pause/resume/complete/reopen, archive, controlled purge.
- Scope: all owned projects, including archived when requested.
- Modules/APIs: M02; `/projects` + lifecycle endpoints.
- States: empty, filtered empty, archived-only, loading, error.
- Navigation: project card → `/projects/:projectId`.
- Flags: shown on cards and detail; hiding modules does not remove historical projects.

### 3.3 Today Plan

- Purpose: one day's execution across all projects.
- Information: all projects' activities, free learning, daily goal, actual minutes, conflicts, overload, unscheduled tasks; lightweight todos (independent of project tasks, `project_id` optional).
- Actions: create/edit/cancel/skip/reschedule activity; start learning; update daily goal; quick-add todo, toggle complete, filter today/overdue/all.
- Scope: current user + selected date; all projects.
- Modules/APIs: M04; `/daily-goals`, `/scheduled-activities`, `/scheduling/suggestions`, `/scheduling/priorities`; M13; `/todos`.
- States: no goal (real empty), no activities, overload, cross-project conflict, no todos, overdue todos.
- Navigation: activity with project → project execution; free activity → global record; todo stays within Today Plan (no new global nav entry).
- Flags: archived projects are read-only; closed modules show history but no new theory/practice schedules. Todo completion never changes project task status or progress, and completion must write `completed_at` rather than delete the record.

### 3.4 Review Center

- Purpose: aggregate all due/overdue reviews.
- Information: due today, overdue, upcoming, project grouping, personal content reviews, priority.
- Actions: submit review, pause/resume/archive, reschedule, policy, explicit share.
- Scope: all owned review items; project filter optional.
- Modules/APIs: M07; `/reviews` with `project_id`, records, policies, shares.
- States: empty, no due items, project archived, review item disabled.
- Navigation: project review → `/projects/:projectId/mastery` (review tab).
- Flags: closed theory module retains historical review items read-only.

### 3.5 Knowledge Library

- Purpose: manage reusable learning assets.
- Information: content tree/list, type, tags, relations, referenced projects, body.
- Actions: content CRUD, tags, relations, open project contexts; question bank and question-set secondary entries.
- Scope: all owned LearningContent; project references according to permissions.
- Modules/APIs: M03; `/learning-contents`, `/content-tags`, relations, `/project-contents`; M08 question APIs as secondary.
- States: empty, orphan content, archived content, content referenced by multiple projects.
- Navigation: content → project content context; secondary → `/questions`, `/question-sets`.
- Flags: none at global level; project flags apply when opening a project context.

### 3.6 Learning Records

- Purpose: query all real learning sessions.
- Information: primary project, related projects, tasks, contents, duration, evidence, summary.
- Actions: create (manual/timer), edit, delete, open project, add evidence.
- Scope: all owned sessions; optional project/type/date filters.
- Modules/APIs: M05; `/learning-sessions`, `/evidence`.
- States: no sessions, no project, deleted session, evidence missing.
- Navigation: session primary project → project execution.
- Flags: historical sessions remain readable after module/project archive.

### 3.7 Analytics

- Purpose: personal learning analysis and project comparison.
- Information: time allocation, trends (day/week/month), mastery distribution, review load, plan vs actual, project comparison, optional authorized life analysis.
- Actions: range/granularity/project filters, export when available.
- Scope: all owned data; read-only.
- Modules/APIs: M11; `/analytics/*`.
- States: insufficient data, empty range, project deleted (excluded).
- Navigation: drilldown to project analytics with project id.
- Flags: closed modules contribute only historical facts; no fabricated metrics.

### 3.8 Life Records

- Purpose: personal sleep/exercise/meal/body data.
- Information: records, import, consent, statistics.
- Actions: CRUD/import/consent.
- Scope: user only; not project-owned.
- Modules/APIs: M10; `/life-records`, `/life-consents`, `/analytics/life`.
- States: no consent, no records, import error.
- Navigation: independent; no project route required.

### 3.9 AI Assistant

- Purpose: cross-project conversation assistant + analysis/suggestions; conversation is separate from Proposal Center.
- Information: AI status, conversation history, analysis types, periods, project context (optional), reports.
- Actions: start/delete conversation, send message, request analysis, generate roadmap/tasks/proposals; open Proposal Center.
- Scope: authorized user/project contexts; project mode requires projectId.
- Modules/APIs: M12; `/ai/conversations` (+ messages), `/ai/status`, `/ai/analysis`, `/ai/roadmaps/generate`, `/ai/questions/generate`, `/ai/plans/propose`.
- States: unconfigured, offline, timeout, invalid output, empty conversation, no proposals.
- Navigation: global nav `/assistant`; project entry opens `/assistant?project_id=ID`; proposals → `/ai-drafts`.
- Flags: M12-B conversation never writes business data directly; M12-C allows read-only tools (all owner-scoped, SELECT-only); no project data leaks across projects; AI unavailable must not block manual work.

### 3.10 Proposal Center

- Purpose: review AI-generated changes before they become facts.
- Information: proposal type, target, diff, reason, status, timestamps.
- Actions: accept, reject; project-scoped filter; expired/conflict handling.
- Scope: all owned proposals; optional project context.
- Modules/APIs: M12/M04; `/proposals`, accept/reject.
- States: pending, accepted, rejected, expired, applied; target changed.
- Navigation: proposal target → project/plan/content.
- Flags: proposal cannot bypass module flags or permissions.

### 3.11 Settings

- Purpose: account, security, data rights and system settings.
- Information: profile, password, export, delete account.
- Actions: update, change password, export JSON, delete account.
- Scope: current user.
- Modules/APIs: M01; `/users/me` series.
- States: expired token, password error, export in progress, delete confirmation.
- Navigation: independent.

---

## 4. Project Workspace

### 4.1 Project Overview

- Purpose: know current state and next action within the project.
- Information: project header, five independent metrics, current stage, today's project work, recent activity, next-step AI suggestion.
- Actions: open planning/content/execution/mastery/practice/analytics; quick actions with real behavior.
- Scope: exactly one projectId, owner checked.
- Modules/APIs: M02/M04/M05/M06/M07/M09/M11; project + analytics + filtered lists.
- States: project missing/forbidden/archived; no route/content/task/session; module disabled; AI unavailable.
- Navigation: all child links carry projectId.
- Flags: theory/practice metrics show history with "closed" note.

### 4.2 Planning

- Purpose: manage goals, routes, stages, milestones, tasks and dependencies within the project.
- Information: goals, roadmap versions, stages, milestones, tasks, dependencies, linked project content (Phase 3).
- Actions: CRUD, roadmap confirm, stage start/complete/skip/reactivate, task status/priority, task→today, task→start learning.
- Scope: current project only.
- Modules/APIs: M04; `/projects/{id}/goals|roadmaps|stages|milestones|tasks|dependencies`; TaskContent after ADR-033.
- States: no goals/roadmap/stages; draft project (planning restricted by current rule); archived project read-only.
- Navigation: linked content → project contents; task → execution.
- Flags: planning available for both theory/practice; task content applicability depends on project task, not a global flag.

### 4.3 Learning Contents

- Purpose: the project's knowledge/skill scope and its independent learning requirements.
- Information: project content list, target mastery, current status, priority, review state, linked tasks, asset details.
- Actions: add from global library, create new asset + link, edit project context, detach, open global asset.
- Scope: current project's ProjectContent; LearningContent is shared.
- Modules/APIs: M03; `/project-contents?project_id`, `/learning-contents`, relations/tags; TaskContent after ADR-033.
- States: no content; content orphan; content referenced by other projects; closed theory module read-only.
- Navigation: content detail → global library; task links → planning.
- Flags: theory flag controls new theory content/scheduling; history remains visible.

### 4.4 Learning Execution

- Purpose: plan and record actual learning in the project.
- Information: project schedule, today's tasks, due reviews, unscheduled tasks, sessions, actual vs planned minutes.
- Actions: schedule task/content/review, edit/reschedule/cancel, start timer, create session, add evidence, link task/content.
- Scope: current project for project view; global Today uses same ScheduledActivity data.
- Modules/APIs: M04/M05; `/scheduled-activities`, `/learning-sessions`, `/evidence`; Phase 4 project/link fields.
- States: no schedule, no session, project archived, closed practice module read-only.
- Navigation: task/content/review source links; session → global records.
- Flags: practice flag controls new practice scheduling; history remains.

### 4.5 Mastery & Reviews

- Purpose: evaluate project content and manage project review scheduling.
- Information: project content mastery rows, self/system/AI assessments, recognized level, history, due reviews.
- Actions: self-assess, request system/AI, confirm/reject, submit review feedback, pause/resume/archive, reschedule, policy, share.
- Scope: current project's ProjectContent and ReviewItem; no cross-project sync.
- Modules/APIs: M06/M07; `/mastery-assessments`, `/project-contents`, `/reviews?project_id`.
- States: not started, no evidence, closed module read-only, review empty.
- Navigation: content → project contents; review → global Review Center.
- Flags: theory flag controls new theory assessments/reviews; historical data readable.

### 4.6 Practice & Outcomes

- Purpose: practice and accumulate evidence/outcomes for the project.
- Information: project question sets, practice sessions, wrong questions, artifacts, attachments, linked contents/skills.
- Actions: practice, self-grade, add wrong question to review, create artifact, link content, upload/download/delete attachment.
- Scope: current project; global question bank remains a shared asset.
- Modules/APIs: M08/M09; `/question-sets?project_id`, `/practice-sessions`, `/wrong-questions?project_id`, `/artifacts?project_id`.
- States: no questions/sets, no practice, no artifacts, unsupported mime, upload limit.
- Navigation: question → global bank if needed; artifact → project analytics.
- Flags: practice flag controls new practice/artifacts; history readable.

### 4.7 Project Analytics

- Purpose: read-only project performance and trend review.
- Information: time, tasks, stages, content status, mastery distribution, review load, practice/wrong-question trends, artifacts, daily trend.
- Actions: range/granularity filters; drilldown to project pages.
- Scope: current project only; read-only.
- Modules/APIs: M11; `/analytics/projects/{id}`, `/analytics/contents?project_id`; `/analytics/reviews` filtered client-side only when necessary.
- States: insufficient data, empty range, archived project still readable.
- Navigation: metric → corresponding project page.
- Flags: historical metrics remain; module-closed data labeled.

### 4.8 Project Settings

- Purpose: manage project configuration and lifecycle.
- Information: basic info, type, importance, deadline, module flags, priority override, commitment rules, scheduling, events.
- Actions: edit, activate/pause/resume/complete/reopen/archive, controlled purge.
- Scope: current project; owner only.
- Modules/APIs: M02; `/projects/{id}`, lifecycle, priority/commitment/events.
- States: draft/active/paused/completed/archived/deleting; validation errors.
- Navigation: danger actions stay in settings.
- Flags: toggling closes new module usage; does not delete history.

---

## 5. Global vs Project Data

| Data | Owner | Global view | Project view |
|---|---|---|---|
| LearningProject | user | My Projects | header |
| Goals/roadmaps/stages/milestones/tasks | project | summaries only | full management |
| LearningContent | user | Knowledge Library | asset detail + create |
| ProjectContent | project | references | target/status/priority |
| ScheduledActivity | user (+ optional project) | Today | project schedule filter |
| LearningSession | user (primary project) | Learning Records | execution filter |
| MasteryAssessment | project content | overall/analytics summary | full evaluation |
| ReviewItem | project/personal | Review Center | project review filter |
| Question/QuestionSet | user (+ optional project) | Knowledge Library | project practice |
| Artifact | project/user | all outcomes | project outcomes |
| LifeRecord | user | Life Records | not project-owned |
| Proposal | user/project context | Proposal Center | project filter |

Rules:

- Global views never inherit the last project filter.
- Project views always add `projectId`.
- No separate global/project copies.
- All API access is owner-scoped.

---

## 6. Project Overview Metrics

| Metric | Data source | Scope | Formula / display |
|---|---|---|---|
| Planning progress | M04 tasks + M11 stage stats | current project | tasks completed/(total-cancelled); stages completed/(total-skipped), shown separately |
| Content progress | ProjectContent | current project | counts by current_status; achieved/total |
| Mastery | MasteryAssessment + ProjectContent | current project | recognized level distribution; target vs recognized gaps |
| Time investment | M11 project summary + sessions | current project primary | total minutes, session count, active days |
| Practice outcomes | Artifacts | current project | count, recent updates, attachment count |
| Today work | ScheduledActivity/Task/ReviewItem | current project | today's planned items, due tasks/reviews |
| Recent activity | LearningSession | current project primary | latest N sessions |

No composite "project completion rate" is defined in v0.2.

---

## 7. Project Types and Module Presentation

`theory_enabled` / `practice_enabled` are the source of truth; `project_type` only provides defaults.

| Type | Default theory | Default practice | Presentation |
|---|---|---|---|
| Theory-focused (e.g., exam) | true | true | contents, theory practice, mastery/review prominent |
| Practice-focused (e.g., Rust project) | true (optional) | true | execution, practice/outcomes prominent |
| Mixed | true | true | all modules |
| Lightweight challenge | false | true | tasks/execution/outcomes; theory content hidden by default |

- Hiding a module hides new-entry navigation; historical data remains accessible read-only.
- Direct links to a closed module show "module closed (history only)", not 404.
- Backend enforcement of "no new data" is a later Phase 3/4 task after approval.

---

## 8. TBD

- Whether Phase 1 exposes an editable module-toggle endpoint or only read-only flags.
- Whether project overview uses a new M11 aggregate endpoint or front-end parallel composition.
- TaskContent, ScheduledActivity.project_id and plan-session link are pending ADR approval (P0-04).
- Exact relation_type enum for TaskContent.
- Whether project practice random mode is filtered by project content in Phase 5.
- Old-route compatibility duration.

---

## 9. Non-goals

- No page merging into one giant page.
- No deletion of global pages/APIs.
- No backend module merge.
- No duplicated data stores.
- No fabricated metrics or placeholder actions.
- No domain/database changes in P0-02.
