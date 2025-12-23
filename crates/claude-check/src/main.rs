//! Claude Code Pre-Commit Hook Tool
//!
//! A Rust-based pre-commit hook tool that validates and auto-fixes
//! Claude Code configuration files.

mod cli;
mod commands;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use commands::{check_command, fix_command, install_hook_command, list_validators_command};

fn main() -> Result<()> {
    let cli = Cli::parse();

    let exit_code = match cli.command {
        Commands::Check {
            files,
            scope,
            severity,
            format,
            auto_fix,
            allow_warnings,
            config,
            no_colors,
            verbose,
            quiet,
        } => {
            check_command(commands::check::CheckOptions {
                files,
                scope,
                severity,
                format,
                auto_fix,
                allow_warnings,
                config_path: config,
                no_colors,
                verbose,
                quiet,
            })?
        }

        Commands::Fix {
            files,
            scope,
            config,
            verbose,
        } => {
            fix_command(commands::fix::FixOptions {
                files,
                scope,
                config_path: config,
                verbose,
            })?
        }

        Commands::InstallHook { repo_path } => {
            install_hook_command(repo_path)?
        }

        Commands::ListValidators => {
            list_validators_command()?
        }
    };

    std::process::exit(exit_code);
}
