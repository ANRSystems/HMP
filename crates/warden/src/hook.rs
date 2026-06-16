use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::cli::HookArgs;
use crate::config::Config;
use crate::rules::{self, Change, ChangeKind, Violation, format_violations};

/// Top-level shape of a Claude Code PreToolUse hook payload. We ignore the
/// session_id / cwd / transcript_path fields.
#[derive(Debug, Deserialize)]
struct HookInput {
    tool_name: String,
    tool_input: serde_json::Value,
}

#[derive(Debug, Deserialize)]
struct EditInput {
    file_path: PathBuf,
    old_string: String,
    new_string: String,
}

#[derive(Debug, Deserialize)]
struct WriteInput {
    file_path: PathBuf,
    content: String,
}

#[derive(Debug, Deserialize)]
struct MultiEditInput {
    file_path: PathBuf,
    edits: Vec<MultiEditEntry>,
}

#[derive(Debug, Deserialize)]
struct MultiEditEntry {
    old_string: String,
    new_string: String,
}

#[derive(Debug, Deserialize)]
struct NotebookEditInput {
    notebook_path: PathBuf,
    new_source: String,
}

#[derive(Debug, Deserialize)]
struct BashInput {
    command: String,
}

pub fn run(args: HookArgs) -> Result<()> {
    // Config-load failures are infrastructure errors — fail OPEN with a stderr
    // warning so the user isn't locked out of their repo by a typo.
    let config = match Config::load(args.config.as_deref()) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("warden: config load failed; allowing this call. {e:#}");
            return Ok(());
        }
    };
    let rules = rules::registry(&config);

    // Stdin / payload-parse failures are protocol errors — fail CLOSED.
    let mut buf = String::new();
    if let Err(e) = std::io::stdin().read_to_string(&mut buf) {
        return emit_deny(&format!("warden hook: stdin read failed: {e}"));
    }
    let input: HookInput = match serde_json::from_str(&buf) {
        Ok(i) => i,
        Err(e) => return emit_deny(&format!("warden hook: payload parse failed: {e}")),
    };

    // Per-tool tool_input parse failures: fail OPEN. The user may have a tool
    // warden doesn't recognize; we should not gate what we don't understand.
    let changes = match build_changes(&input.tool_name, &input.tool_input) {
        Ok(c) => c,
        Err(e) => {
            eprintln!(
                "warden: couldn't interpret tool_input for `{}`; allowing. {e:#}",
                input.tool_name
            );
            return Ok(());
        }
    };

    if changes.is_empty() {
        return Ok(()); // allow — nothing here to gate
    }

    let mut violations = Vec::new();
    for change in &changes {
        for rule in &rules {
            violations.extend(rule.check(change));
        }
    }

    let (suppressed, remaining) = partition_bypassed(violations);
    if !suppressed.is_empty() {
        append_audit(&suppressed);
    }

    if remaining.is_empty() {
        return Ok(());
    }

    let reason = format_violations(&remaining, "warden blocked this tool call");
    emit_deny(&reason)
}

/// Emit a PreToolUse deny via JSON stdout (Claude Code's structured format).
/// We exit 0 with a JSON body rather than exit 2, so we can carry a structured
/// reason and (later) `updatedInput` rewrites.
fn emit_deny(reason: &str) -> Result<()> {
    let response = serde_json::json!({
        "hookSpecificOutput": {
            "hookEventName": "PreToolUse",
            "permissionDecision": "deny",
            "permissionDecisionReason": reason,
        }
    });
    println!("{response}");
    Ok(())
}

fn build_changes(tool_name: &str, tool_input: &serde_json::Value) -> Result<Vec<Change>> {
    Ok(match tool_name {
        "Edit" => {
            let e: EditInput =
                serde_json::from_value(tool_input.clone()).context("parsing Edit tool_input")?;
            vec![Change {
                path: e.file_path,
                kind: ChangeKind::Modify {
                    old: e.old_string,
                    new: e.new_string,
                },
            }]
        }
        "Write" => {
            let w: WriteInput =
                serde_json::from_value(tool_input.clone()).context("parsing Write tool_input")?;
            vec![Change {
                path: w.file_path,
                kind: ChangeKind::Create { content: w.content },
            }]
        }
        "MultiEdit" => {
            let MultiEditInput { file_path, edits } = serde_json::from_value(tool_input.clone())
                .context("parsing MultiEdit tool_input")?;
            edits
                .into_iter()
                .map(|e| Change {
                    path: file_path.clone(),
                    kind: ChangeKind::Modify {
                        old: e.old_string,
                        new: e.new_string,
                    },
                })
                .collect()
        }
        "NotebookEdit" => {
            let n: NotebookEditInput = serde_json::from_value(tool_input.clone())
                .context("parsing NotebookEdit tool_input")?;
            vec![Change {
                path: n.notebook_path,
                kind: ChangeKind::Modify {
                    old: String::new(),
                    new: n.new_source,
                },
            }]
        }
        "Bash" | "PowerShell" => {
            let b: BashInput =
                serde_json::from_value(tool_input.clone()).context("parsing Bash tool_input")?;
            bash_changes(&b.command)
        }
        name if name.starts_with("mcp__") => mcp_changes(name, tool_input),
        // Read / Glob / Grep / WebFetch / etc. — not file mutations, allow.
        _ => Vec::new(),
    })
}

