//! SKILL.md validator implementation

use claude_check_core::{Validator, ValidatorMetadata, ValidationResult};
use anyhow::Result;
use std::path::Path;

pub struct SkillValidator {
    max_name_length: usize,
    max_description_length: usize,
}

impl SkillValidator {
    pub fn new() -> Self {
        Self {
            max_name_length: 64,
            max_description_length: 1024,
        }
    }

    pub fn with_limits(max_name_length: usize, max_description_length: usize) -> Self {
        Self {
            max_name_length,
            max_description_length,
        }
    }
}

impl Default for SkillValidator {
    fn default() -> Self {
        Self::new()
    }
}

impl Validator for SkillValidator {
    fn can_validate(&self, file_path: &Path) -> bool {
        file_path.file_name() == Some(std::ffi::OsStr::new("SKILL.md"))
            && file_path.parent()
                .and_then(|p| p.parent())
                .and_then(|p| p.file_name())
                == Some(std::ffi::OsStr::new("skills"))
    }

    fn validate(&self, _file_path: &Path, _content: &str) -> Result<ValidationResult> {
        // TODO: Implement full SKILL.md validation
        Ok(ValidationResult::ok())
    }

    fn auto_fix(&self, _file_path: &Path, _content: &str) -> Result<Option<String>> {
        // TODO: Implement auto-fix
        Ok(None)
    }

    fn metadata(&self) -> ValidatorMetadata {
        ValidatorMetadata {
            name: "skill",
            description: "Validates SKILL.md files for Claude Code Agent Skills",
            file_patterns: vec!["**/skills/*/SKILL.md"],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn can_validate_agent_skill_roots() {
        let validator = SkillValidator::new();

        assert!(validator.can_validate(Path::new("skills/my-skill/SKILL.md")));
        assert!(validator.can_validate(Path::new(".claude/skills/test/SKILL.md")));
        assert!(validator.can_validate(Path::new(".agents/skills/tweetclaw/SKILL.md")));
        assert!(validator.can_validate(Path::new(".codex/skills/tweetclaw/SKILL.md")));
        assert!(!validator.can_validate(Path::new("SKILL.md")));
        assert!(!validator.can_validate(Path::new("docs/SKILL.md")));
    }
}
