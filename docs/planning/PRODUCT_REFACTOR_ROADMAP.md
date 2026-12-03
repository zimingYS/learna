# Product Refactor Roadmap（P0-05）

**Task:** P0-05
**Status:** Execution baseline, waiting for approval
**Target:** v0.2.0
**Inputs:** P0-01 audit, P0-02 IA/workspace, P0-03 workflows, P0-04 ADRs

---

## 1. Execution Rules

1. One task at a time; commit after each task; run relevant checks.
2. No domain/schema/API change before its ADR is approved.
3. Existing global pages/APIs remain until Phase 6/7 acceptance.
4. Project routes carry `projectId`; no default first project.
5. No duplicate data store; no backend module merge.
6. No fake data, placeholder actions, or hidden writes.
7. After each phase: full three-stack CI green before next phase.

Dependency graph:

```text
P0-05
  → P1-00 → P1-01 → P1-02 → P1-03a/b/c/d/e/f/g/h → P1-04 → P1-05
  → Phase 2 (P2-01 → P2-02 → P2-03)
  → Phase 3 (P3-01 → P3-02 → P3-03/P3-04 → P3-05)
  → Phase 4 (P4-01/P4-02 → P4-03 → P4-04/P4-05/P4-06/P4-07)
  → Phase 5 (P5-01 → P5-02 → P5-03/P5-04 → P5-05)
  → Phase 6 (P6-01/P6-02/P6-03 → P6-04 → P6-05 → P6-06)
  → Phase 7 (P7-01 → P7-02 → P7-03 → P7-04)
```

Parallel opportunities:

- P0-04 ADR reviews can run in parallel with Phase 1 (no schema change).
- Phase 2 UI data design can run alongside Phase 1 page shells.
- Phase 3 P3-01 and Phase 4 P4-01/P4-02 design can run in parallel after Phase 1.
- Phase 5 UI reuse can start after Phase 4-03 contract frozen.
- Phase 6 AI Context Schema can be drafted after Phase 4 while Phase 5 is in progress.

---

## 2. Phase 1 — Project Workspace and Routing

**Goal:** Every project subpage keeps projectId and context; global routes remain usable.
**Exit criteria:** P1-05 regression passes; no stale/cross-project data; CI green.

| ID | Task / user value | Files / scope | API / DB | Depends | Acceptance | Tests | Risk / gate |
|---|---|---|---|---|---|---|---|
| P1-00 | Expose project module flags; user sees only configured modules | `backend/src/modules/project/dto.rs` + query, `openapi.yaml`, `frontend/src/api/projects.ts`, tests | `GET /projects/{id}` read-only fields; no Migration | ADR-032 approval | flags in project response; old clients fine | backend project tests + frontend API test | contract change; no write endpoint |
| P1-01 | ProjectWorkspaceLayout; shared header/nav | new layout/components; reuse ProjectDetail/overview cards | no new API | P1-00 | all project pages share header/nav; mobile usable | component tests | no business logic in layout |
| P1-02 | Project context + nested routes | `router/index.ts`, `useProjectContext`, project store/API | reads project; no DB | P1-01 | refresh/deep-link/switch correct; no default project | routing/context/race tests | route loops; stale requests |
| P1-03a | Migrate Planning into project workspace | `RoadmapsView`, planning components, project planning shell | planning APIs; no DB | P1-02 | project planning scoped; old `/roadmaps` compatible | planning page tests | do not change planning rules |
| P1-03b | Migrate Contents workspace | `ContentsView`, content panels, project contents shell | contents/project-contents | P1-02, P1-00 | project content list/link/detach; global knowledge retained | content workspace tests | shared asset edit warning |
| P1-03c | Migrate Execution/Records | `SessionsView`, session/evidence components | sessions/evidence | P1-02 | project sessions filtered; global records retained | execution tests | schedule project filter pending Phase 4 |
| P1-03d | Migrate Mastery | `MasteryView`, mastery components | mastery/project-content | P1-02 | project mastery scoped; global overall retained | mastery tests | no algorithm change |
| P1-03e | Migrate Reviews | `ReviewView`, review tools | reviews filter project_id | P1-02 | project review queue; global review center retained | review tests | no review algorithm rewrite |
| P1-03f | Migrate Practice/Wrong | `PracticeView`, practice components | practice/wrong; project filter gap documented | P1-02 | project practice entry; global practice retained | practice tests | random pool filter Phase 5 |
| P1-03g | Migrate Artifacts | `ArtifactsView`, artifact components | artifacts `project_id` | P1-02 | project artifacts; global all outcomes retained | artifact tests | attachment permissions |
| P1-03h | Migrate Project Analytics | report components | analytics project/content | P1-02 | project analytics scoped; no composite rate | analytics tests | read-only only |
| P1-04 | Global nav + legacy routes | App.vue, router, nav config | no DB | P1-03* | global nav 11 entries; old URLs mapped; return to project | route/redirect tests | no silent first project |
| P1-05 | Phase 1 regression | tests + docs | no DB | P1-04 | 13 scenarios from instruction pack pass | frontend lint/test/build; relevant backend | stale/race/permission |

