# Product Refactor Backlog（P0-05）

**Task:** P0-05
**Status:** Baseline, not started
**Target:** v0.2.0

---

## 1. Status Legend

- **DONE** — completed and committed
- **READY** — can start after dependencies
- **BLOCKED** — waiting for ADR/decision
- **NOT STARTED** — planned

## 2. Phase 0

| ID | Deliverable | Status | Commit |
|---|---|---|---|
| P0-01 | `docs/audit/PRODUCT_REFACTOR_REPOSITORY_AUDIT.md` | DONE | `91f8efe` |
| P0-02 | `docs/product/PRODUCT_INFORMATION_ARCHITECTURE_V2.md`, `PROJECT_WORKSPACE_DESIGN.md` | DONE | latest |
| P0-03 | `docs/product/USER_WORKFLOW_DESIGN.md`, `docs/architecture/APPLICATION_FLOW_DESIGN.md` | DONE | latest |
| P0-04 | Domain gap review + ADR-033/034/035 drafts | DONE | latest |
| P0-05 | Roadmap + backlog | DONE | this commit |

## 3. Ordered Backlog

| ID | Task | Phase | Priority | Depends | Parallel group | API/DB | ADR/Migration | Status |
|---|---|---|---|---|---|---|---|---|
| P1-00 | Project flags contract | 1 | P0 | ADR-032 | A | read-only fields | ADR-032; no Migration | READY after approval |
| P1-01 | Project workspace layout | 1 | P0 | P1-00 | A | none | none | NOT STARTED |
| P1-02 | Project context and nested routes | 1 | P0 | P1-01 | A | project read | none | NOT STARTED |
| P1-03a | Planning migration | 1 | P0 | P1-02 | B | planning APIs | none | NOT STARTED |
| P1-03b | Contents migration | 1 | P0 | P1-02, P1-00 | B | contents APIs | none | NOT STARTED |
| P1-03c | Execution/records migration | 1 | P0 | P1-02 | B | sessions/evidence | none | NOT STARTED |
| P1-03d | Mastery migration | 1 | P0 | P1-02 | C | mastery | none | NOT STARTED |
| P1-03e | Reviews migration | 1 | P0 | P1-02 | C | reviews | none | NOT STARTED |
| P1-03f | Practice/wrong migration | 1 | P0 | P1-02 | C | practice/wrong | none | NOT STARTED |
| P1-03g | Artifacts migration | 1 | P0 | P1-02 | D | artifacts | none | NOT STARTED |
| P1-03h | Project analytics migration | 1 | P0 | P1-02 | D | analytics | none | NOT STARTED |
| P1-04 | Global nav + legacy routes | 1 | P0 | P1-03* | D | none | none | NOT STARTED |
| P1-05 | Phase 1 regression | 1 | P0 | P1-04 | E | none | none | NOT STARTED |
| P2-01 | Overview data design/aggregate | 2 | P0 | Phase 1 | F | optional read-only endpoint | review; no Migration | NOT STARTED |
| P2-02 | Overview page | 2 | P0 | P2-01 | F | existing/aggregate | none | NOT STARTED |
| P2-03 | Overview actions | 2 | P1 | P2-02 | F | existing APIs | none | NOT STARTED |
| P3-01 | TaskContent design | 3 | P0 | P0-04 | G | none | ADR-033 | BLOCKED on approval |
| P3-02 | TaskContent backend | 3 | P0 | P3-01 | H | new table/endpoints | ADR-033 + Migration | BLOCKED |
| P3-03 | Project contents page | 3 | P0 | P3-02, P1-03b | H | project-contents | none | NOT STARTED |
| P3-04 | Planning page task-content | 3 | P0 | P3-02 | H | TaskContent | none | NOT STARTED |
| P3-05 | Knowledge consistency | 3 | P1 | P3-03 | H | contents | none | NOT STARTED |
| P4-01 | Schedule project context ADR | 4 | P0 | P0-04 | I | none | ADR-034 | BLOCKED on approval |
| P4-02 | Schedule-session ADR | 4 | P0 | P0-04 | I | none | ADR-035 | BLOCKED on approval |
| P4-03 | Schedule/link backend | 4 | P0 | P4-01/02 | J | project_id + link table | ADR-034/035 + Migration | BLOCKED |
| P4-04 | Project schedule + Today | 4 | P0 | P4-03 | K | schedule APIs | none | NOT STARTED |
| P4-05 | Create schedule from sources | 4 | P0 | P4-04 | K | schedule create | none | NOT STARTED |
| P4-06 | Start learning | 4 | P0 | P4-05 | K | session create | none | NOT STARTED |
| P4-07 | Complete session/link plan | 4 | P0 | P4-06 | K | session links | none | NOT STARTED |
| P5-01 | Evidence→mastery | 5 | P0 | Phase 4 | L | mastery | no new Migration (unless approved) | NOT STARTED |
| P5-02 | Project review integration | 5 | P0 | P5-01 | L | reviews | none | NOT STARTED |
| P5-03 | Project practice/wrong | 5 | P1 | Phase 4 | M | practice/wrong | contract only | NOT STARTED |
| P5-04 | Project artifacts | 5 | P1 | Phase 4 | M | artifacts | none | NOT STARTED |
| P5-05 | Feedback loop acceptance | 5 | P0 | P5-01..04 | M | none | none | NOT STARTED |
| P6-01 | Global Today | 6 | P0 | Phase 4 | N | schedule/goals | none | NOT STARTED |
| P6-02 | Global knowledge/records/review | 6 | P0 | Phase 3/5 | N | existing | none | NOT STARTED |
| P6-03 | Project/global analytics | 6 | P0 | Phase 1-5 | N | analytics | none | NOT STARTED |
| P6-04 | AI context schema | 6 | P0 | Phase 4 | O | no write | design approval | BLOCKED on approval |
| P6-05 | Project AI workflows | 6 | P0 | P6-04 | O | `/ai/*` | may need AI Task persistence ADR | BLOCKED |
| P6-06 | Proposal project integration | 6 | P0 | P6-05 | O | `/proposals` | none | NOT STARTED |
| P7-01 | E2E three project types | 7 | P0 | Phase 6 | P | none | none | NOT STARTED |
| P7-02 | Performance/security/integrity | 7 | P0 | P7-01 | P | none | none | NOT STARTED |
| P7-03 | Docs/legacy cleanup | 7 | P0 | P7-02 | Q | none | none | NOT STARTED |
| P7-04 | Final acceptance | 7 | P0 | P7-03 | Q | none | none | NOT STARTED |

