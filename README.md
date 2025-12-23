# claude-pre-commit

> **Experimental:** This repository is an experiment to lint `.claude` configuration files.

Pre-commit hook tool for validating Claude Code configuration files against official documentation rules.

## Overview

A Rust-based validation tool that checks Claude Code configuration files (SKILL.md, JSON configs, shell scripts, and markdown) for correctness and compliance with official Claude Code documentation standards.

## Features

- Validates SKILL.md files (YAML frontmatter + markdown)
- Validates JSON configuration files (settings.json, plugin.json, hooks.json, .mcp.json)
- Security checks for shell scripts
- Markdown validation
- Auto-fix support for common issues
- Multiple search scopes (global, local, both, git)
- Configurable validation rules
- Multiple output formats (text, JSON, GitHub Actions)

## Installation

### From Source

```bash
cargo install --path crates/claude-check
```

### Build from Repository

```bash
git clone https://github.com/freddo1503/claude-pre-commit
cd claude-pre-commit
cargo build --release
```

## Usage

### Check Files

```bash
# Check all Claude Code files
claude-check check

# Check specific scope
claude-check check --scope global
claude-check check --scope local
claude-check check --scope git

# Check specific files
claude-check check path/to/SKILL.md
```

### Auto-fix Issues

```bash
claude-check fix
claude-check fix --verbose
```

### Install Git Hook

```bash
claude-check install-hook
```

### List Validators

```bash
claude-check list-validators
```

## Configuration

Create `.claude-check.toml` in your project or `~/.claude/claude-check.toml`:

```toml
[general]
severity = "warning"
auto_fix = false
allow_warnings = false

[discovery]
scope = "both"
exclude_patterns = ["**/node_modules/**", "**/.venv/**"]

[validators.skill]
enabled = true
max_name_length = 64
max_description_length = 1024

[validators.json]
enabled = true
validate_schemas = true

[validators.shell]
enabled = true
check_security = true

[output]
format = "text"
colors = true
```

## Validation Rules

### SKILL.md Files

Based on [official Claude Code documentation](https://code.claude.com/docs/en/skills.md):

- Name must use kebab-case: `^[a-z0-9-]{1,64}$`
- Description max 1024 characters
- YAML frontmatter must start/end with `---`
- No tabs in YAML (spaces only)
- Optional `allowed-tools` array

Error codes: SKILL001-SKILL004

### JSON Configuration Files

- Validates against JSON Schema
- Enforces required fields
- Checks kebab-case naming
- Validates event names and types

Auto-fixes: formatting, indentation, trailing commas

### Shell Scripts

- Security checks: path traversal, command injection
- Best practices: proper quoting, shebang presence
- Static analysis only (no execution)

## Pre-commit Framework Integration

Add to `.pre-commit-config.yaml`:

```yaml
repos:
  - repo: https://github.com/freddo1503/claude-pre-commit
    rev: v0.1.0
    hooks:
      - id: claude-check
```

## CLI Options

### check

- `--scope <SCOPE>`: Search scope (global, local, both, git)
- `--severity <SEVERITY>`: Minimum severity (error, warning, info)
- `--format <FORMAT>`: Output format (text, json, github)
- `--auto-fix`: Auto-fix when possible
- `--allow-warnings`: Exit 0 with warnings
- `--config <PATH>`: Custom config file
- `--no-colors`: Disable colors
- `-v, --verbose`: Verbose output
- `-q, --quiet`: Quiet mode

### fix

- `--scope <SCOPE>`: Search scope
- `--config <PATH>`: Custom config file
- `-v, --verbose`: Verbose output

### install-hook

- `--repo-path <PATH>`: Repository path

## Exit Codes

- `0`: Success
- `1`: Validation errors
- `2`: Runtime error
- `3`: Configuration error

## Development Status

**Current:** v0.1.0 - Foundation complete

**Completed:**
- Cargo workspace structure
- Core validation engine
- Validator registry
- File discovery
- CLI implementation
- Configuration management

**In Progress:**
- SKILL.md validator
- JSON schema validation
- Shell script security analysis

**Planned:**
- Integration tests
- GitHub Actions CI/CD
- Full auto-fix implementation

## Architecture

```
claude-pre-commit/
├── crates/
│   ├── claude-check/          # CLI binary
│   ├── claude-check-core/     # Core engine
│   ├── claude-check-skill/    # SKILL.md validator
│   ├── claude-check-json/     # JSON validator
│   ├── claude-check-shell/    # Shell validator
│   ├── claude-check-md/       # Markdown validator
│   └── claude-check-git/      # Git integration
└── tests/
```

## Contributing

Contributions welcome. Please see CONTRIBUTING.md for guidelines.

## License

MIT License - see LICENSE for details.

## References

- [Claude Code Documentation](https://code.claude.com/docs)
- [SKILL.md Specification](https://code.claude.com/docs/en/skills.md)
- [Hooks Reference](https://code.claude.com/docs/en/hooks.md)
