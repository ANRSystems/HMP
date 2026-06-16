use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::{Path, PathBuf};

const DEFAULT_CONFIG_PATHS: &[&str] = &[".warden.toml", "warden.toml"];

#[derive(Debug, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub rules: RulesConfig,

    #[serde(default)]
    pub do_not_change: DoNotChangeConfig,

    #[serde(default)]
    pub experiments_isolation: ExperimentsIsolationConfig,

    #[serde(default)]
    pub secrets: SecretsConfig,
}

#[derive(Debug, Deserialize)]
pub struct RulesConfig {
    #[serde(default = "default_true")]
    pub do_not_change: bool,
    #[serde(default = "default_true")]
    pub experiments_isolation: bool,
    #[serde(default = "default_true")]
    pub secrets: bool,
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self {
            do_not_change: true,
            experiments_isolation: true,
            secrets: true,
        }
    }
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Deserialize, Default)]
pub struct DoNotChangeConfig {
    /// Files that must not be modified without explicit human approval.
    #[serde(default)]
    pub files: Vec<PathBuf>,
    /// Documents (e.g. llm_context/DO_NOT_CHANGE.md) to parse for additional paths.
    /// Convention: paths inside the source doc are wrapped in `backticks`.
    #[serde(default)]
    pub sources: Vec<PathBuf>,
}

#[derive(Debug, Deserialize, Default)]
pub struct ExperimentsIsolationConfig {
    #[serde(default)]
    pub production_roots: Vec<PathBuf>,
    #[serde(default)]
    pub experiment_roots: Vec<PathBuf>,
}

#[derive(Debug, Deserialize, Default)]
pub struct SecretsConfig {
    // No knobs yet — built-in detector set lives in rules::secrets.
}

impl Config {
    pub fn load(explicit: Option<&Path>) -> Result<Self> {
        let path = match explicit {
            Some(p) => Some(p.to_path_buf()),
            None => DEFAULT_CONFIG_PATHS
                .iter()
                .map(PathBuf::from)
                .find(|p| p.exists()),
        };
        match path {
            Some(p) => {
                let text = std::fs::read_to_string(&p)
                    .with_context(|| format!("reading config {}", p.display()))?;
                toml::from_str(&text).with_context(|| format!("parsing config {}", p.display()))
            }
            None => Ok(Self::default()),
        }
    }
}

const STARTER: &str = r#"# warden configuration
# Each rule can be toggled on/off here; per-rule sections configure the rule.

[rules]
do_not_change = true
experiments_isolation = true
secrets = true

[do_not_change]
# Files warden must protect from edits without explicit human approval.
files = [
  "llm_context/DO_NOT_CHANGE.md",
]
# Documents to parse for *additional* protected paths.
# Convention: paths wrapped in `backticks` inside the source doc are picked up.
sources = [
  "llm_context/DO_NOT_CHANGE.md",
]

[experiments_isolation]
# Code under these roots is "production" — it may not import from experiment_roots.
production_roots = ["crates/", "src/"]
experiment_roots = ["experiments/"]

[secrets]
# No knobs yet; uses built-in detectors.
"#;

pub fn init(args: crate::cli::InitArgs) -> Result<()> {
    let path = PathBuf::from(".warden.toml");
    if path.exists() && !args.force {
        anyhow::bail!(".warden.toml already exists. Use --force to overwrite.");
    }
    std::fs::write(&path, STARTER).context("writing .warden.toml")?;
    println!("Wrote {}", path.display());
    Ok(())
}
