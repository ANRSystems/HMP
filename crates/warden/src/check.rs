use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{Context, Result};

use crate::cli::CheckArgs;
use crate::config::Config;
use crate::rules::{self, Change, ChangeKind, format_violations};

pub fn run(args: CheckArgs) -> Result<()> {
    let config = Config::load(args.config.as_deref())?;
    let rules = rules::registry(&config);

    let CheckArgs { paths, diff, .. } = args;

    let (file_list, diff_ref): (Vec<PathBuf>, Option<String>) = if !paths.is_empty() {
        (paths, None)
    } else if let Some(refspec) = diff {
        (diff_files(&refspec)?, Some(refspec))
    } else {
        (
            staged_files().context("listing staged files via git")?,
            None,
        )
    };

    if file_list.is_empty() {
        println!("warden: no files to check.");
        return Ok(());
    }

    let mut violations = Vec::new();
    for path in &file_list {
        let change = match build_check_change(path, diff_ref.as_deref()) {
            Some(c) => c,
            None => continue, // deleted, binary, or unreadable
        };


        for rule in &rules {
            violations.extend(rule.check(&change));
        }
    }

    if violations.is_empty() {
        println!("warden: no violations.");
        return Ok(());
    }

    println!(
        "{}",
        format_violations(&violations, "warden found violations")
    );
    std::process::exit(1);
}

/// Build a Change for `check`. In diff mode, compares the ref's blob to the
/// working tree (Modify). Otherwise treats the file as a fresh Create. The
/// Modify path is what makes the `secrets` rule scan only added lines instead
/// of re-flagging pre-existing committed secrets.
fn build_check_change(path: &Path, diff_ref: Option<&str>) -> Option<Change> {
    let new = std::fs::read_to_string(path).ok()?;
    match diff_ref {
        Some(r) => match git_show(r, path) {
            Some(old) => Some(Change {
                path: path.to_path_buf(),
                kind: ChangeKind::Modify { old, new },
            }),
            None => Some(Change {
                path: path.to_path_buf(),
                kind: ChangeKind::Create { content: new },
            }),
        },
        None => Some(Change {
            path: path.to_path_buf(),
            kind: ChangeKind::Create { content: new },
        }),
    }
}

fn staged_files() -> Result<Vec<PathBuf>> {
    let out = Command::new("git")
        .args(["diff", "--cached", "--name-only", "--diff-filter=ACMR"])
        .output()
        .context("running `git diff --cached`")?;
    if !out.status.success() {
        anyhow::bail!(
            "`git diff --cached` failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(parse_paths(&out.stdout))
}

fn diff_files(refspec: &str) -> Result<Vec<PathBuf>> {
    let out = Command::new("git")
        .args(["diff", refspec, "--name-only", "--diff-filter=ACMR"])
        .output()
        .with_context(|| format!("running `git diff {refspec}`"))?;
    if !out.status.success() {
        anyhow::bail!(
            "`git diff {refspec}` failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(parse_paths(&out.stdout))
}

fn git_show(refspec: &str, path: &Path) -> Option<String> {
    let spec = format!("{refspec}:{}", path.display());
    let out = Command::new("git").arg("show").arg(&spec).output().ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).into_owned())
}

fn parse_paths(bytes: &[u8]) -> Vec<PathBuf> {
    String::from_utf8_lossy(bytes)
        .lines()
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect()
}
