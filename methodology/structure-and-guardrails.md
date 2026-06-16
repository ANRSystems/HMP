# Structure & Guardrails Layer (Phases 6, 8)

Separate stable code from exploratory code, then install the automated controls that make team + AI maintenance safe. Includes two passes the original framework underweighted: **security/secrets** and **dependency/license**, both high-yield on AI-generated code.

**Contents:** Phase 6 (Production vs Experiments) · Phase 8 (Guardrails) · Security & Secrets pass · Dependency & License pass · Definition of Done

---

## Phase 6: Separate production from experiments

A maintainable repo makes the production path obvious and keeps exploration out of it. A reasonable default layout (**adapt to the language/domain** — Rust workspaces, ROS packages, and ML repos legitimately differ; this is a starting point, not a mandate):

```
repo/
├── src/ (or crates/, packages/)   # production code
│   └── project_name/
│       ├── core/        adapters/   services/
│       ├── interfaces/  common/
├── tests/
│   ├── unit/ integration/ regression/ fixtures/
├── scripts/   configs/   tools/
├── docs/
│   ├── SYSTEM_MAP.md  ARCHITECTURE.md  MODULE_CONTRACTS.md
│   ├── DEVELOPMENT.md  TESTING.md  DEPLOYMENT.md  ADR/
├── experiments/    # may be messy; MUST NOT be imported by production
└── deprecated/     # reference only; quarantined
```

Rules that matter regardless of layout:

- `src/` (or equivalent) holds production code with **one obvious runtime path.**
- `experiments/` can be messy but **production code must never import from it** — the graph from `mapping.md` catches violations.
- `deprecated/` is retained for reference only.
- `tests/` validates public contracts.

**Migrate safely**, don't bulk-move:

- Use `git mv` to preserve history.
- Move in small, reviewable PRs, re-running Gate 2 behavior tests after each.
- Keep the baseline branch/tag (Gate 0) so any move can be rolled back.

---

## Phase 8: Engineering guardrails

Install automated checks before allowing large refactors. **The specific tools are language-dependent:**

| Concern | Python | Rust | C++ |
|---|---|---|---|
| Format | `black` / `ruff format` | `cargo fmt` | `clang-format` |
| Lint | `ruff` / `flake8` | `cargo clippy` | `clang-tidy` |
| Types | `mypy` / `pyright` | compiler (built-in) | compiler + `-Wall -Wextra`, concepts |
| Tests | `pytest` | `cargo test` | `ctest` / GoogleTest / Catch2 |
| Hooks | `pre-commit` | `pre-commit` / cargo-husky | `pre-commit` |

Cross-language additions: CI pipeline, PR template, `CODEOWNERS` (or an ownership map), smoke + integration tests in CI, and the two audits below.

> In statically typed languages, much of what Python does with linters + mypy is enforced by the compiler. Don't bolt on redundant runtime checks where the type system already guarantees the invariant.

For **non-trivial refactors, require a graph-assisted blast-radius review first** (`mapping.md`): the assistant identifies which modules, tests, configs, docs, and public contracts a change may affect *before* editing.

---

## Security & secrets pass

AI-generated code routinely hardcodes credentials, keys, tokens, and endpoints, and writes naive auth. This is a required audit, not an optional nicety — run it early (Gate 1) and as a standing guardrail.

- **Scan for secrets** — committed API keys, tokens, private keys, passwords, connection strings, signing keys. Tools: `gitleaks`, `trufflehog`, `detect-secrets`. Scan history, not just the working tree.
- **Check encryption/auth code specifically.** AI-written crypto and auth is a high-risk area — hardcoded keys, weak/placeholder key handling, disabled verification, secrets baked into firmware or configs. Flag any of it for human review; never treat AI-authored security logic as correct by default.
- **Move secrets out of code** into environment/secret stores; replace with references; rotate anything that was exposed.
- **Add a secrets scan to pre-commit and CI** so new ones are blocked at the door.

Record sensitive surfaces (auth logic, key handling, protocol/crypto formats) in `DO_NOT_CHANGE.md`.

---

## Dependency & license pass

LLM-generated code frequently imports packages that don't exist, pins nothing, or pulls in license-incompatible code — a real liability for anything headed toward a product.

- **Verify every dependency exists and is the intended one** (guard against hallucinated or typo-squatted packages).
- **Pin and lock** versions (`requirements.txt`/`poetry.lock`, `Cargo.lock`, `conanfile`/`vcpkg` manifests).
- **Audit for known vulnerabilities** — `pip-audit`, `cargo audit`, OS package scanners.
- **Check licenses for compatibility** with how the project will be distributed — copyleft (GPL/AGPL) contamination is the classic trap for code intended to be sold or shipped closed. Tools: `pip-licenses`, `cargo deny`. Flag anything ambiguous for human/legal review.
- **Note provenance constraints** where relevant (e.g., supply-chain or sourcing requirements the project must meet).

---

## Definition of Done

A change is not done until:

1. tests pass (including the relevant behavior/perf budgets);
2. public contracts remain stable, or are explicitly versioned + migrated;
3. docs **and the LLM context packet / `DO_NOT_CHANGE.md`** are updated if behavior or contracts changed;
4. the change is small enough to review;
5. no unexplained generated code was added (no fabrications, no hallucinated deps);
6. a human reviewer can explain the change.

Point 3 is what keeps the guardrails from rotting: the context packet is maintained *as part of every change*, not written once and abandoned.
