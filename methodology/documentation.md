# Documentation Layer (Phases 7, 10)

Document what humans need to understand and safely change the system — and give future AI agents a bounded context to read before editing. **Do not over-document every function.** Aim for the level of detail a new engineer or a constrained agent actually needs.

**Contents:** Phase 7 (Architecture docs & ADRs) · Phase 10 (LLM context packet) · Keeping it from rotting

---

## Phase 7: Architecture documentation

Minimum document set (skeletons in `templates.md`):

```
SYSTEM_MAP.md      ARCHITECTURE.md   MODULE_CONTRACTS.md
DEVELOPMENT.md     TESTING.md        DEPLOYMENT.md      ADR/
```

`ARCHITECTURE.md` should cover: mission (what the system does), runtime flow (input → processing → decision → output), major subsystems, **timing/performance assumptions** (latency, throughput, memory, power budgets from `behavior-capture.md`), failure modes (what goes wrong and how it degrades), external dependencies (hardware, APIs, services, models, datasets, protocols), and a "do not change without approval" section pointing at critical contracts/schemas/limits.

### ADRs (Architecture Decision Records)

Record important decisions so the *why* survives. One file per decision in `docs/ADR/`. Example:

```md
# ADR-001: Standardize Perception Output Schema
## Status
Accepted
## Context
Multiple generated tracker implementations returned incompatible output formats.
## Decision
All trackers must return `PerceptionOutput`.
## Consequences
Trackers can be swapped internally as long as they satisfy the public contract.
```

Use ADRs especially for any contract/schema change (`contracts.md`) — the migration note lives here.

---

## Phase 10: The LLM context packet

Create a small set of files future AI agents must read **before** modifying the repo. This is the bounded context that replaces "scroll back through the original AI chat."

```
llm_context/
├── PROJECT_OVERVIEW.md
├── ARCHITECTURE_SUMMARY.md     # condensed pointer to ARCHITECTURE.md
├── MODULE_CONTRACTS.md         # the public contracts (single source of truth)
├── CODING_STANDARDS.md
├── TESTING_RULES.md
├── CURRENT_PRIORITIES.md
└── DO_NOT_CHANGE.md
```

`DO_NOT_CHANGE.md` lists what must not change without explicit approval:

```md
# Do Not Change Without Approval
- public API schemas / model output formats
- telemetry packet & IPC/mesh protocol formats
- database / persisted-record schemas
- hardware protocols & wire formats
- safety limits & control-loop timing assumptions
- authentication & key-handling logic
- deployment paths & production configuration keys
- performance/resource budgets that are mission- or safety-critical
```

The assistant must consult `DO_NOT_CHANGE.md` (and the rest of the packet) before editing the repo.

> Avoid duplication drift: keep `MODULE_CONTRACTS.md` as a single source of truth and have `docs/` and `llm_context/` reference the same file rather than maintaining two copies that diverge.

---

## Keep the packet from rotting

A context packet that's written once and abandoned is worse than none — it actively misleads agents. Tie its upkeep to the workflow:

- Updating `DO_NOT_CHANGE.md` and `CURRENT_PRIORITIES.md` is **part of Definition of Done** (`structure-and-guardrails.md`) whenever behavior, contracts, or priorities change.
- A contract change must update `MODULE_CONTRACTS.md` and the relevant ADR in the same PR.
- Periodically re-validate the packet against the actual code (a good task to hand a constrained AI agent — see `hybrid-maintenance.md`).
