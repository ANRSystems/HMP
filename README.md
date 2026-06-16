# HMP — Hybrid Maintainability Platform

[![AI Usage: collaborative](https://img.shields.io/badge/AI_Usage-collaborative-5b8def)](./ai-usage.yml)

> Make AI-built prototypes maintainable by humans and AI, without a rewrite.

HMP turns AI-built prototypes into maintainable software projects that can be owned by hybrid human and AI development teams. It pairs a staged maintainability methodology with enforcement tools like `warden`, moving project rules from advisory guidance into active safeguards. Those safeguards help define guardrails for AI agents, monitor risky behavior, and block common failure modes such as hallucinated edits, protected-file changes, secret leaks, and unsafe production dependencies.

## Status

Early. `v0.1.0`. The platform methodology is in `methodology/`; the first enforcement tool, `warden`, is in `crates/warden/`. Schemas and APIs will change before `v1.0`.

## What's here

- **`methodology/`** — the methodology. A staged transition (Gate 0 → Gate 7) from "AI prototype" to "human-maintainable codebase." Covers static mapping, behavior capture (the AI-specific stub / fabrication audit), contract definition, structural refactor, documentation, and the human/AI operating model.
- **`crates/warden/`** — a Rust tool that enforces a subset of those rules as a Claude Code PreToolUse hook. Blocks edits to protected paths, production code importing from `experiments/`, and committed secret patterns.

The methodology is consumable as a Claude Code Skill: when an agent's input matches one of the trigger phrases in `methodology/SKILL.md`, the assistant loads the sub-markdowns and follows the staged process. warden adds *enforcement* on top of that advisory layer.

## Use without warden

You can use HMP as an advisory methodology without installing or running `warden`. Add `methodology/SKILL.md` to Claude Code as a skill, keep the rest of the `methodology/` markdown files with it, and Claude will load the relevant phase documents when the task matches the skill's trigger language. In that mode, HMP guides the agent through mapping, behavior capture, contracts, structure, documentation, and hybrid maintenance, but it does not block tool calls or file edits.

`warden` is the optional enforcement layer. Use it when you want those rules to become runtime guardrails that can deny risky edits, catch protected-path changes, and audit bypasses.

## Why warden exists

A skill or rule doc is advisory — the agent *should* follow it. warden makes the rules a gate, not a suggestion.

Documented bypasses warden was designed against (research summary in `crates/warden/`'s commit history and the project memory):

- **The Bash escape** : when `Edit/Write` are gated, agents pivot to `echo > file`, `sed -i path`, etc. ([Anthropic issue #29709](https://github.com/anthropics/claude-code/issues/29709), [#40408](https://github.com/anthropics/claude-code/issues/40408))
- **Self-modifying gates** : agent overwrites the gate's own config to neutralize it ([Cursor CVE-2025-64110](https://nvd.nist.gov/vuln/detail/CVE-2025-64110))
- **MCP file tools** sidestepping the `Edit|Write|...` matcher (e.g. `mcp__filesystem__write_file`)
- **Symlink / `..` path tricks** ([CVE-2026-39861 class](https://github.com/anthropics/claude-code/security/advisories/GHSA-vp62-r36r-9xqp))

## Install

Build from source (Rust stable):

```bash
git clone https://github.com/ANRSystems/HMP
cd HMP
cargo build --release
# binary lands at target/release/warden(.exe)
```

## Quick start

```bash
# Generate a starter .warden.toml at the repo root
./target/release/warden init

# Verify the hook runs and blocks a self-edit attempt
echo '{"tool_name":"Edit","tool_input":{"file_path":".warden.toml","old_string":"a","new_string":"b"}}' \
  | ./target/release/warden hook
```

Wire it into Claude Code via `~/.claude/settings.json` (user-wide) or `.claude/settings.json` (per-project). The matcher must include `Bash` and `mcp__.*` or the documented bypasses apply:

```json
{
  "hooks": {
    "PreToolUse": [{
      "matcher": "Edit|Write|MultiEdit|NotebookEdit|Bash|PowerShell|mcp__.*",
      "hooks": [{ "type": "command", "command": "/abs/path/to/warden hook" }]
    }],
    "Stop": [{
      "hooks": [{ "type": "command", "command": "/abs/path/to/warden check --diff HEAD" }]
    }]
  }
}
```

The `Stop` hook is the safety net for Bash-induced changes that the PreToolUse hook never saw (the `perl -e` / `python -c` class of escapes). It diffs the working tree against `HEAD` after each turn and runs the rules on whatever changed.

## What warden blocks

Three rules ship by default:

| Rule | Blocks |
|---|---|
| `do_not_change` | Edits to files listed in `.warden.toml`'s `[do_not_change].files`, files referenced via inline backticks in `[do_not_change].sources` docs (e.g. `DO_NOT_CHANGE.md`), *and* a built-in self-protection set: `.warden.toml`, `.warden.audit`, `.claude/settings.json{,.local.json}`, `~/.claude/settings.json{,.local.json}`, and the running warden binary. |
| `experiments_isolation` | Files inside `production_roots` that import from `experiment_roots`. Detects Rust `use experiments::`, Python `from/import experiments`, and JS/TS `from "experiments/…"` / `require("experiments/…")`. |
| `secrets` | Newly-added lines matching high-precision patterns: AWS access keys, GitHub PATs, PEM private keys, Slack tokens. Pre-existing committed secrets in edited files don't re-flag (added-lines-only diff). |

Paths are canonicalized via `fs::canonicalize` (with `..` and symlink resolution) before comparison.

## What warden does **not** block

A denylist over file-mutating tool calls is a leaky bucket. warden v0.1 catches the common cases. Known gaps:

- **Turing-complete `-e` / `-c` one-liners** — `perl -e`, `python -c`, `node -e`, `ruby -e`, `lua -e`. Universally agreed unblockable by command parsing. The `warden check --diff HEAD` Stop-hook catches the *result* (modified files in `git status`) even when the PreToolUse hook couldn't see the intent.
- **Obfuscated paths** — `cd dir && sed -i file` and similar. Only literal path tokens in the command string are detected.
- **Allowlist-mode rules** — v0.1 is purely a denylist. Allowlists (e.g. "production code can only import these crates") are a v0.2 target.
- **Sanitization** — Claude Code's `permissionDecision.updatedInput` schema supports *rewriting* an edit instead of blocking it. Rules don't emit rewrites yet.
- **Semantic checks** — the AI-specific "plausible fakery" pattern (stubs disguised as real behavior) is detectable only by semantic review, not by warden's syntactic rules. That's what `methodology/behavior-capture.md` is for.

If you need stronger guarantees, layer warden under pre-commit + CI + human review. warden is one layer of defense in depth, not a wall.

## Configuration

`.warden.toml` at the repo root:

```toml
[rules]
do_not_change = true
experiments_isolation = true
secrets = true

[do_not_change]
files = ["llm_context/DO_NOT_CHANGE.md"]
# Docs to parse for additional protected paths.
# Convention: paths wrapped in `backticks` inside the source doc are picked up.
sources = ["llm_context/DO_NOT_CHANGE.md"]

[experiments_isolation]
production_roots = ["crates/", "src/"]
experiment_roots = ["experiments/"]

[secrets]
# No configurable knobs yet.
```

## CLI

| Command | Purpose |
|---|---|
| `warden hook` | Read a PreToolUse JSON payload from stdin; decide allow/deny via JSON `permissionDecision` on stdout. |
| `warden check [paths…]` | Scan files. With no args, falls back to staged files (pre-commit mode). |
| `warden check --diff [ref]` | Diff-aware scan against a git ref (default `HEAD`). Designed for the `Stop` hook. |
| `warden init` | Write a starter `.warden.toml`. |

## Bypass

When you legitimately need to override warden for a single invocation:

```bash
WARDEN_BYPASS=do_not_change \
WARDEN_BYPASS_REASON="reviewing audit findings flagged by ultrareview" \
  claude
```

Suppressed violations append to `.warden.audit` as JSON lines. The audit file itself is in the default-protected set, so the agent can't tamper with the trail.

## Design philosophy

See `methodology/` for the full methodology. The short version:

1. **Static structure before generative interpretation.** Mechanical analysis doesn't hallucinate; LLM interpretation does.
2. **Plausible fakery is the AI-specific failure mode.** AI-written code often looks finished while quietly stubbing the behavior it claims to implement.
3. **Humans own the system. AI accelerates it.** Neither should depend on hidden context (a previous chat, an undocumented prompt, an unverifiable model output).

## License

In practice, downstream users may choose either license for their use of HMP; they do not have to comply with both at the same time. Apache 2.0 is often preferred when explicit patent terms matter.

Dual-licensed under [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option. This is the Rust ecosystem convention — pick whichever fits your downstream use.
