use std::collections::HashSet;
use std::sync::OnceLock;

use regex::RegexSet;

use super::{Change, ChangeKind, Rule, Violation};
use crate::config::SecretsConfig;

const PATTERNS: &[(&str, &str)] = &[
    ("AWS access key", r"AKIA[0-9A-Z]{16}"),
    ("GitHub token", r"gh[pousr]_[A-Za-z0-9]{36,}"),
    ("PEM private key", r"-----BEGIN [A-Z ]*PRIVATE KEY-----"),
    ("Slack token", r"xox[abpr]-[0-9A-Za-z-]{10,}"),
];

fn regex_set() -> &'static RegexSet {
    static SET: OnceLock<RegexSet> = OnceLock::new();
    SET.get_or_init(|| {
        RegexSet::new(PATTERNS.iter().map(|(_, p)| *p))
            .expect("built-in secret patterns must compile")
    })
}

pub struct Secrets;

impl Secrets {
    pub fn new(_config: &SecretsConfig) -> Self {
        Self
    }
}

impl Rule for Secrets {
    fn name(&self) -> &'static str {
        "secrets"
    }

    fn check(&self, change: &Change) -> Vec<Violation> {
        // Scan only added lines so pre-existing committed secrets don't re-flag on
        // every edit. For Create, every line is "added".
        let lines_to_scan: Vec<(usize, &str)> = match &change.kind {
            ChangeKind::Create { content } => content.lines().enumerate().collect(),
            ChangeKind::Modify { old, new } => {
                let old_lines: HashSet<&str> = old.lines().collect();
                new.lines()
                    .enumerate()
                    .filter(|(_, l)| !old_lines.contains(l))
                    .collect()
            }
            ChangeKind::Delete => return Vec::new(),
        };

        let set = regex_set();
        let mut violations = Vec::new();
        for (i, line) in lines_to_scan {
            for idx in set.matches(line).into_iter() {
                let (label, _) = PATTERNS[idx];
                violations.push(Violation {
                    rule: self.name(),
                    path: change.path.clone(),
                    message: format!(
                        "line {}: looks like a committed secret ({label}). Move to a secret store and rotate the exposed value.",
                        i + 1
                    ),
                });
            }
        }
        violations
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn rule() -> Secrets {
        Secrets::new(&SecretsConfig::default())
    }

    #[test]
    fn aws_key_detected_on_create() {
        let change = Change {
            path: PathBuf::from("foo.rs"),
            kind: ChangeKind::Create {
                content: r#"let k = "AKIAIOSFODNN7EXAMPLE";"#.into(),
            },
        };
        let v = rule().check(&change);
        assert_eq!(v.len(), 1);
        assert!(v[0].message.contains("AWS"));
    }

    #[test]
    fn github_token_detected() {
        let change = Change {
            path: PathBuf::from("foo.rs"),
            kind: ChangeKind::Create {
                content: "ghp_1234567890123456789012345678901234567890".into(),
            },
        };
        assert_eq!(rule().check(&change).len(), 1);
    }

    #[test]
    fn pem_key_detected() {
        let change = Change {
            path: PathBuf::from("foo.rs"),
            kind: ChangeKind::Create {
                content: "-----BEGIN RSA PRIVATE KEY-----\n...".into(),
            },
        };
        assert_eq!(rule().check(&change).len(), 1);
    }

    #[test]
    fn benign_content_passes() {
        let change = Change {
            path: PathBuf::from("foo.rs"),
            kind: ChangeKind::Create {
                content: "fn main() { println!(\"hi\"); }\n".into(),
            },
        };
        assert_eq!(rule().check(&change).len(), 0);
    }

    #[test]
    fn modify_with_unchanged_secret_line_does_not_reflag() {
        let secret = r#"let k = "AKIAIOSFODNN7EXAMPLE";"#;
        let change = Change {
            path: PathBuf::from("foo.rs"),
            kind: ChangeKind::Modify {
                old: secret.into(),
                new: secret.into(),
            },
        };
        assert_eq!(rule().check(&change).len(), 0);
    }

    #[test]
    fn modify_with_newly_added_secret_blocks() {
        let change = Change {
            path: PathBuf::from("foo.rs"),
            kind: ChangeKind::Modify {
                old: "// nothing\n".into(),
                new: "// nothing\nlet k = \"AKIAIOSFODNN7EXAMPLE\";\n".into(),
            },
        };
        assert_eq!(rule().check(&change).len(), 1);
    }
}
