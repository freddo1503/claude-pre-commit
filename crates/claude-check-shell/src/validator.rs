//! Shell script validator implementation

use claude_check_core::{Validator, ValidatorMetadata, ValidationResult};
use anyhow::Result;
use std::path::Path;

pub struct ShellValidator;

impl ShellValidator {
    pub fn new() -> Self {
        Self
    }
}

impl Default for ShellValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl Validator for ShellValidator {
    fn can_validate(&self, file_path: &Path) -> bool {
        file_path.extension() == Some(std::ffi::OsStr::new("sh"))
    }

    fn validate(&self, _file_path: &Path, _content: &str) -> Result<ValidationResult> {
        // TODO: Implement shell script validation
        Ok(ValidationResult::ok())
    }

    fn auto_fix(&self, _file_path: &Path, _content: &str) -> Result<Option<String>> {
        // TODO: Implement auto-fix (if safe)
        Ok(None)
    }

    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: "shell",
            description: "Validates shell scripts with security checks",
            file_patterns: vec!["**/*.sh"],
        }
    }
}
