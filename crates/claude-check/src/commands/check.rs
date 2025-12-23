//! Check command implementation

use anyhow::Result;
use claude_check_core::{Config, DiscoveryScope, FileDiscovery, ValidatorRegistry};
use std::path::PathBuf;

pub struct CheckOptions {
    pub files: Vec<PathBuf>,
    pub scope: String,
    pub severity: Option<String>,
    pub format: String,
    pub auto_fix: bool,
    pub allow_warnings: bool,
    pub config_path: Option<PathBuf>,
    pub no_colors: bool,
    pub verbose: bool,
    pub quiet: bool,
}

pub fn check_command(opts: CheckOptions) -> Result<i32> {
    // Load configuration
    let config = if let Some(path) = opts.config_path {
        Config::from_file(&path)?
    } else {
        Config::load()?
    };

    // Parse scope
    let scope = match opts.scope.as_str() {
        "global" => DiscoveryScope::Global,
        "local" => DiscoveryScope::Local,
        "git" => DiscoveryScope::Git,
        _ => DiscoveryScope::Both,
    };

    // Discover files
    let discovery = FileDiscovery::new(scope);
    let files = if opts.files.is_empty() {
        discovery.find_all_files()?
    } else {
        opts.files.clone()
    };

    if opts.verbose {
        println!("Found {} files to check", files.len());
    }

    // Create validator registry
    let registry = create_registry(&config)?;

    let mut total_errors = 0;
    let mut total_warnings = 0;

    // Validate each file
    for file in &files {
        if !file.exists() {
            eprintln!("File not found: {}", file.display());
            continue;
        }

        let results = registry.validate_file(file)?;

        for result in results {
            for diagnostic in result.diagnostics {
                match diagnostic.severity {
                    claude_check_core::diagnostic::Severity::Error => total_errors += 1,
                    claude_check_core::diagnostic::Severity::Warning => total_warnings += 1,
                    _ => {}
                }

                if !opts.quiet {
                    println!(
                        "{:?}: {} - {} ({})",
                        diagnostic.severity, diagnostic.code, diagnostic.message, diagnostic.file_path.display()
                    );
                }
            }
        }
    }

    // Print summary
    if !opts.quiet {
        println!("\nSummary:");
        println!("  Files checked: {}", files.len());
        println!("  Errors: {}", total_errors);
        println!("  Warnings: {}", total_warnings);
    }

    // Determine exit code
    if total_errors > 0 {
        Ok(1) // Errors found
    } else if total_warnings > 0 && !opts.allow_warnings {
        Ok(1) // Warnings found and not allowed
    } else {
        Ok(0) // Success
    }
}

fn create_registry(_config: &Config) -> Result<ValidatorRegistry> {
    let mut registry = ValidatorRegistry::new();

    // Register all validators
    registry.register(Box::new(claude_check_skill::SkillValidator::new()));
    registry.register(Box::new(claude_check_json::JsonValidator::new()));
    registry.register(Box::new(claude_check_shell::ShellValidator::new()));
    registry.register(Box::new(claude_check_md::MarkdownValidator::new()));

    Ok(registry)
}
