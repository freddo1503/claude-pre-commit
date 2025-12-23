//! Diagnostic types for validation results

use std::path::PathBuf;
use serde::{Deserialize, Serialize};

/// Severity level of a diagnostic
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// Location in a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Location {
    pub line: usize,
    pub column: usize,
    pub span: Option<(usize, usize)>,
}

/// A single diagnostic message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub file_path: PathBuf,
    pub location: Option<Location>,
    pub code: String,
    pub suggestion: Option<String>,
    pub auto_fixable: bool,
}

impl Diagnostic {
    pub fn error(
        file_path: PathBuf,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
            file_path,
            location: None,
            code: code.into(),
            suggestion: None,
            auto_fixable: false,
        }
    }

    pub fn warning(
        file_path: PathBuf,
        code: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            severity: Severity::Warning,
            message: message.into(),
            file_path,
            location: None,
            code: code.into(),
            suggestion: None,
            auto_fixable: false,
        }
    }

    pub fn with_location(mut self, line: usize, column: usize) -> Self {
        self.location = Some(Location {
            line,
            column,
            span: None,
        });
        self
    }

    pub fn with_suggestion(mut self, suggestion: impl Into<String>) -> Self {
        self.suggestion = Some(suggestion.into());
        self
    }

    pub fn with_auto_fix(mut self) -> Self {
        self.auto_fixable = true;
        self
    }
}

/// Result of a validation check
#[derive(Debug, Clone)]
pub struct ValidationResult {
    pub diagnostics: Vec<Diagnostic>,
    pub auto_fix: Option<AutoFix>,
}

impl ValidationResult {
    pub fn ok() -> Self {
        Self {
            diagnostics: Vec::new(),
            auto_fix: None,
        }
    }

    pub fn with_diagnostics(diagnostics: Vec<Diagnostic>) -> Self {
        Self {
            diagnostics,
            auto_fix: None,
        }
    }

    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(|d| d.severity == Severity::Error)
    }

    pub fn has_warnings(&self) -> bool {
        self.diagnostics.iter().any(|d| d.severity == Severity::Warning)
    }
}

/// Auto-fix operation
#[derive(Debug, Clone)]
pub struct AutoFix {
    pub description: String,
    pub changes: Vec<FileChange>,
}

/// A change to a file
#[derive(Debug, Clone)]
pub struct FileChange {
    pub file_path: PathBuf,
    pub original_content: String,
    pub new_content: String,
}

impl FileChange {
    pub fn new(file_path: PathBuf, original_content: String, new_content: String) -> Self {
        Self {
            file_path,
            original_content,
            new_content,
        }
    }
}
