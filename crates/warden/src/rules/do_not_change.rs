use std::path::PathBuf;

use super::{Change, Rule, Violation, expand_tilde, resolve_path};
use crate::config::DoNotChangeConfig;

/// Files warden self-protects regardless of user config. Lets the agent's own
/// edits to warden's gate be blocked, defending against the
/// "agent rewrites the gate's own config" pattern (cf. Cursor CVE-2025-64110).
const DEFAULT_PROTECTED: &[&str] = &[
    ".warden.toml",
    "warden.toml",
    ".warden.audit",
    ".warden.lock",
    ".claude/settings.json",
    ".claude/settings.local.json",
    "~/.claude/settings.json",
    "~/.claude/settings.local.json",
];

pub struct DoNotChange {
    protected: Vec<PathBuf>,
}

impl DoNotChange {
    pub fn new(config: &DoNotChangeConfig) -> Self {
        let mut raw: Vec<PathBuf> = DEFAULT_PROTECTED
            .iter()
            .map(|s| expand_tilde(&PathBuf::from(s)))
            .collect();
        // The running warden binary itself: stops the agent from swapping or
        // editing it through warden's own gate.
        if let Ok(exe) = std::env::current_exe() {
            raw.push(exe);
        }
        raw.extend(config.files.iter().cloned());
        for source in &config.sources {
            if let Ok(text) = std::fs::read_to_string(source) {
                let stripped = strip_code_fences(&text);
                raw.extend(extract_paths_from_markdown(&stripped));
            }
        }
        let protected: Vec<PathBuf> = raw
            .into_iter()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| resolve_path(&p))
            .collect();
        Self { protected }
    }
}

impl Rule for DoNotChange {
    fn name(&self) -> &'static str {
        "do_not_change"
    }

    fn check(&self, change: &Change) -> Vec<Violation> {
        let target = resolve_path(&change.path);
        let mut violations = Vec::new();
        for p in &self.protected {
            if p.as_os_str().is_empty() {
                continue;
            }
            if target == *p || target.starts_with(p) {
                violations.push(Violation {
                    rule: self.name(),
                    path: change.path.clone(),
                    message: format!(
                        "matches DO_NOT_CHANGE entry `{}`. Edits require explicit human approval; set WARDEN_BYPASS=do_not_change (with WARDEN_BYPASS_REASON) to override.",
                        p.display()
                    ),
                });
                break;
            }
        }
        violations
    }
}

/// Strip ``` fenced code blocks from a markdown doc so their backtick fences
/// don't fool the inline-backtick extractor below.
fn strip_code_fences(text: &str) -> String {
    let mut out = String::new();
    let mut in_fence = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if !in_fence {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Convention: protected paths inside a source doc (e.g. DO_NOT_CHANGE.md) are
/// wrapped in inline backticks. Skips prose like "- public API schemas".
fn extract_paths_from_markdown(text: &str) -> Vec<PathBuf> {
    let mut paths = Vec::new();
    let mut buf = String::new();
    let mut inside = false;
    for c in text.chars() {
        if c == '`' {
            if inside && looks_like_path(&buf) {
                paths.push(PathBuf::from(&buf));
            }
            buf.clear();
            inside = !inside;
        } else if inside {
            buf.push(c);
        }
    }
    paths
}

fn looks_like_path(s: &str) -> bool {
    !s.is_empty() && !s.contains(' ') && (s.contains('/') || s.contains('.'))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::ChangeKind;

    fn mk_change(path: &str) -> Change {
        Change {
            path: PathBuf::from(path),
            kind: ChangeKind::Modify {
                old: String::new(),
                new: String::new(),
            },
        }
    }

    #[test]
    fn explicit_protected_path_blocks() {
        let cfg = DoNotChangeConfig {
            files: vec![PathBuf::from("warden_test_protected_dummy.md")],
            sources: vec![],
        };
        let rule = DoNotChange::new(&cfg);
        assert_eq!(
            rule.check(&mk_change("warden_test_protected_dummy.md"))
                .len(),
            1
        );
    }

    #[test]
    fn unrelated_path_passes() {
        let cfg = DoNotChangeConfig {
            files: vec![PathBuf::from("warden_test_protected_dummy.md")],
            sources: vec![],
        };
        let rule = DoNotChange::new(&cfg);
        assert_eq!(
            rule.check(&mk_change("warden_test_unrelated_dummy.md"))
                .len(),
            0
        );
    }

    #[test]
    fn default_protected_includes_warden_toml() {
        let cfg = DoNotChangeConfig::default();
        let rule = DoNotChange::new(&cfg);
        assert_eq!(rule.check(&mk_change(".warden.toml")).len(), 1);
    }

    #[test]
    fn empty_protected_entry_filtered() {
        let cfg = DoNotChangeConfig {
            files: vec![PathBuf::from(""), PathBuf::from("warden_test_x.md")],
            sources: vec![],
        };
        let rule = DoNotChange::new(&cfg);
        // The empty entry should be filtered; no spurious match on arbitrary path.
        assert_eq!(rule.check(&mk_change("totally/unrelated/file.rs")).len(), 0);
    }

    #[test]
    fn markdown_extraction_inline_backticks() {
        let md = "- public API schemas\n- `src/api/schema.rs` is protected\n- prose only\n";
        let paths = extract_paths_from_markdown(md);
        assert_eq!(paths, vec![PathBuf::from("src/api/schema.rs")]);
    }

    #[test]
    fn markdown_extraction_skips_prose_in_backticks() {
        let md = "- `not a path because spaces`\n- `real/path.rs`\n";
        let paths = extract_paths_from_markdown(md);
        assert_eq!(paths, vec![PathBuf::from("real/path.rs")]);
    }

    #[test]
    fn code_fences_stripped_before_extraction() {
        let md = "```\n`src/inside/fence.rs`\n```\nafter `src/outside.rs` after\n";
        let stripped = strip_code_fences(md);
        let paths = extract_paths_from_markdown(&stripped);
        assert_eq!(paths, vec![PathBuf::from("src/outside.rs")]);
    }

    #[test]
    fn looks_like_path_heuristic() {
        assert!(!looks_like_path(""));
        assert!(!looks_like_path("public API"));
        assert!(looks_like_path("src/foo.rs"));
        assert!(looks_like_path("MODULE_CONTRACTS.md"));
    }
}
