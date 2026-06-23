//! File discovery for Claude Code configuration files

use anyhow::Result;
use std::path::{Path, PathBuf};
use ignore::WalkBuilder;

/// File pattern to search for
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FilePattern {
    /// **/skills/*/SKILL.md
    SkillManifest,
    /// **/settings.json
    SettingsJson,
    /// **/.claude-plugin/plugin.json
    PluginJson,
    /// **/hooks/hooks.json
    HooksJson,
    /// **/.mcp.json
    McpJson,
    /// **/claude.md or **/CLAUDE.md
    ClaudeMd,
    /// **/*.sh in hooks/
    ShellScript,
}

impl FilePattern {
    /// Check if a path matches this pattern
    pub fn matches(&self, path: &Path) -> bool {
        match self {
            Self::SkillManifest => {
                path.file_name() == Some(std::ffi::OsStr::new("SKILL.md"))
                    && path.parent()
                        .and_then(|p| p.parent())
                        .and_then(|p| p.file_name())
                        == Some(std::ffi::OsStr::new("skills"))
            }
            Self::SettingsJson => {
                path.file_name() == Some(std::ffi::OsStr::new("settings.json"))
            }
            Self::PluginJson => {
                path.file_name() == Some(std::ffi::OsStr::new("plugin.json"))
                    && path.parent()
                        .and_then(|p| p.file_name())
                        == Some(std::ffi::OsStr::new(".claude-plugin"))
            }
            Self::HooksJson => {
                path.file_name() == Some(std::ffi::OsStr::new("hooks.json"))
                    && path.parent()
                        .and_then(|p| p.file_name())
                        == Some(std::ffi::OsStr::new("hooks"))
            }
            Self::McpJson => {
                path.file_name() == Some(std::ffi::OsStr::new(".mcp.json"))
            }
            Self::ClaudeMd => {
                matches!(
                    path.file_name(),
                    Some(name) if name == "claude.md" || name == "CLAUDE.md"
                )
            }
            Self::ShellScript => {
                path.extension() == Some(std::ffi::OsStr::new("sh"))
                    && path.ancestors().any(|p| {
                        p.file_name() == Some(std::ffi::OsStr::new("hooks"))
                    })
            }
        }
    }
}

/// Scope for file discovery
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscoveryScope {
    /// Only ~/.claude
    Global,
    /// Only .claude in current project
    Local,
    /// Both global and local
    Both,
    /// Only files from git staging area
    Git,
}

/// File discovery engine
pub struct FileDiscovery {
    search_paths: Vec<PathBuf>,
    patterns: Vec<FilePattern>,
    scope: DiscoveryScope,
}

impl FileDiscovery {
    /// Create a new file discovery with given scope
    pub fn new(scope: DiscoveryScope) -> Self {
        let search_paths = match scope {
            DiscoveryScope::Global => vec![Self::global_claude_dir()],
            DiscoveryScope::Local => vec![std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))],
            DiscoveryScope::Both => vec![
                Self::global_claude_dir(),
                std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            ],
            DiscoveryScope::Git => vec![std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))],
        };

        Self {
            search_paths,
            patterns: vec![
                FilePattern::SkillManifest,
                FilePattern::SettingsJson,
                FilePattern::PluginJson,
                FilePattern::HooksJson,
                FilePattern::McpJson,
                FilePattern::ClaudeMd,
                FilePattern::ShellScript,
            ],
            scope,
        }
    }

    /// Get the global ~/.claude directory
    pub fn global_claude_dir() -> PathBuf {
        dirs::home_dir()
            .expect("Cannot find home directory")
            .join(".claude")
    }

    /// Find all files matching the configured patterns
    pub fn find_all_files(&self) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();

        for search_path in &self.search_paths {
            if !search_path.exists() {
                continue;
            }

            // Use ignore crate to respect .gitignore
            let walker = WalkBuilder::new(search_path)
                .hidden(false)  // Include hidden files (.claude directories)
                .git_ignore(true)
                .build();

            for entry in walker {
                let entry = entry?;
                let path = entry.path();

                if !path.is_file() {
                    continue;
                }

                // Check if any pattern matches
                if self.patterns.iter().any(|p| p.matches(path)) {
                    files.push(path.to_path_buf());
                }
            }
        }

        Ok(files)
    }

    /// Find files matching a specific pattern
    pub fn find_by_pattern(&self, pattern: FilePattern) -> Result<Vec<PathBuf>> {
        let mut files = Vec::new();

        for search_path in &self.search_paths {
            if !search_path.exists() {
                continue;
            }

            let walker = WalkBuilder::new(search_path)
                .hidden(false)
                .git_ignore(true)
                .build();

            for entry in walker {
                let entry = entry?;
                let path = entry.path();

                if path.is_file() && pattern.matches(path) {
                    files.push(path.to_path_buf());
                }
            }
        }

        Ok(files)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_skill_manifest_pattern() {
        let pattern = FilePattern::SkillManifest;
        assert!(pattern.matches(Path::new("skills/my-skill/SKILL.md")));
        assert!(pattern.matches(Path::new(".claude/skills/test/SKILL.md")));
        assert!(pattern.matches(Path::new(".agents/skills/tweetclaw/SKILL.md")));
        assert!(pattern.matches(Path::new(".codex/skills/tweetclaw/SKILL.md")));
        assert!(!pattern.matches(Path::new("SKILL.md")));
        assert!(!pattern.matches(Path::new("docs/SKILL.md")));
    }

    #[test]
    fn test_claude_md_pattern() {
        let pattern = FilePattern::ClaudeMd;
        assert!(pattern.matches(Path::new("claude.md")));
        assert!(pattern.matches(Path::new("CLAUDE.md")));
        assert!(pattern.matches(Path::new("project/claude.md")));
        assert!(!pattern.matches(Path::new("other.md")));
    }
}