---

## 4. Serial Blockers

1. **P1-00 → all project UI**: flags contract must be approved before module-aware navigation.
2. **P3-01 ADR → P3-02 backend**: no TaskContent table before approval.
3. **P4-01/P4-02 ADR → P4-03 backend**: no schedule project/link Migration before approval.
4. **P4-03 → Phase 4 UI**: project schedule cannot be reliable before project filter exists.
5. **Phase 4 → Phase 5**: evidence/review/practice integration depends on actual session/schedule linkage.
6. **Phase 1-5 → P6-04 AI context**: AI context needs stable project/session schema.
7. **P7 last**: no cleanup before all acceptance.

## 5. Parallel Groups

| Group | Tasks | Condition |
|---|---|---|
| A | P1-00, P1-01 | flags contract design and layout can overlap |
| B | P1-03a/b/c | planning/contents/execution independent page groups |
| C | P1-03d/e/f | mastery/review/practice independent page groups |
| D | P1-03g/h + P1-04 | artifacts/analytics + global nav |
| F | P2-01/02/03 | sequential within overview |
| G | P3-01 / P4-01 / P4-02 | design reviews can overlap |
| H | P3-02/03/04/05 | after ADR-033, backend then UI |
| K | P4-04/05/06/07 | after P4-03, sequential |
| L/M | Phase 5 | sequential feedback then acceptance |
| N/O | Phase 6 | global views and AI can overlap after Phase 4/5 |
| P/Q | Phase 7 | sequential |

## 6. Definition of Done (per task)

- Code + tests + docs updated.
- No unrelated refactor.
- Local checks pass; CI green before next phase.
- No fake data, no hidden write, no permission bypass.
- Migration/API changes only after ADR approval.
- Commit created; report includes Passed/Failed/Skipped/Not Run.

## 7. Current Recommendation

Start with **P1-00** after ADR-032 approval, then P1-01/P1-02. Do not start P3-02 or P4-03 before their ADRs are approved.

**Phase 1-7 status: NOT STARTED.**
