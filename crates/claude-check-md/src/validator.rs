//! Markdown validator implementation

use claude_check_core::{Validator, ValidatorMetadata, ValidationResult};
use anyhow::Result;
use std::path::Path;

pub struct MarkdownValidator;

impl MarkdownValidator {
    pub fn new() -> Self {
        Self
    }
}

impl Default for MarkdownValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl Validator for MarkdownValidator {
    fn can_validate(&self, file_path: &Path) -> bool {
        matches!(
            file_path.file_name(),
            Some(name) if name == "claude.md" || name == "CLAUDE.md"
        ) || (file_path.extension() == Some(std::ffi::OsStr::new("md"))
            && file_path.file_name() != Some(std::ffi::OsStr::new("SKILL.md")))
    }

    fn validate(&self, _file_path: &Path, _content: &str) -> Result<ValidationResult> {
        // TODO: Implement markdown validation
        Ok(ValidationResult::ok())
    }

    fn auto_fix(&self, _file_path: &Path, _content: &str) -> Result<Option<String>> {
        // TODO: Implement auto-fix
        Ok(None)
    }

    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: "markdown",
            description: "Validates Markdown documentation files",
            file_patterns: vec!["**/*.md", "**/claude.md", "**/CLAUDE.md"],
        }
    }
}
