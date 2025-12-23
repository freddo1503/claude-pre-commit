//! CLI argument parsing

use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "claude-check")]
#[command(author, version, about = "Pre-commit hook tool for validating Claude Code configuration files", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Validate Claude Code files
    Check {
        /// Files or directories to check
        #[arg(value_name = "FILES")]
        files: Vec<PathBuf>,

        /// Search scope (global, local, both, git)
        #[arg(long, default_value = "both")]
        scope: String,

        /// Minimum severity to report (error, warning, info)
        #[arg(long)]
        severity: Option<String>,

        /// Output format (text, json, github)
        #[arg(long, default_value = "text")]
        format: String,

        /// Auto-fix issues when possible
        #[arg(long)]
        auto_fix: bool,

        /// Allow warnings (exit 0 even with warnings)
        #[arg(long)]
        allow_warnings: bool,

        /// Custom config file path
        #[arg(long)]
        config: Option<PathBuf>,

        /// Disable colored output
        #[arg(long)]
        no_colors: bool,

        /// Verbose output
        #[arg(short, long)]
        verbose: bool,

        /// Quiet mode (only show errors)
        #[arg(short, long)]
        quiet: bool,
    },

    /// Auto-fix Claude Code files
    Fix {
        /// Files or directories to fix
        #[arg(value_name = "FILES")]
        files: Vec<PathBuf>,

        /// Search scope (global, local, both, git)
        #[arg(long, default_value = "both")]
        scope: String,

        /// Custom config file path
        #[arg(long)]
        config: Option<PathBuf>,

        /// Verbose output
        #[arg(short, long)]
        verbose: bool,
    },

    /// Install git pre-commit hook
    InstallHook {
        /// Repository path (default: current directory)
        #[arg(long)]
        repo_path: Option<PathBuf>,
    },

    /// List all available validators
    ListValidators,
}
