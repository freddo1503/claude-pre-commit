//! Configuration management for claude-check

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::diagnostic::Severity;
use crate::discovery::DiscoveryScope;

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: GeneralConfig,
    pub discovery: DiscoveryConfig,
    pub validators: ValidatorsConfig,
    pub output: OutputConfig,
    pub rules: RulesConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralConfig {
    /// Minimum severity to report (error, warning, info)
    pub severity: Severity,
    /// Auto-fix by default
    pub auto_fix: bool,
    /// Allow warnings (don't fail on warnings)
    pub allow_warnings: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DiscoveryConfig {
    /// Search scope (global, local, both, git)
    pub scope: String,
    /// Additional patterns to include
    pub include_patterns: Vec<String>,
    /// Patterns to exclude
    pub exclude_patterns: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ValidatorsConfig {
    pub skill: SkillValidatorConfig,
    pub json: JsonValidatorConfig,
    pub shell: ShellValidatorConfig,
    pub markdown: MarkdownValidatorConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct SkillValidatorConfig {
    pub enabled: bool,
    pub max_name_length: usize,
    pub max_description_length: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct JsonValidatorConfig {
    pub enabled: bool,
    pub validate_schemas: bool,
    pub format_style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ShellValidatorConfig {
    pub enabled: bool,
    pub check_security: bool,
    pub require_shellcheck: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct MarkdownValidatorConfig {
    pub enabled: bool,
    pub style: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct OutputConfig {
    /// Output format (text, json, github)
    pub format: String,
    /// Use colors in output
    pub colors: bool,
    /// Verbose output
    pub verbose: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct RulesConfig {
    /// Disabled rule codes
    pub disabled: HashSet<String>,
    /// Per-rule configuration
    #[serde(flatten)]
    pub rule_settings: HashMap<String, RuleSetting>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleSetting {
    pub severity: Option<Severity>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralConfig::default(),
            discovery: DiscoveryConfig::default(),
            validators: ValidatorsConfig::default(),
            output: OutputConfig::default(),
            rules: RulesConfig::default(),
        }
    }
}

impl Default for GeneralConfig {
    fn default() -> Self {
        Self {
            severity: Severity::Warning,
            auto_fix: false,
            allow_warnings: false,
        }
    }
}

impl Default for DiscoveryConfig {
    fn default() -> Self {
        Self {
            scope: "both".to_string(),
            include_patterns: Vec::new(),
            exclude_patterns: vec![
                "**/node_modules/**".to_string(),
                "**/.venv/**".to_string(),
                "**/__pycache__/**".to_string(),
            ],
        }
    }
}

impl Default for ValidatorsConfig {
    fn default() -> Self {
        Self {
            skill: SkillValidatorConfig::default(),
            json: JsonValidatorConfig::default(),
            shell: ShellValidatorConfig::default(),
            markdown: MarkdownValidatorConfig::default(),
        }
    }
}

impl Default for SkillValidatorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            max_name_length: 64,
            max_description_length: 1024,
        }
    }
}

impl Default for JsonValidatorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            validate_schemas: true,
            format_style: "prettier".to_string(),
        }
    }
}

impl Default for ShellValidatorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            check_security: true,
            require_shellcheck: false,
        }
    }
}

impl Default for MarkdownValidatorConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            style: "commonmark".to_string(),
        }
    }
}

impl Default for OutputConfig {
    fn default() -> Self {
        Self {
            format: "text".to_string(),
            colors: true,
            verbose: false,
        }
    }
}

impl Default for RulesConfig {
    fn default() -> Self {
        Self {
            disabled: HashSet::new(),
            rule_settings: HashMap::new(),
        }
    }
}

impl Config {
    /// Load configuration from file
    pub fn from_file(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        let config: Config = toml::from_str(&content)
            .with_context(|| format!("Failed to parse config file: {}", path.display()))?;

        Ok(config)
    }

    /// Find and load configuration file
    ///
    /// Searches in order:
    /// 1. .claude-check.toml (current dir)
    /// 2. .claude/claude-check.toml (current dir)
    /// 3. ~/.claude/claude-check.toml
    /// 4. ~/.config/claude-check/config.toml
    pub fn load() -> Result<Self> {
        let search_paths = [
            PathBuf::from(".claude-check.toml"),
            PathBuf::from(".claude/claude-check.toml"),
            dirs::home_dir()
                .map(|h| h.join(".claude/claude-check.toml"))
                .unwrap_or_default(),
            dirs::config_dir()
                .map(|c| c.join("claude-check/config.toml"))
                .unwrap_or_default(),
        ];

        for path in &search_paths {
            if path.exists() {
                return Self::from_file(path);
            }
        }

        // No config file found, use defaults
        Ok(Self::default())
    }

    /// Parse scope from string
    pub fn parse_scope(&self) -> DiscoveryScope {
        match self.discovery.scope.as_str() {
            "global" => DiscoveryScope::Global,
            "local" => DiscoveryScope::Local,
            "git" => DiscoveryScope::Git,
            _ => DiscoveryScope::Both,
        }
    }
}
