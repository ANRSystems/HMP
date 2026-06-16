mod check;
mod cli;
mod config;
mod hook;
mod rules;

use anyhow::Result;
use clap::Parser;

fn main() -> Result<()> {
    let cli = cli::Cli::parse();
    match cli.command {
        cli::Command::Hook(args) => hook::run(args),
        cli::Command::Check(args) => check::run(args),
        cli::Command::Init(args) => config::init(args),
    }
}