**No Migration in Phase 1.** No project page rewrites beyond shells/context wiring.

---

## 3. Phase 2 — Project Overview Workspace

**Goal:** Project overview becomes a real workspace with traceable metrics.

**Exit criteria:** all metrics real; links carry projectId; loading/empty/error/archived handled; CI green.

| ID | Task | Files / scope | API / DB | Depends | Acceptance | Tests | Risk |
|---|---|---|---|---|---|---|---|
| P2-01 | Overview data design; decide aggregate vs parallel | report/project docs, optional M11 query | optional `GET /analytics/projects/{id}/overview`; read-only | Phase 1 | metric definitions; no fake data; owner check | query/integration tests | N+1/duplication; no write |
| P2-02 | Overview UI (header/goal/stage/today/status/recent/AI) | project overview view + components | existing APIs (or P2-01) | P2-01 | five independent metric groups; all links projectId | component/integration | file bloat; split components |
| P2-03 | Overview actions | quick action components | existing APIs | P2-02 | every button real; refresh strategy; errors preserve input | action tests | duplicate business logic |

No schema change required unless P2-01 aggregate endpoint is approved (read-only API only).

---

## 4. Phase 3 — Planning and Content

**Goal:** Goals → content → tasks traceable; project content is independent.

**Exit criteria:** content reuse/detach; TaskContent same-project; global/project knowledge consistent; CI green.

| ID | Task | Files / scope | API / DB | Depends | Acceptance | Tests | Risk / gate |
|---|---|---|---|---|---|---|---|
| P3-01 | TaskContent design and ADR review | ADR-033, design record | none | P0-04 | cardinality/constraints/API/migration approved | design review | over-modeling |
| P3-02 | TaskContent backend | new Migration, task/content modules, OpenAPI | new table + endpoints | P3-01 approval | same-project; duplicate/cross-user rejected; detach/delete safe | backend integration | Migration gate |
| P3-03 | Project Contents page | project content view + content components | project-contents/learning-contents | P1-03b, P3-02 | add/create/edit/detach; shared warning; linked tasks | frontend tests | asset vs project context confusion |
| P3-04 | Planning page task-content | task panel/detail | TaskContent | P3-02/03 | task↔content navigation; no forced stage | frontend tests | UI duplication |
| P3-05 | Global/project knowledge consistency | knowledge view, project content view | same APIs | P3-03 | same asset; project state independent; permissions | cross-entry tests | duplicate copies |

Migration: only P3-02 (new table). ADR: P3-01 required.

---

## 5. Phase 4 — Plan and Actual Learning

**Goal:** Project schedule and global Today use one ScheduledActivity dataset; plan and fact separated.

**Exit criteria:** project filter stable; plan→session explicit; no fake sessions; CI green.

| ID | Task | Files / scope | API / DB | Depends | Acceptance | Tests | Risk / gate |
|---|---|---|---|---|---|---|---|
| P4-01 | Schedule project context design/ADR | ADR-034 | none | P0-04 | project_id/consistency/backfill decision | review | nullable ambiguity |
| P4-02 | Plan-session linkage design/ADR | ADR-035 | none | P0-04 | cardinality/completion/link API decision | review | multi-to-multi complexity |
| P4-03 | Backend schedule/link implementation | Migration, schedule/session modules, OpenAPI | project_id + link table | P4-01/02 approval | consistency; owner; no auto completion | backend integration | Migration gate; backfill |
| P4-04 | Project schedule + global Today | execution/today views + schedule components | schedule APIs | P4-03 | same data; project filter; free learning; target/conflict | frontend/integration | duplicate schedule |
| P4-05 | Create schedule from task/content/review | task/content/review components | scheduled-activity create | P4-04 | prefill; no cross-project binding; duplicate review guard | action tests | wrong context |
| P4-06 | Start learning from entries | session/timer components | session create | P4-05 | context prefill; one primary project; timer recovery | frontend tests | duplicate timers |
| P4-07 | Complete session / link plan | session form + plan | session links/evidence | P4-06 | plan status explicit; no fake completion | backend/frontend integration | plan/fact mixing |

