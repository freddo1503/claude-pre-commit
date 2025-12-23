//! List validators command implementation

use anyhow::Result;
use claude_check_core::ValidatorRegistry;

pub fn list_validators_command() -> Result<i32> {
    println!("Available validators:\n");

    let mut registry = ValidatorRegistry::new();

    // Register all validators
    registry.register(Box::new(claude_check_skill::SkillValidator::new()));
    registry.register(Box::new(claude_check_json::JsonValidator::new()));
    registry.register(Box::new(claude_check_shell::ShellValidator::new()));
    registry.register(Box::new(claude_check_md::MarkdownValidator::new()));

    for validator in registry.validators() {
        let metadata = validator.metadata();
        println!("  {} - {}", metadata.name, metadata.description);
        println!("    Patterns: {}", metadata.file_patterns.join(", "));
        println!();
    }

    Ok(0)
}