/// Coarse Bash analyzer: emit a path-only Change for every path-shaped token.
/// Catches the doctrine `> protected_path` / `sed -i protected_path` bypass class
/// for paths that appear literally in the command. Does NOT catch:
///   - obfuscated paths (`cd dir && sed -i ... file`)
///   - subshell / eval / `bash -c` indirection
///   - per/ruby/lua/node/python -e snippets (universally agreed unblockable)
///
/// The Stop-hook `warden check --diff` pass is the safety net for those.
fn bash_changes(cmd: &str) -> Vec<Change> {
    tokenize_command(cmd)
        .into_iter()
        .filter(|t| looks_like_path_token(t))
        .map(|t| Change {
            path: PathBuf::from(t),
            kind: ChangeKind::Modify {
                old: String::new(),
                new: String::new(),
            },
        })
        .collect()
}

/// Default policy for `mcp__*` tools: if the tool name reads as a write operation,
/// extract path-typed args from tool_input and gate them. Content-based rules
/// don't fire because we don't know the content shape for arbitrary MCP servers.
fn mcp_changes(name: &str, tool_input: &serde_json::Value) -> Vec<Change> {
    const WRITE_KEYWORDS: &[&str] = &[
        "write",
        "edit",
        "create",
        "delete",
        "remove",
        "move",
        "rename",
        "append",
        "overwrite",
        "patch",
        "modify",
        "put",
        "set",
    ];
    let lower = name.to_lowercase();
    if !WRITE_KEYWORDS.iter().any(|kw| lower.contains(kw)) {
        return Vec::new();
    }
    let mut changes = Vec::new();
    let scalar_keys = [
        "path",
        "file_path",
        "notebook_path",
        "filepath",
        "filename",
        "target",
        "destination",
    ];
    for key in scalar_keys {
        if let Some(p) = tool_input.get(key).and_then(|v| v.as_str()) {
            changes.push(Change {
                path: PathBuf::from(p),
                kind: ChangeKind::Modify {
                    old: String::new(),
                    new: String::new(),
                },
            });
        }
    }
    if let Some(arr) = tool_input.get("paths").and_then(|v| v.as_array()) {
        for v in arr {
            if let Some(p) = v.as_str() {
                changes.push(Change {
                    path: PathBuf::from(p),
                    kind: ChangeKind::Modify {
                        old: String::new(),
                        new: String::new(),
                    },
                });
            }
        }
    }
    changes
}

/// Quote-aware tokenizer. Treats single and double quotes as boundaries; does
/// not handle backslash escapes or backtick subshells.
fn tokenize_command(cmd: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut buf = String::new();
    let mut in_single = false;
    let mut in_double = false;
    for c in cmd.chars() {
        match c {
            '\'' if !in_double => in_single = !in_single,
            '"' if !in_single => in_double = !in_double,
            c if c.is_whitespace() && !in_single && !in_double => {
                if !buf.is_empty() {
                    tokens.push(std::mem::take(&mut buf));
                }
            }
            c => buf.push(c),
        }
    }
    if !buf.is_empty() {
        tokens.push(buf);
    }
    tokens
}

fn looks_like_path_token(s: &str) -> bool {
    if s.is_empty() {
        return false;
    }
    // Skip shell operators.
    if matches!(
        s.chars().next(),
        Some('>') | Some('<') | Some('|') | Some('&') | Some(';')
    ) {
        return false;
    }
    // Skip CLI flags.
    if s.starts_with('-') {
        return false;
    }
    s.contains('/') || s.contains('\\') || s.contains('.')
}

/// Partition violations by `WARDEN_BYPASS` (comma-separated rule names).
/// First half: suppressed (will be audit-logged). Second half: still active.
fn partition_bypassed(violations: Vec<Violation>) -> (Vec<Violation>, Vec<Violation>) {
    let bypass: HashSet<String> = std::env::var("WARDEN_BYPASS")
        .ok()
        .map(|s| {
            s.split(',')
                .map(|t| t.trim().to_string())
                .filter(|t| !t.is_empty())
                .collect()
        })
        .unwrap_or_default();
    if bypass.is_empty() {
        return (Vec::new(), violations);
    }
    violations
        .into_iter()
        .partition(|v| bypass.contains(v.rule))
}

/// Append bypassed violations to `.warden.audit` (JSON-lines). Best effort —
/// failures here don't affect the gate decision.
fn append_audit(suppressed: &[Violation]) {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let reason = std::env::var("WARDEN_BYPASS_REASON").ok();
    let path = std::env::current_dir()
        .map(|d| d.join(".warden.audit"))
        .unwrap_or_else(|_| PathBuf::from(".warden.audit"));
    let mut f = match std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        Ok(f) => f,
        Err(_) => return,
    };
    for v in suppressed {
        let entry = serde_json::json!({
            "ts": ts,
            "event": "bypass",
            "rule": v.rule,
            "path": v.path.to_string_lossy(),
            "message": v.message,
            "reason": reason,
        });
        let _ = writeln!(f, "{entry}");
    }
}
