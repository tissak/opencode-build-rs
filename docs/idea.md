# OpenCode Config Builder - Product Requirements Document

## Overview

A Rust CLI tool that manages OpenCode configurations through filesystem-based templates. The tool maintains a master configuration repository at `~/.config/opencode-builder/` and generates project-specific `.openconfig` folders by combining selected components.

## Target Users

Developers who:
- Work across multiple projects with different OpenCode configurations
- Want version-controlled, portable OpenCode setups
- Need to validate configuration consistency before running OpenCode

## Architecture

### Master Configuration Structure
```
~/.config/opencode-builder/
├── agents/                  # OpenCode agent definition files
│   ├── code-reviewer.jsonc
│   └── debugger.jsonc
├── mcps/                    # MCP server configurations
│   ├── filesystem.jsonc
│   └── brave-search.jsonc
├── tools/                   # OpenCode tool definitions
│   ├── bash.jsonc
│   └── browser.jsonc
└── templates/               # Config-build files
    ├── minimal.jsonc
    └── full-stack.jsonc
```

### Config-Build File Format
Template files specify which components to include:
```jsonc
{
  "agents": ["code-reviewer", "debugger"],
  "mcps": ["filesystem", "brave-search"],
  "tools": ["bash", "browser"],
  "config": {
    // General OpenCode settings to merge
  }
}
```

### Output Structure
```
<output-folder>/.openconfig/
├── openconfig.jsonc         # Merged configuration
├── agents/                  # Copied agent files
└── ...                      # Additional files as needed
```

## Command Specification

### `init`
**Purpose**: Create master configuration folder structure

**Syntax**: `opencode-builder init`

**Behavior**:
- Creates `~/.config/opencode-builder/` with subdirectories
- Populates with example stub files
- Reports success/failure

**Exit codes**:
- 0: Success
- 1: Folder already exists
- 2: Permission denied

---

### `new`
**Purpose**: Create stub files for new components

**Syntax**: 
```bash
opencode-builder new agent <name>
opencode-builder new mcp <name>
opencode-builder new tool <name>
opencode-builder new template <name>
```

**Behavior**:
- Creates appropriately formatted stub file in master config
- Agent stubs use OpenCode agent file structure
- MCP/tool stubs include basic JSON schema
- Template stubs include empty component arrays
- Reports file location after creation

**Exit codes**:
- 0: Success
- 1: File already exists
- 2: Invalid name (special characters, etc.)

---

### `list`
**Purpose**: Show available components in master config

**Syntax**:
```bash
opencode-builder list agents
opencode-builder list mcps
opencode-builder list tools
opencode-builder list templates
```

**Behavior**:
- Displays component names from specified directory
- Shows file modification dates
- Indicates if files have validation issues (warning icon)

**Output format**:
```
Agents:
  code-reviewer     (modified: 2025-01-15)
  debugger ⚠       (modified: 2025-01-10)

2 agents found
```

---

### `validate`
**Purpose**: Check configuration consistency

**Syntax**:
```bash
opencode-builder validate master           # Check all master config files
opencode-builder validate template <name>  # Check specific template dependencies
```

**Behavior - Master validation**:
- Parses all JSON/JSONC files for syntax errors
- Reports malformed files

**Behavior - Template validation**:
- Checks referenced agents/mcps/tools exist in master config
- Reports missing dependencies
- Warns about unused components in master config
- Displays warnings but returns exit code 0

**Output format**:
```
Validating template: full-stack

✓ Agents: 2/2 found
✓ MCPs: 3/3 found
✗ Tools: 1/2 found
  - Missing: custom-debugger

Warnings:
  - Agent 'code-reviewer' requires MCP 'github' (not in template)

Validation completed with 1 error, 1 warning
```

**Exit codes**:
- 0: Validation passed (warnings allowed)
- 1: Syntax errors in files
- 2: Missing dependencies

---

### `build`
**Purpose**: Generate OpenCode configuration from template

**Syntax**:
```bash
opencode-builder build <template> [output-folder]
opencode-builder build <template> --force [output-folder]
opencode-builder build <template> --force --no-backup [output-folder]
```

**Arguments**:
- `template`: Name of template file (without .jsonc extension)
- `output-folder`: Target directory (defaults to current directory)

**Flags**:
- `--force`: Overwrite existing .openconfig folder
- `--no-backup`: Skip backup creation (requires --force)

**Behavior - Default (no force)**:
- Checks if `<output-folder>/.openconfig/` exists
- Exits with error if folder exists
- Creates `.openconfig/` directory
- Copies agent files from master config
- Merges MCP configurations into openconfig.jsonc
- Merges tool configurations into openconfig.jsonc
- Merges general config settings from template
- Reports files created

**Behavior - With --force**:
- Creates `.openconfig.backup-<timestamp>/` copy of existing folder
- Proceeds with build
- Reports backup location

**Behavior - With --force --no-backup**:
- Deletes existing `.openconfig/` folder
- Proceeds with build
- Warns about deletion

**Incremental update detection**:
- Compares file modification timestamps (phase 1 implementation)
- Only copies changed files
- Reports which files were updated vs. skipped

**Exit codes**:
- 0: Success
- 1: Template not found
- 2: Output folder exists (without --force)
- 3: Referenced files missing from master config
- 4: File write permissions denied

---

## File Formats

### Agent Files
Standard OpenCode agent format (copied directly to output)

### MCP Server Files
```jsonc
{
  "name": "filesystem",
  "command": "npx",
  "args": ["-y", "@modelcontextprotocol/server-filesystem", "/path/to/allowed/files"]
}
```

### Tool Files
```jsonc
{
  "name": "bash",
  "type": "bash_tool",
  // OpenCode-specific tool configuration
}
```

### Template Files
```jsonc
{
  "agents": ["agent-name"],
  "mcps": ["mcp-name"],
  "tools": ["tool-name"],
  "config": {
    // Additional openconfig.jsonc settings
  }
}
```

## MVP Feature Set

### Phase 1 (MVP)
- [x] Command structure defined
- [x] `init` command
- [x] `new` command (all types)
- [x] `list` command
- [ ] `validate` command (both modes)
- [ ] `build` command with backup logic
- [ ] Basic timestamp-based change detection

### Future Enhancements
- [ ] Hash-based change detection for accuracy
- [ ] Interactive template builder
- [ ] Config diffing between templates
- [ ] Import existing .openconfig into master config
- [ ] Template inheritance/composition

## Open Questions

**Merge conflict resolution**: When multiple MCP server files define the same server name, should build:
- A) Error and require user to fix
- B) Use first occurrence
- C) Use last occurrence

**Validation depth**: Should validate check if MCP commands are actually installed on system, or just file existence?

**Error recovery**: If build partially completes then fails, should it clean up partial output or leave for debugging?
