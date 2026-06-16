use clap::{Args, Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "warden", about = "Enforce HMP rules on file changes")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Run as a Claude Code PreToolUse hook.
    /// Reads tool-call JSON from stdin; writes a `permissionDecision` JSON to stdout.
    Hook(HookArgs),

    /// Scan files for HMP violations (pre-commit / CI / manual / Stop hook).
    Check(CheckArgs),

    /// Write a starter .warden.toml in the current directory.
    Init(InitArgs),
}

#[derive(Args)]
pub struct HookArgs {
    /// Path to warden config. Defaults to ./.warden.toml or ./warden.toml.
    #[arg(long)]
    pub config: Option<PathBuf>,
}

#[derive(Args)]
pub struct CheckArgs {
    /// Files to check. If empty (and --diff not set), falls back to staged files.
    pub paths: Vec<PathBuf>,

    #[arg(long)]
    pub config: Option<PathBuf>,

    /// Diff-aware scan: check what changed between the given git ref and the
    /// working tree. Use as the Stop-hook companion to PreToolUse, catching
    /// Bash-induced changes the PreToolUse hook never saw. Defaults to HEAD
    /// when passed without a value.
    #[arg(long, value_name = "REF", num_args = 0..=1, default_missing_value = "HEAD")]
    pub diff: Option<String>,
}

#[derive(Args)]
pub struct InitArgs {
    /// Overwrite an existing .warden.toml.
    #[arg(long)]
    pub force: bool,
}
