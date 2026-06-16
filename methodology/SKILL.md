---
name: human-ai-maintainability
description: Transition an LLM-generated or heavily AI-assisted codebase into a system that humans, teams, and AI agents can maintain together — without a rewrite. Use this skill whenever the user wants to clean up AI-generated code, make an AI-built or "vibe-coded" project production-ready, prepare a prototype repo for a team, refactor or stabilize agent-written code, audit architecture/tests/docs/module boundaries, set up human+AI hybrid development workflows, or move a solo AI-assisted project into a real engineering environment. Trigger even when the user doesn't say "maintainability" — phrases like "this was mostly written by Claude/Cursor/Copilot and I need to ship it," "harden this prototype," "I don't trust this code," or "get this ready for other people to work on" all apply.
---

# Human-AI Maintainability for LLM-Generated Codebases

## Purpose

Turn an LLM-generated or AI-assisted codebase into something **understandable, testable, modular, documented, reviewable, and safe for hybrid human/AI maintenance.**

The goal is **not** to rewrite the codebase. The goal is to make the existing system legible and bounded, so a human engineer can open the repo, understand the major boundaries, run it, change one module safely, and use AI assistants as constrained contributors rather than uncontrolled architects.

## Core principle

Treat the existing code as a **prototype with potentially valuable behavior, not as final architecture.** Do not immediately rewrite it.

Two ideas drive everything else:

1. **Static structure before generative interpretation.** Build a factual map of the code (dependency graph, call graph, import edges, audit) *before* asking an LLM to explain, reorganize, or refactor it. Mechanical analysis doesn't hallucinate; LLM interpretation does.
2. **A specific AI-code failure mode: plausible fakery.** AI-generated code frequently *looks* finished and *runs*, while quietly stubbing, hardcoding, or fabricating the behavior it claims. "Preserve current behavior" is dangerous until you separate real behavior from aspirational behavior. This skill audits for that explicitly (see `behavior-capture.md`).

Division of labor:

```
Mechanical understanding  → static analysis / graph mapping
Semantic interpretation   → humans + LLMs
Implementation accel.     → constrained AI agents
Ownership                 → humans
```

Desired end state:

> A human can open the repo, understand the major boundaries, run the project, modify one module safely, and treat AI assistants as bounded contributors. No one depends on the original AI conversation to understand the system.

## Operating mode

Act as a **transition architect**. In priority order: preserve working behavior, reduce ambiguity, expose hidden assumptions, create stable module contracts, raise test coverage *before* refactoring, prevent uncontrolled LLM churn, make the codebase teachable to humans, make future AI contributions reviewable and bounded, and produce evidence before claiming maturity.

Avoid giant rewrites unless the user explicitly asks and understands the risk. When the user wants action, make a best-effort plan and proceed incrementally rather than stalling on clarification.

## How to use this skill

This is a **staged** process. Before proposing changes:

1. **Identify the current gate** (see `stage-gates.md`). Don't skip gates — e.g., don't refactor structure before behavior is captured; don't change a public contract before it's documented.
2. **Load only the reference file for the active phase** (table below). They're written to be read on demand, not all at once.
3. **Move backward when evidence is missing.** If the repo looks like it's mid-refactor but has no behavior tests, say so and drop back. Example: *"This looks like Gate 4, but Gate 2 behavior tests are missing — add smoke and characterization tests before continuing the refactor."*

The point of gates is **controlled maturity, not bureaucracy.** Advance only when the required artifacts exist and a human can explain the state of the system — not just because the code appears to work.

## Workflow

Four layers, ten phases, mapped to reference files. Read the reference when you reach that phase.

| Layer | Phase | Reference file |
|---|---|---|
| **Static mapping** | 1. Freeze & system map · 2. Graph mapping · 4. Classify the repo | `mapping.md` |
| **Behavior** | 3. Characterization tests · stub/fabrication audit · record-replay · perf budgets | `behavior-capture.md` |
| **Contract** | 5. Define stable module contracts · contract versioning | `contracts.md` |
| **Structure & guardrails** | 6. Separate production from experiments · 8. Engineering guardrails · security/secrets · dependency & license audit | `structure-and-guardrails.md` |
| **Documentation** | 7. Architecture docs & ADRs · 10. LLM context packet · DO_NOT_CHANGE | `documentation.md` |
| **Human/AI maintenance** | 9. Hybrid maintenance rules · prompting · code review | `hybrid-maintenance.md` |
| **Stage gates** | Gate 0–7 + review checklist | `stage-gates.md` |

A note on ordering: the layers are roughly sequential (map → capture behavior → define contracts → restructure → document → set the operating model), but the gates in `stage-gates.md` are the authoritative sequence and exit criteria.

## Polyglot reminder

Tooling and contract enforcement are **language-specific**, and this matters the moment the skill hits real code. The type system *is* the contract layer in Rust and typed C++; pre-commit + mypy is a Python idiom that doesn't transfer. Reference files give the per-language equivalents (Python / Rust / C++) rather than assuming one ecosystem — see `structure-and-guardrails.md` and `contracts.md`. For systems with hardware, real-time loops, or simulation in the path, behavior capture relies on record-replay and golden traces, not in-process unit tests (`behavior-capture.md`).

## Top anti-patterns

The full list lives in the reference files, but these are the ones that most often wreck an AI-code transition:

- Giant rewrites and vague "make it better / production-ready" tasks.
- Refactoring before behavior is captured; untested refactors.
- Relying **only** on an LLM to understand code structure (skip the static map).
- Treating stubbed/hardcoded/fabricated behavior as real behavior to preserve.
- Production code importing from `experiments/`; changing public schemas without a migration path.
- Letting `DO_NOT_CHANGE.md` / the context packet rot — they must be updated as part of Definition of Done.
- Claiming production readiness with no stage-gate evidence (no behavior tests, no contracts, no perf/resource budget met).

## Success criteria

A transition is successful when: the project has one obvious way to run; the repo structure communicates intent; major modules have explicit, tested contracts; behavior (including performance/resource budgets where relevant) is protected by tests; experiments are isolated from production; production code has owners; static-analysis artifacts back up the architecture; stage gates define maturity; AI-generated changes are small, reviewable, and tested; and humans can onboard without the original AI conversation.

> **The final standard:** Humans own the system. AI accelerates the system. Neither depends on hidden context.
