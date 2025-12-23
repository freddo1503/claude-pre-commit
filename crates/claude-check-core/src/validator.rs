//! Core validator trait and metadata

use crate::diagnostic::ValidationResult;
use anyhow::Result;
use std::path::Path;

/// Metadata about a validator
#[derive(Debug, Clone)]
pub struct ValidatorMetadata {
    pub name: &'static str,
    pub description: &'static str,
    pub file_patterns: Vec<&'static str>,
}

/// Main validator trait
///
/// Validators implement this trait to check specific file types
/// for correctness, style, and best practices.
pub trait Validator: Send + Sync {
    /// Check if this validator can handle the given file
    fn can_validate(&self, file_path: &Path) -> bool;

    /// Validate the file contents
    fn validate(&self, file_path: &Path, content: &str) -> Result<ValidationResult>;

    /// Attempt to auto-fix the file contents
    ///
    /// Returns Some(fixed_content) if fixes were applied, None otherwise
    fn auto_fix(&self, file_path: &Path, content: &str) -> Result<Option<String>>;

    /// Get validator metadata
    fn metadata(&self) -> ValidatorMetadata;
}
