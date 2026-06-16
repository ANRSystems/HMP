# Static Mapping Layer (Phases 1, 2, 4)

Understand the system mechanically before touching it. Produce `SYSTEM_MAP.md` and a repo audit table, backed by a structural graph where practical. Skeletons for both are in `templates.md`.

**Contents:** Phase 1 (Freeze & Map) · Phase 2 (Graph Mapping) · Phase 4 (Classify the Repo)

---

## Phase 1: Freeze and map the system

Before refactoring, establish what exists. **Do not delete files in this phase** unless the user explicitly asks. First create a baseline you can return to:

- Branch or tag the current state (`git tag pre-transition` or a `baseline` branch). If the project isn't under version control, that is the first fix.
- Capture the install/run state — even if it's "install fails with X." A documented failure is evidence; a silent one is debt.

Then answer (ask the user, or determine from the code):

- What are the real runtime entry points? Which scripts are actually used vs. abandoned?
- What are the main subsystems, and what data flows between them?
- Which files are experimental, deprecated, duplicated, or unknown?
- What external services, hardware, APIs, models, or datasets are required?
- What commands run, test, train, deploy, or simulate the system?

Capture answers in `SYSTEM_MAP.md` (template in `templates.md`). Minimum sections: main entry points, critical runtime flow, production candidates, experimental files, deprecated/unknown files, external dependencies.

---

## Phase 2: Graph the structure (do this when practical)

Build a structural map of the repo **before** asking an AI to refactor or redesign it. This is not optional decoration — Gate 1 expects these artifacts when the toolchain supports them. Skip only when no tool fits the language/repo, and say so explicitly.

A code graph reveals what file names and isolated snippets hide:

- major modules and their import/call relationships
- dependency clusters and high-centrality ("load-bearing") files
- duplicated or overlapping components
- unexpected cross-module coupling
- **production code accidentally depending on experimental code**
- the likely **blast radius** of a proposed change

Treat the graph as a **factual support artifact, not the architecture itself.** Validate it against tests, runtime behavior, docs, and human review. It exists so humans and AI reason from observable structure instead of guessing.

### Tooling is language-specific

There is no single canonical tool. Describe the capability you want (import graph, call graph, dependency clusters, centrality) and pick a tool that produces it:

| Language | Options |
|---|---|
| Python | `pydeps`, `import-linter` (enforce layering), `pyan3`/call-graph tools, `grimp` |
| Rust | `cargo modules`, `cargo tree`, `cargo-depgraph`, crate/workspace dep graph |
| C / C++ | `include-what-you-use`, `cinclude2dot`/Doxygen include graphs, clangd/`clang-tidy`-based analysis |
| Any | `tree-sitter`-based custom extraction; a general graph tool (e.g. Graphify) is one option, not the only one |

Recommended generated artifacts (whatever tool produces them):

```
graph.html         # interactive view
GRAPH_REPORT.md    # human-readable summary of clusters/centrality/coupling
graph.json         # machine-readable for later passes
```

### Workflow

1. Run graph mapping on the current repo.
2. Review the artifacts manually.
3. Identify central modules, dependency clusters, and risky coupling.
4. Compare findings against human expectations — surprises are the signal.
5. Use the graph to populate `SYSTEM_MAP.md` and `REPO_AUDIT.md`.
6. Re-check the graph **before** approving any large AI-generated refactor (blast-radius review).
7. Re-run or update the graph after major structural changes.

> Rule: before major refactoring, generate a codebase graph and use it to identify module boundaries, coupling, ownership candidates, and change blast radius. Do not blindly trust it — validate against tests and runtime behavior.

---

## Phase 4: Classify the repo

Eliminate ambiguity about which code matters. Sort every file/module into one role:

```
production · experiment · utility · test · documentation · deprecated · unknown
```

Record decisions in a `REPO_AUDIT.md` table (template in `templates.md`):

| File/Module | Current Role | Status | Action |
|---|---|---|---|
| `tracker.py` | object tracking | production candidate | move to `src/` |
| `tracker_v2_old.py` | old tracker | deprecated | quarantine |
| `train_model.py` | training script | experiment | move to `experiments/` |
| `sim_demo.py` | simulation runner | production candidate | document |

`unknown` is a legitimate status — flag it loudly rather than guessing. Unknown files that production code depends on (caught via the graph) are the highest-risk items and should be resolved before Gate 4.
