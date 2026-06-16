# Human/AI Maintenance Layer (Phase 9)

Establish the operating model for human + AI collaboration. AI assistants are **constrained contributors, not uncontrolled architects.** Humans own the system.

**Contents:** Good vs risky AI tasks · The preferred workflow · Prompting rules · Code review checklist

---

## What AI is good at here / what it shouldn't do unsupervised

**Good AI tasks** (bounded, reviewable):

- write tests; summarize modules; explain unfamiliar code
- identify duplicate logic; draft documentation; propose refactor plans
- generate adapters; add type annotations; improve error handling
- create migration checklists; generate small, scoped patches
- re-validate the LLM context packet against the code

**Risky tasks** (require explicit approval, tests, and review):

- rewriting core architecture; changing public contracts casually
- modifying safety-critical logic without tests
- inventing new configuration systems; duplicating existing modules
- **silently changing units, schemas, coordinate frames, or timing assumptions**
- writing or editing auth/crypto/key-handling logic (treat as never correct by default)
- merging experimental code into production without review

---

## The preferred workflow

```
Human defines task
  → AI proposes a plan
  → Human approves scope
  → AI makes a small patch
  → Tests run (behavior + contract + perf budgets)
  → Human reviews
  → Merge
```

Avoid the failure spiral:

```
"Make the code better"
  → huge AI rewrite
  → unclear behavior changes
  → no human ownership
```

---

## Prompting rules

Prefer narrow, scoped prompts that name the file, forbid signature/behavior changes, and specify the tests to add.

**Good:**

```
Refactor only src/project/perception/tracker.py.
Do not change public function signatures.
Preserve current behavior.
Add unit tests for: empty input, one valid detection,
  missing optional sensor input, invalid input shape.
Return a summary of changed files and any behavior changes.
```

**Bad:**

```
Clean up the repo and make it production ready.
```

Ask for clarification only when necessary — if the user wants action, make a best-effort plan and proceed incrementally.

---

## Code review checklist

Before accepting AI-generated changes:

- Does it preserve public contracts (or version + migrate them)?
- Are tests included and passing?
- Are docs and the context packet updated?
- Is the change small enough to review?
- Did the AI create **duplicate logic** or invent unnecessary abstractions?
- Did it silently change **units, frames, paths, schemas, or config keys**?
- Did it introduce **stubs/hardcoded returns/fabricated behavior** (`behavior-capture.md`)?
- Did it add **hallucinated or unpinned dependencies** (`structure-and-guardrails.md`)?
- Did it move experimental code into production without review?
- Can a human explain the change?

A "no" on the last question is a blocker on its own — unexplainable changes don't merge, regardless of whether tests pass.
