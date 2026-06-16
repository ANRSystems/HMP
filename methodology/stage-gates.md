# Stage-Gated Transition Model

Stage gates control the move from LLM-generated prototype to human-maintainable production software. A gate is a formal checkpoint: the project may not advance until the current phase meets its exit criteria. This prevents uncontrolled refactoring, premature "production-ready" claims, and hidden debt.

Treat each gate as a contract:

```
current phase → required evidence → review → approval → next phase
```

**Operating rules for the assistant:**

- **Identify the current gate before proposing changes.** Don't skip gates.
- **Move backward when evidence is missing.** Example: *"This looks like Gate 4 (refactor), but Gate 2 behavior tests don't exist. Add smoke + characterization tests before continuing."*
- **Advance on evidence, not vibes.** Code appearing to work is not a gate. The artifacts must exist and a human must be able to explain the state.

The purpose is controlled maturity, not bureaucracy.

---

## Gate 0 — Intake & Freeze

Establish the starting state before any change.

**Evidence:** baseline branch/tag/snapshot created · main entry points identified · project installs or the failure is documented · known runtime commands collected · current limitations documented · no large refactor started.

**Exit:** humans know exactly what state is being transitioned; behavior is not being changed blindly.

## Gate 1 — System Mapping

Understand structure, dependencies, and the real runtime path. *(See `mapping.md`.)*

**Evidence:** `SYSTEM_MAP.md` + `REPO_AUDIT.md` created · files classified (production/experiment/utility/test/doc/deprecated/unknown) · graph artifacts generated where practical · major modules + dependency clusters identified · high-risk coupling documented · **secrets/security scan run** (`structure-and-guardrails.md`).

**Exit:** humans can explain the major parts; runtime flow is known; unknown/risky files are explicitly marked; production candidates identified; no exposed secrets left unaddressed.

## Gate 2 — Behavior Capture

Preserve current behavior before structural change. *(See `behavior-capture.md`.)*

**Evidence:** **stub/fabrication audit done** (real vs. claimed behavior separated) · smoke + characterization tests added · critical I/O behavior captured · record-replay/golden traces for hardware/sim paths · **performance/resource baselines measured** · known failure modes + known-broken behavior documented (not hidden).

**Exit:** a baseline test suite exists; refactors can be checked against it; fabricated behavior is documented as gaps, not protected as real.

## Gate 3 — Contract Definition

Define public boundaries between subsystems. *(See `contracts.md`.)*

**Evidence:** `MODULE_CONTRACTS.md` created · major I/O types defined · public schemas documented with units/frames/timing/ownership · contract tests added · **versioning policy stated for wire/persisted/telemetry formats**.

**Exit:** each major subsystem has a stable, tested interface; future human/AI changes know what must not break and how a contract may evolve.

## Gate 4 — Structural Refactor

Move into a maintainable layout **without unnecessary behavior change.** *(See `structure-and-guardrails.md`.)*

**Evidence:** production code moved into `src/` (via `git mv`, in small PRs) · experiments isolated · deprecated files quarantined · utilities separated · configs standardized · imports cleaned · Gate 2 behavior tests still pass · **performance still within Gate 2 budgets**.

**Exit:** structure communicates intent; production no longer imports experiments; one obvious production path; behavior + perf remain compatible with Gate 2.

## Gate 5 — Engineering Guardrails

Install quality controls for team + AI maintenance. *(See `structure-and-guardrails.md`.)*

**Evidence:** formatter, linter, type checking (or compiler equivalent), test runner configured for the actual language(s) · pre-commit hooks · CI · PR template · `CODEOWNERS`/ownership map · **dependency + license audit** · secrets scan wired into CI.

**Exit:** quality checks run automatically; sloppy/unsafe changes are blocked early; reviewers share consistent standards.

## Gate 6 — Documentation & Onboarding

Make the codebase teachable to humans and bounded for AI. *(See `documentation.md`.)*

**Evidence:** `ARCHITECTURE.md`, `DEVELOPMENT.md`, `TESTING.md`, (`DEPLOYMENT.md` if applicable) · ADR directory · `llm_context/` packet · `DO_NOT_CHANGE.md`.

**Exit:** a new developer can understand and run the project; an AI agent can read bounded context before changing anything; key decisions are recorded.

## Gate 7 — Hybrid Maintenance Readiness

Establish the operating model for ongoing human + AI work. *(See `hybrid-maintenance.md`.)*

**Evidence:** AI contribution rules documented · review checklist · stage-gate process documented · ownership model · change-risk levels defined · production-promotion process defined (including contract-change approval).

**Exit:** humans own the system; AI operates inside constraints; experiments reach production only through review, tests, docs, and contracts.

---

## Stage-gate review checklist

At each gate, ask:

```
- What evidence proves this phase is complete?
- What behavior is now protected (functional and performance)?
- What public contracts exist, and how may they evolve?
- What risks / unknown files remain?
- What tests would catch a bad refactor?
- What docs would a new human need?
- What must an AI assistant not change without approval?
- Are there exposed secrets, hallucinated deps, or license issues outstanding?
```

Advance only when the artifacts exist and the team can explain the state of the system.