Migration: P4-03 only (project_id + link table). ADRs: P4-01/P4-02 required.

---

## 6. Phase 5 — Mastery, Review, Practice, Outcomes

**Goal:** Learning evidence feeds mastery; mastery affects project review; practice/wrong/artifacts integrated.

**Exit criteria:** project/global independence; traceable evidence; no auto level-up; CI green.

| ID | Task | Files / scope | API / DB | Depends | Acceptance | Tests | Risk |
|---|---|---|---|---|---|---|---|
| P5-01 | Evidence→mastery integration | mastery/session components; M06 service if needed | mastery APIs | Phase 4 | evidence trace; self/system/AI separate; confirm only | backend/frontend | algorithm invention (blocked) |
| P5-02 | Project review integration | project mastery/review pages | reviews filter/share | P5-01 | project queue; global aggregation; no cross sync | integration | review algorithm rewrite |
| P5-03 | Project practice/wrong | practice components; question filter | practice/wrong; project filter | Phase 4 | project pool; wrong independent; no duplicate | backend/frontend | question has no project_id |
| P5-04 | Project artifacts | artifact components | artifacts project filter | Phase 4 | task/content/skill links; permissions | integration | upload permissions |
| P5-05 | Feedback loop acceptance | tests/docs | none | P5-01..04 | 21 steps from instruction pack | E2E/integration | scope creep |

No Migration unless P5-03/05 requires a question-review link; that would need a separate ADR.

---

## 7. Phase 6 — Global Views and Project AI

**Goal:** Global Today/knowledge/records/reviews/analytics; project-aware AI and proposals.

**Exit criteria:** global/project consistency; AI context scoped; proposal revalidation; CI green.

| ID | Task | Files / scope | API / DB | Depends | Acceptance | Tests | Risk |
|---|---|---|---|---|---|---|---|
| P6-01 | Global Today aggregation | Today view | schedule/goals/suggestions | Phase 4 | project labels; target vs actual; no duplicate | integration | duplicate global schedule |
| P6-02 | Global Knowledge/Records/Review | global views | existing APIs | Phase 3/5 | same facts; filters; project entry | integration | client-side all-data loading |
| P6-03 | Project/global analytics | report views | M11 | Phase 1-5 | metric dictionary; no fake data | analytics tests | metric drift |
| P6-04 | AI context schema | AI task/context | no business write; design approval | Phase 4 | scope project/global; owner; minimal context | review/contract tests | data leakage |
| P6-05 | Project AI workflows | AI service/backend | `/ai/*` | P6-04 | schema/prompt version/Proposal; no direct write | AI tests | architecture duplication |
| P6-06 | Proposal integration | proposal view/service | `/proposals` | P6-05 | project filter; diff; revalidate; atomic apply | backend/frontend | stale proposal |

No Migration unless AI Task persistence is approved; currently no `ai_tasks` table.

---

## 8. Phase 7 — Acceptance and Legacy Cleanup

| ID | Task | Files / scope | API / DB | Depends | Acceptance | Tests | Risk |
|---|---|---|---|---|---|---|---|
| P7-01 | E2E three project types | tests/docs | real PostgreSQL | Phase 1-6 | 3 project journeys; permissions; history | full E2E | flaky env |
| P7-02 | Performance/security/integrity review | code/docs | none | Phase 1-6 | no N+1/leak/duplicate time; fixes tested | audits/tests | scope creep |
| P7-03 | Docs/legacy cleanup | docs/routes/components | no Data deletion | P7-01/02 | no dead routes/components; docs updated | lint/test/build | premature deletion |
| P7-04 | Final acceptance report | `docs/audit/PRODUCT_REFACTOR_FINAL_ACCEPTANCE.md` | none | P7-03 | 20 goals assessed truthfully | full check/test | false claims |

---

## 9. Release Gate

- All phase exit criteria met.
- `bash scripts/check/check.sh`, `bash scripts/test/test.sh` and CI green.
- No cross-user leakage; no duplicate duration; plan/fact separation verified.
- Old routes compatible; documentation updated.
- Version bumped to `0.2.0`, release notes prepared.
- Any unfinished item reported as unfinished, not passed.

---

## 10. Approval Gates

Before code:

- ADR-032 approved → P1-00.
- ADR-033 approved → P3-02.
- ADR-034 and ADR-035 approved → P4-03.
- Any new AI Task persistence/context schema → P6-04.
- Any new Migration → explicit review.

This roadmap does not implement Phase 1.
