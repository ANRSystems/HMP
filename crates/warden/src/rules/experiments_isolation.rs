use std::path::{Path, PathBuf};

use super::{Change, ChangeKind, Rule, Violation, resolve_path};
use crate::config::ExperimentsIsolationConfig;

pub struct ExperimentsIsolation {
    production_roots: Vec<PathBuf>,
    experiment_names: Vec<String>,
}

impl ExperimentsIsolation {
    pub fn new(config: &ExperimentsIsolationConfig) -> Self {
        let production_roots: Vec<PathBuf> = config
            .production_roots
            .iter()
            .filter(|p| !p.as_os_str().is_empty())
            .map(|p| resolve_path(p))
            .collect();
        let experiment_names: Vec<String> = config
            .experiment_roots
            .iter()
            .filter_map(|p| last_segment(p))
            .collect();
        Self {
            production_roots,
            experiment_names,
        }
    }
}

impl Rule for ExperimentsIsolation {
    fn name(&self) -> &'static str {
        "experiments_isolation"
    }

    fn check(&self, change: &Change) -> Vec<Violation> {
        let target = resolve_path(&change.path);
        if !self.production_roots.iter().any(|r| target.starts_with(r)) {
            return Vec::new();
        }

        let content: &str = match &change.kind {
            ChangeKind::Create { content } => content,
            ChangeKind::Modify { new, .. } => new,
            ChangeKind::Delete => return Vec::new(),
        };

        let ext = change
            .path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");

        let patterns: Vec<String> = match ext {
            "rs" => self
                .experiment_names
                .iter()
                .flat_map(|n| {
                    [
                        format!("use {n}::"),
                        format!("use {n};"),
                        format!("mod {n};"),
                    ]
                })
                .collect(),
            "py" => self
                .experiment_names
                .iter()
                .flat_map(|n| [format!("from {n}"), format!("import {n}")])
                .collect(),
            "ts" | "tsx" | "js" | "jsx" | "mjs" | "cjs" => self
                .experiment_names
                .iter()
                .flat_map(|n| {
                    [
                        format!("from \"{n}/"),
                        format!("from '{n}/"),
                        format!("require(\"{n}/"),
                        format!("require('{n}/"),
                    ]
                })
                .collect(),
            _ => return Vec::new(),
        };

        // JS/TS imports take the form `import x from "experiments/..."` — the
        // pattern isn't at the start of the line. Use `contains` everywhere; false
        // positives in comments are tolerable since the violation message echoes
        // the offending line verbatim and a human reviews.
        let mut violations = Vec::new();
        for (i, line) in content.lines().enumerate() {
            for p in &patterns {
                if line.contains(p) {
                    violations.push(Violation {
                        rule: self.name(),
                        path: change.path.clone(),
                        message: format!(
                            "line {}: production code imports from experiment root: `{}`",
                            i + 1,
                            line.trim()
                        ),
                    });
                    break;
                }
            }
        }
        violations
    }
}

/// Last path segment, ignoring trailing slashes. `experiments/` → `experiments`.
fn last_segment(p: &Path) -> Option<String> {
    let s = p.to_string_lossy().replace('\\', "/");
    let trimmed = s.trim_end_matches('/');
    trimmed
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty())
        .map(String::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule() -> ExperimentsIsolation {
        ExperimentsIsolation::new(&ExperimentsIsolationConfig {
            production_roots: vec![PathBuf::from("crates")],
            experiment_roots: vec![PathBuf::from("experiments/")],
        })
    }

    #[test]
    fn rust_use_experiments_in_production_blocks() {
        let change = Change {
            path: PathBuf::from("crates/foo/src/main.rs"),
            kind: ChangeKind::Create {
                content: "use experiments::bad;\nfn main() {}\n".into(),
            },
        };
        let v = rule().check(&change);
        assert_eq!(v.len(), 1);
        assert!(v[0].message.contains("experiments::bad"));
    }

    #[test]
    fn python_import_experiments_in_production_blocks() {
        let change = Change {
            path: PathBuf::from("crates/foo/main.py"),
            kind: ChangeKind::Create {
                content: "from experiments import bad\n".into(),
            },
        };
        assert_eq!(rule().check(&change).len(), 1);
    }

    #[test]
    fn ts_import_from_experiments_in_production_blocks() {
        let change = Change {
            path: PathBuf::from("crates/foo/main.ts"),
            kind: ChangeKind::Create {
                content: "import x from \"experiments/bad\";\n".into(),
            },
        };
        assert_eq!(rule().check(&change).len(), 1);
    }

    #[test]
    fn import_outside_production_passes() {
        let change = Change {
            path: PathBuf::from("experiments/main.rs"),
            kind: ChangeKind::Create {
                content: "use experiments::bad;\n".into(),
            },
        };
        assert_eq!(rule().check(&change).len(), 0);
    }

    #[test]
    fn unknown_extension_passes() {
        let change = Change {
            path: PathBuf::from("crates/foo/main.txt"),
            kind: ChangeKind::Create {
                content: "use experiments::bad;\n".into(),
            },
        };
        assert_eq!(rule().check(&change).len(), 0);
    }

    #[test]
    fn last_segment_handles_trailing_slash() {
        assert_eq!(
            last_segment(Path::new("experiments/")),
            Some("experiments".to_string())
        );
        assert_eq!(last_segment(Path::new("foo/bar")), Some("bar".to_string()));
    }
}
