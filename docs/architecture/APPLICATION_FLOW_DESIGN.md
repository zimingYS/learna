# Application Flow Design

**Task:** P0-03
**Status:** Architecture design for review
**Scope:** Frontend composition, backend boundaries, project context, read/write flows, contract strategy

---

## 1. Principles

1. Backend modules M02-M12 remain separate; no module merge.
2. Frontend composes views through existing APIs; it does not duplicate statistics SQL or create a second state store.
3. `projectId` from the route is the only project-context source; Pinia caches are not authoritative.
4. Writes go through domain APIs; cross-module workflows are orchestrated at the service/API boundary, not by frontend data mutation.
5. AI outputs are proposals/drafts until confirmed.
6. M11 owns read-only aggregation; project pages reuse it.
7. Migration is incremental; old routes/pages remain until Phase 6/7 acceptance.

---

## 2. Frontend Layers

```text
Router
  → AppLayout (global sidebar/topbar)
  → ProjectWorkspaceLayout (project header/nav)
  → Page View
  → Domain Components
  → API Client
  → Pinia stores (cache only)
```

Target structure (Phase 1, reuse existing components first):

```text
frontend/src/layouts/ProjectWorkspaceLayout.vue
frontend/src/components/navigation/ProjectNavigation.vue
frontend/src/components/projects/ProjectHeader.vue
frontend/src/components/projects/ProjectBreadcrumb.vue
frontend/src/composables/useProjectContext.ts
frontend/src/views/projects/*.vue
frontend/src/views/global/*.vue
```

Do not rebuild existing `ProjectsView`, `ContentsView`, `RoadmapsView`, `PlansView`, `SessionsView`, `MasteryView`, `ReviewView`, `PracticeView`, `ArtifactsView`, `ReportsView` business logic.

---

## 3. Route Architecture

```text
/login
/dashboard
/projects
/projects/:projectId
/projects/:projectId/planning
/projects/:projectId/contents
/projects/:projectId/execution
/projects/:projectId/mastery
/projects/:projectId/reviews
/projects/:projectId/practice
/projects/:projectId/artifacts
/projects/:projectId/analytics
/projects/:projectId/settings
/today
/reviews
/knowledge
/sessions
/reports
/overall-mastery
/life
/ai
/proposals
/questions
/question-sets
/practice
/artifacts
/settings
```

- Project layout reads route param, fetches project, validates ownership.
- Child pages call `useProjectContext()`.
- No default “first active project”.
- Old routes redirect with query preservation.

---

## 4. Project Context Flow

```text
URL projectId
  → Route guard / layout
  → GET /projects/{id}
  → owner check (server)
  → project + flags + loading/error
  → ProjectNavigation (flags)
  → Child page uses project.id
```

Race handling:

- Each project context has a request generation token;
- A response for an old projectId is discarded;
- Child pages reload on route projectId change;
- No global `currentProjectId` that outlives the route.

---

## 5. Read Composition

### Project overview

Preferred initial implementation (no new contract):

```text
Promise.allSettled([
  GET /projects/{id},
  GET /analytics/projects/{id},
  GET /analytics/contents?project_id,
  GET /learning-sessions?primary_project_id,
  GET /reviews?project_id,
  GET /artifacts?project_id
])
```

- Local loading/error per block;
- Metrics computed by shared rule functions;
- Do not fetch all projects then filter client-side.

Optional later aggregate:

```text
GET /analytics/projects/{id}/overview
```

Requirements: read-only snapshot, owner check, no writes, OpenAPI update.

### Project-specific lists

- `project-contents?project_id`
- `learning-sessions?primary_project_id`
- `reviews?project_id`
- `artifacts?project_id`
- `question-sets?project_id` (existing project field)
- `wrong-questions?project_id`
- Scheduled activities: project filter pending ADR-035.

Global pages use the same APIs without project filter, scoped to owner.

---

## 6. Write Flows

No frontend “pseudo transaction”. Examples:

| Flow | API sequence | Atomicity |
|---|---|---|
| Create content and link project | POST content + POST project-content | each API; recovery on second failure |
| Task → plan | POST scheduled-activity | backend transaction |
| Plan → session | POST session + PUT links | backend transaction |
| Evidence → mastery | POST evidence + POST assessment | separate domain steps |
| AI → proposal | AI request → proposal | no business write until accept |
| Accept proposal | POST accept | backend revalidates + applies |

If a composite write is needed, add a backend endpoint/service transaction; do not hide it in frontend.

---

## 7. Backend Boundaries

| Area | Owner |
|---|---|
| Project lifecycle/config | M02 |
| Content asset/project context | M03 |
| Goals/routes/tasks/schedule | M04 |
| Learning facts/evidence | M05 |
| Mastery | M06 |
| Review | M07 |
| Question/practice | M08 |
| Artifacts | M09 |
| Life | M10 |
| Read-only analytics | M11 |
| AI analysis/proposal | M12 |

Rules:

- No cross-module Repository imports.
- Read aggregation in M11, not project module.
- AI service never queries business DB.
- Ownership checks in SQL/服务层.
- Project-related endpoints derive/check project ownership.

---

## 8. Contract Changes (gated)

| Change | Phase | Gate |
|---|---|---|
| ProjectItem theory/practice flags | 1 | ADR-032 approval |
| Project overview aggregate | 2 | optional design review |
| TaskContent | 3 | ADR-033 approval |
| ScheduledActivity project_id | 4 | ADR-035 approval |
| Plan-session link | 4 | ADR-036 approval |
| Practice project filter | 5 | contract review |
| AI context scope/proposal filter | 6 | design review |

No schema/API change is made during P0-03.

---

## 9. Permissions

- All queries/writes include owner checks.
- Project child resources verify both owner and project.
- Global lists never return other users’ data.
- AI context only includes authorized project data.
- Proposal application re-authorizes and revalidates.
- Artifacts/attachments verify project/owner.

---

## 10. Failure and Degradation

- Project missing/forbidden: project error page; no fallback.
- Partial overview failure: block-level error/retry.
- AI unavailable: manual learning continues; AI cards show status.
- Plan/session failure: preserve input; no success message.
- Optimistic UI is not used for business facts.
- Request race: discard stale project responses.

---

## 11. Performance

- Avoid N+1: batch/JOIN for project content/task links/review names.
- Paginate lists; avoid full-table loads for aggregation.
- Add indexes when new project filters are introduced.
- Overview may use one aggregate endpoint if parallel requests become excessive.
- Cache only non-sensitive UI state; business facts are always refetched/validated.

---

## 12. Migration/Rollout

1. Phase 1: add layout/routes while old pages still work.
2. Phase 2-5: migrate pages and add gated schema changes.
3. Phase 6: switch global nav.
4. Phase 7: E2E/security/performance/final cleanup.
5. Old routes remain one release cycle; removal only after verification.

---

## 13. Tests

- Route/context unit and integration tests;
- Project flags and permission tests;
- Page composition tests for loading/empty/error;
- Backend integration for new relations/migrations;
- Race/refresh/deep-link tests;
- End-to-end three project types;
- CI gate: backend/frontend/AI.

---

## 14. Open Decisions

- Editable project flags in Phase 1 vs read-only.
- Overview aggregate endpoint vs parallel composition.
- TaskContent relation_type.
- Schedule project context nullable/backfill.
- Plan-session cardinality and completion semantics.
- Project practice pool filter.
- Error/retry/toast consistency from v0.1 debt.
