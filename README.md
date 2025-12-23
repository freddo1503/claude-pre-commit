# claude-check

> Pre-commit hook tool for validating Claude Code configuration files

`claude-check` is a Rust-based pre-commit hook tool that validates and auto-fixes Claude Code configuration files, including SKILL.md files, JSON configs, shell scripts, and markdown documentation.

## Features

✅ **Comprehensive Validation**
- SKILL.md files (YAML frontmatter + markdown)
- JSON configuration files (settings.json, plugin.json, hooks.json, .mcp.json)
- Shell scripts with security analysis
- Markdown documentation (claude.md files)

✅ **Smart Auto-fixing**
- Safe automatic fixes for formatting issues
- Kebab-case conversion for skill names
- JSON formatting and indentation
- Trailing whitespace removal

✅ **Flexible Integration**
- Standalone Git hooks
- Pre-commit framework compatible
- Multiple search scopes (global, local, both, git)

✅ **Clear Error Reports**
- Detailed diagnostics with file locations
- Actionable suggestions
- Multiple output formats (text, JSON, GitHub Actions)

## Installation

### From Source

```bash
cargo install --path crates/claude-check
```

### Build from Repository

```bash
git clone https://github.com/your-org/claude-check
cd claude-check
cargo build --release
./target/release/claude-check --help
```

## Quick Start

### Check Files

```bash
# Check all Claude Code files (global + local)
claude-check check

# Check only global ~/.claude files
claude-check check --scope global

# Check only local .claude files in current project
claude-check check --scope local

# Check staged files only (for git hooks)
claude-check check --scope git

# Check specific files
claude-check check ~/.claude/skills/my-skill/SKILL.md
```

### Auto-fix Issues

```bash
# Auto-fix files
claude-check fix

# Auto-fix with verbose output
claude-check fix --verbose
```

### Install Git Hook

```bash
# Install pre-commit hook in current repository
claude-check install-hook

# Install in a specific repository
claude-check install-hook --repo-path /path/to/repo
```

### List Validators

```bash
# Show all available validators
claude-check list-validators
```

## Architecture

`claude-check` uses a modular Cargo workspace architecture:

```
claude-check/
├── crates/
│   ├── claude-check/          # CLI binary
│   ├── claude-check-core/     # Core validation engine
│   ├── claude-check-skill/    # SKILL.md validator
│   ├── claude-check-json/     # JSON validator
│   ├── claude-check-shell/    # Shell script validator
│   ├── claude-check-md/       # Markdown validator
│   └── claude-check-git/      # Git integration
└── tests/
    ├── integration/
    └── fixtures/
```

## Validation Rules

### SKILL.md Files

Based on official [Claude Code documentation](https://code.claude.com/docs/en/skills.md):

- **Name**: Must use kebab-case (`^[a-z0-9-]{1,64}$`)
- **Description**: Max 1024 characters
- **YAML frontmatter**: Must start/end with `---`
- **No tabs**: YAML must use spaces only
- **Optional fields**: `allowed-tools` array

**Error Codes:**
- `SKILL001`: Invalid name format
- `SKILL002`: Missing required field
- `SKILL003`: Description too long
- `SKILL004`: Invalid YAML syntax

### JSON Configuration Files

- **settings.json**: Validates against JSON Schema
- **plugin.json**: Required fields, kebab-case names
- **hooks.json**: Event names, hook types
- **.mcp.json**: MCP server configuration

**Auto-fixes:**
- 2-space indentation
- Trailing comma removal
- Key sorting (optional)

### Shell Scripts

- **Security checks**: Path traversal, command injection
- **Best practices**: Proper quoting, shebang presence
- **Static analysis only** (no code execution)

## Configuration

Create `.claude-check.toml` in your project or `~/.claude/claude-check.toml`:

```toml
[general]
severity = "warning"      # Minimum severity: error, warning, info
auto_fix = false          # Auto-fix by default
allow_warnings = false    # Exit 0 with warnings

[discovery]
scope = "both"            # global, local, both, git
exclude_patterns = [
    "**/node_modules/**",
    "**/.venv/**",
]

[validators.skill]
enabled = true
max_name_length = 64
max_description_length = 1024

[validators.json]
enabled = true
validate_schemas = true
format_style = "prettier"

[validators.shell]
enabled = true
check_security = true

[output]
format = "text"           # text, json, github
colors = true
verbose = false
```

## Pre-commit Framework Integration

Add to `.pre-commit-config.yaml`:

```yaml
repos:
  - repo: https://github.com/your-org/claude-check
    rev: v0.1.0
    hooks:
      - id: claude-check
        name: Claude Code Validator
        language: rust
        files: \.(md|json|sh)$
```

## CLI Commands

### `claude-check check`

Validate Claude Code files.

**Options:**
- `--scope <SCOPE>`: Search scope (global, local, both, git)
- `--severity <SEVERITY>`: Minimum severity to report
- `--format <FORMAT>`: Output format (text, json, github)
- `--auto-fix`: Auto-fix issues when possible
- `--allow-warnings`: Exit 0 even with warnings
- `--config <PATH>`: Custom config file
- `--no-colors`: Disable colored output
- `-v, --verbose`: Verbose output
- `-q, --quiet`: Quiet mode (errors only)

### `claude-check fix`

Auto-fix Claude Code files.

**Options:**
- `--scope <SCOPE>`: Search scope
- `--config <PATH>`: Custom config file
- `-v, --verbose`: Verbose output

### `claude-check install-hook`

Install git pre-commit hook.

**Options:**
- `--repo-path <PATH>`: Repository path (default: current directory)

### `claude-check list-validators`

List all available validators.

## Exit Codes

- `0`: Success, no errors
- `1`: Validation errors found
- `2`: Runtime error (file not found, parsing failure)
- `3`: Configuration error

With `--allow-warnings`, warnings don't affect the exit code.

## Development Status

**Current Phase:** Foundation (v0.1.0)

✅ **Completed:**
- Cargo workspace structure (Rust edition 2024)
- Core validation engine and traits
- Validator registry system
- File discovery engine
- CLI with all commands
- Configuration management
- Stub validators for all file types

🚧 **In Progress:**
- SKILL.md validator implementation
- JSON schema validation
- Shell script security analysis
- Markdown validation

📋 **Planned:**
- Integration tests
- GitHub Actions CI/CD
- Auto-fix implementation
- Pre-commit hook installation

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

MIT License - see [LICENSE](LICENSE) for details.

## Acknowledgments

- Based on official [Claude Code documentation](https://code.claude.com/docs)
- Inspired by tools like `rustfmt`, `clippy`, and `pre-commit`

---

Built with ❤️ using Rust
