//! Validator registry for managing multiple validators

use crate::validator::Validator;
use crate::diagnostic::ValidationResult;
use anyhow::Result;
use std::path::Path;
use std::fs;

/// Registry of all available validators
pub struct ValidatorRegistry {
    validators: Vec<Box<dyn Validator>>,
}

impl ValidatorRegistry {
    /// Create a new empty registry
    pub fn new() -> Self {
        Self {
            validators: Vec::new(),
        }
    }

    /// Register a new validator
    pub fn register(&mut self, validator: Box<dyn Validator>) {
        self.validators.push(validator);
    }

    /// Find all validators that can handle a given file
    pub fn find_validators(&self, file_path: &Path) -> Vec<&dyn Validator> {
        self.validators
            .iter()
            .filter(|v| v.can_validate(file_path))
            .map(|v| v.as_ref())
            .collect()
    }

    /// Validate a single file with all applicable validators
    pub fn validate_file(&self, file_path: &Path) -> Result<Vec<ValidationResult>> {
        let content = fs::read_to_string(file_path)?;
        let validators = self.find_validators(file_path);

        validators
            .into_iter()
            .map(|v| v.validate(file_path, &content))
            .collect()
    }

    /// Get all registered validators
    pub fn validators(&self) -> &[Box<dyn Validator>] {
        &self.validators
    }
}

impl Default for ValidatorRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validator::ValidatorMetadata;
    use std::path::PathBuf;

    struct TestValidator;

    impl Validator for TestValidator {
        fn can_validate(&self, file_path: &Path) -> bool {
            file_path.extension().and_then(|s| s.to_str()) == Some("test")
        }

        fn validate(&self, _file_path: &Path, _content: &str) -> Result<ValidationResult> {
            Ok(ValidationResult::ok())
        }

        fn auto_fix(&self, _file_path: &Path, _content: &str) -> Result<Option<String>> {
            Ok(None)
        }

        fn metadata(&self) -> ValidatorMetadata {
            ValidatorMetadata {
                name: "test",
                description: "Test validator",
                file_patterns: vec!["*.test"],
            }
        }
    }

    #[test]
    fn test_registry() {
        let mut registry = ValidatorRegistry::new();
        registry.register(Box::new(TestValidator));

        let validators = registry.find_validators(Path::new("file.test"));
        assert_eq!(validators.len(), 1);

        let validators = registry.find_validators(Path::new("file.txt"));
        assert_eq!(validators.len(), 0);
    }
}
