//! JSON validator implementation

use claude_check_core::{Validator, ValidatorMetadata, ValidationResult};
use anyhow::Result;
use std::path::Path;

pub struct JsonValidator;

impl JsonValidator {
    pub fn new() -> Self {
        Self
    }
}

impl Default for JsonValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl Validator for JsonValidator {
    fn can_validate(&self, file_path: &Path) -> bool {
        file_path.extension() == Some(std::ffi::OsStr::new("json"))
    }

    fn validate(&self, _file_path: &Path, _content: &str) -> Result<ValidationResult> {
        // TODO: Implement JSON validation
        Ok(ValidationResult::ok())
    }

    fn auto_fix(&self, _file_path: &Path, _content: &str) -> Result<Option<String>> {
        // TODO: Implement auto-fix
        Ok(None)
    }

    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: "json",
            description: "Validates JSON configuration files",
            file_patterns: vec!["**/*.json"],
        }
    }
}
