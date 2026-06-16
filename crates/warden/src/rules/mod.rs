use std::path::{Path, PathBuf};

pub mod do_not_change;
pub mod experiments_isolation;
pub mod secrets;

/// A proposed file change. Rules inspect these and report violations.
#[derive(Debug, Clone)]
pub struct Change {
    pub path: PathBuf,
    pub kind: ChangeKind,
}

#[derive(Debug, Clone)]
pub enum ChangeKind {
    Create {
        content: String,
    },
    Modify {
        old: String,
        new: String,
    },
    // Reserved for future diff-based check mode.
    #[allow(dead_code)]
    Delete,
}

#[derive(Debug, Clone)]
pub struct Violation {
    pub rule: &'static str,
    pub path: PathBuf,
    pub message: String,
}

/// Every warden rule implements this. Cheap to construct; called once per change.
pub trait Rule {
    fn name(&self) -> &'static str;
    fn check(&self, change: &Change) -> Vec<Violation>;
}

/// Build the set of enabled rules from config.
pub fn registry(config: &crate::config::Config) -> Vec<Box<dyn Rule>> {
    let mut rules: Vec<Box<dyn Rule>> = Vec::new();
    if config.rules.do_not_change {
        rules.push(Box::new(do_not_change::DoNotChange::new(
            &config.do_not_change,
        )));
    }
    if config.rules.experiments_isolation {
        rules.push(Box::new(experiments_isolation::ExperimentsIsolation::new(
            &config.experiments_isolation,
        )));
    }
    if config.rules.secrets {
        rules.push(Box::new(secrets::Secrets::new(&config.secrets)));
    }
    rules
}

/// Render a set of violations as a human-readable report.
/// Used by both `hook` (in JSON deny reason) and `check` (to stdout).
pub fn format_violations(violations: &[Violation], header: &str) -> String {
    let mut out = format!("{header}: {} violation(s).\n\n", violations.len());
    for v in violations {
        out.push_str(&format!(
            "  [{}] {}\n    {}\n\n",
            v.rule,
            v.path.display(),
            v.message
        ));
    }
    out
}

/// Resolve a path to its absolute, canonical form for comparison purposes.
///
/// Defense against symlink/`..` tricks (cf. CVE-2026-39861, Anthropic Filesystem
/// MCP `startsWith` bypass). Strategy:
///   1. Try `fs::canonicalize` (resolves symlinks, `..`, relative paths).
///   2. If the path doesn't exist (e.g. Write of a new file), canonicalize the
///      parent dir and re-join the file name.
///   3. Last resort: best-effort string normalization plus cwd prepend if relative.
///
/// Output uses forward slashes and strips the Windows `\\?\` UNC prefix so the
/// shape is stable across platforms.
pub(crate) fn resolve_path(p: &Path) -> PathBuf {
    if let Ok(canon) = std::fs::canonicalize(p) {
        return strip_unc(&canon);
    }
    if let (Some(parent), Some(name)) = (p.parent(), p.file_name()) {
        let to_canon = if parent.as_os_str().is_empty() {
            Path::new(".")
        } else {
            parent
        };
        if let Ok(canon_parent) = std::fs::canonicalize(to_canon) {
            return strip_unc(&canon_parent.join(name));
        }
    }
    // Last-ditch: string normalize, prepend cwd if still relative.
    let s: String = p.to_string_lossy().into_owned();
    let trimmed = s.strip_prefix("./").unwrap_or(&s).to_string();
    let normalized = PathBuf::from(trimmed.replace('\\', "/"));
    if normalized.is_relative()
        && let Ok(cwd) = std::env::current_dir()
    {
        return strip_unc(&cwd.join(&normalized));
    }
    normalized
}

fn strip_unc(p: &Path) -> PathBuf {
    let s: String = p.to_string_lossy().into_owned();
    let trimmed = s.strip_prefix(r"\\?\").unwrap_or(&s);
    PathBuf::from(trimmed.replace('\\', "/"))
}

/// Resolve `~/...` and `~` against the user's home dir. Returns `p` unchanged if
/// it doesn't start with `~`, or if the home dir can't be determined.
pub(crate) fn expand_tilde(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    let rest = match s.strip_prefix("~/") {
        Some(r) => r,
        None if s == "~" => "",
        None => return p.to_path_buf(),
    };
    let home = std::env::var("HOME")
        .ok()
        .or_else(|| std::env::var("USERPROFILE").ok());
    match home {
        Some(h) if rest.is_empty() => PathBuf::from(h),
        Some(h) => PathBuf::from(h).join(rest),
        None => p.to_path_buf(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expand_tilde_pass_through_for_non_tilde() {
        assert_eq!(
            expand_tilde(Path::new("/abs/path")),
            PathBuf::from("/abs/path")
        );
        assert_eq!(
            expand_tilde(Path::new("rel/path")),
            PathBuf::from("rel/path")
        );
        assert_eq!(expand_tilde(Path::new("")), PathBuf::from(""));
    }

    #[test]
    fn strip_unc_strips_windows_prefix() {
        let p = PathBuf::from(r"\\?\C:\foo\bar");
        let stripped = strip_unc(&p);
        assert_eq!(stripped, PathBuf::from("C:/foo/bar"));
    }

    #[test]
    fn resolve_path_existing_file_is_absolute() {
        // Cargo.toml exists in the warden crate dir, so resolve_path should
        // canonicalize. Result is an absolute path ending in Cargo.toml.
        let resolved = resolve_path(Path::new("Cargo.toml"));
        assert!(resolved.is_absolute(), "got {}", resolved.display());
        assert!(resolved.to_string_lossy().ends_with("Cargo.toml"));
    }
}
