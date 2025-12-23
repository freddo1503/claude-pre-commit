//! Core validation engine and traits for claude-check

pub mod validator;
pub mod registry;
pub mod discovery;
pub mod config;
pub mod diagnostic;

pub use validator::{Validator, ValidatorMetadata};
pub use diagnostic::{Diagnostic, Severity, Location, ValidationResult, AutoFix, FileChange};
pub use registry::ValidatorRegistry;
pub use discovery::{FileDiscovery, DiscoveryScope, FilePattern};
pub use config::Config;
