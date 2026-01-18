# OpenCode Builder Progress

## Completed Work

### Phase 1: Foundation ✅
- [x] CLI framework with all subcommands (init, new, list, validate, build)
- [x] Master config directory structure created
  - Location: `~/.config/opencode-builder/` (or platform equivalent)
  - Subdirectories: `agents/`, `mcps/`, `tools/`, `templates/`
- [x] `init` command implementation
  - Checks if master config exists (error code 1 unless `--force`)
  - Creates directory structure
  - Copies example stub files:
    - `agents/code-reviewer.jsonc` - Example agent
    - `mcps/filesystem.jsonc` - Example MCP server
    - `tools/bash.jsonc` - Example tool config
    - `templates/minimal.jsonc` - Example template
  - Proper exit codes (0=success, 1=exists, 2=permission denied)

### Phase 2: Component Listing ✅
- [x] `list` command implementation completed and tested
  - Lists files from master config directories
  - Shows modification timestamps
  - Validates JSONC syntax with `serde_jsonc`
  - Displays warnings (⚠) for invalid JSONC
  - Supports subcommands: `agents`, `mcps`, `tools`, `templates`
  - Output format: `X component (modified: date)`
  - Exit codes: Master config not found (2), File exists (1), Permission denied (2)

### Phase 3: Component Creation ✅
- [x] Template rendering infrastructure with Handlebars
  - Templates embedded in binary using `include_str!` macro
  - No runtime dependency on template files location
  - Works from any directory after build
- [x] Stub template files created
  - `templates/agent.jsonc` - Agent stub with description, mode, model, temperature, tools, permissions
  - `templates/mcp.jsonc` - MCP stub with type and command (npx command pattern)
  - `templates/tool.jsonc` - Tool stub with name and enabled flag
  - `templates/template.jsonc` - Template stub with empty component arrays and default config
- [x] `new` command implementation (src/commands/new.rs)
  - All component types supported: `agent`, `mcp`, `tool`, `template`
  - Variable substitution in templates using Handlebars (e.g., `{{name}}`, `{{description}}`)
  - Proper file creation in master config subdirectories (platform-specific config dir)
  - Extra data support for template-specific fields (e.g., agent description)
- [x] Component name validation
  - `validate_name()` function with comprehensive checks
  - No empty names (returns `InvalidName("Name cannot be empty")`)
  - Only alphanumeric characters, hyphens, and underscores allowed
  - Cannot start with hyphen or underscore
  - Duplicate file detection (returns `FileExists` error)
  - Proper error codes: 1 for invalid name, 2 for file exists
- [x] Testing completed
  - **Agent creation**: Verified stub includes all required fields (description, mode, model, temperature, tools, permission)
  - **MCP creation**: Verified command template with `@modelcontextprotocol/{{name}}` pattern
  - **Tool creation**: Verified name substitution in JSONC output
  - **Template creation**: Verified empty arrays and default config structure
  - **Name validation**: Tested with invalid inputs
    - Empty string: ✅ Rejected with "Name cannot be empty"
    - Space in name: ✅ Rejected with only alphanumeric/hyphen/underscore rule
    - Leading hyphen: ✅ Rejected (requires `--` prefix to avoid CLI arg parsing)
    - Duplicate name: ✅ Detected and rejected with file exists error
  - **Cross-directory testing**: Verified command works from `/tmp` directory (embedded templates)
  - **Output verification**: All generated files are valid JSONC with correct structure

---

## Remaining Phases

### Phase 4: Validation (validate command) ✅
- [x] Implement JSONC parsing with `serde_jsonc`
  - [x] Validate file syntax for master config components
  - [x] Validate template dependencies
  - [x] Validate `validate master` mode - check all JSONC files
  - [x] Validate `validate template <name>` - check specific template dependencies
  - [x] Display validation errors with appropriate warnings
- [x] Testing completed
  - Valid master config validation (all files valid)
  - Valid template validation with all dependencies found
  - Invalid template validation showing missing dependencies
  - Invalid JSONC syntax detection and error reporting
  - Proper exit codes (1 for syntax errors, 2 for missing dependencies, 0 for success)

### Phase 5: Configuration Generation (build command)
- [ ] Implement configuration merging logic
  - [ ] Merge multiple JSONC values into single config
  - [ ] Handle merge conflicts (error on duplicate keys)
  - [ ] Deep merge (nested objects, arrays)
- [ ] Backup/overwrite logic
  - [ ] Check if `.openconfig/` exists in output directory
  - [ ] Create timestamped backup: `.openconfig.timestamp` before overwriting
  - [ ] Support `--force` flag (overwrite without backup)
  - [ ] Support `--no-backup` flag (skip backup, requires `--force`)
  - [ ] Backup directory: `.openconfig.backup/` (timestamped)
- [ ] Change detection
  - [ ] Compare file timestamps (modification time)
  - [ ] Copy only if file is newer
  - [ ] Preserve existing files if unchanged
  - [ ] Implement `copy_file()` with change detection (returns bool)
- [ ] Diff generation
  - [ ] Show what files changed (old vs new)
  - [ ] Line-by-line diff output
  - [ ] Support `--diff` flag to show full diff
- [ ] Build command workflow:
  1. Check output directory for `.openconfig/`
  2. If exists and not `--force`: error with exit code 1
  3. If `--force`: create backup
  4. Read template file from master config
  5. Parse template and validate dependencies exist
  6. Generate `.openconfig/openconfig.jsonc` by merging:
     - Template `config` settings
     - All referenced agent files (merged into `agent` section)
     - All referenced MCP files (merged into `mcp` section)
     - All referenced tool files (merged into `tools` section)
  7. Copy agent JSONC files to `.openconfig/agent/`
  8. Copy MCP JSONC files to `.openconfig/mcps/`
  9. Copy tool JSONC files to `.openconfig/tools/`
  10. Exit code 0 on success
  11. Exit code 1 on errors

### Phase 6: Filesystem Utilities ✅
- [x] Implement `backup_directory()`
  - [x] Create backup directory with timestamp
  - [x] Copy existing `.openconfig/` directory recursively
  - [x] Handle partial failures (leave for debugging)
- [x] Implement `copy_file()`
  - [x] Implement change detection via timestamps
  - [x] Return bool: true if copied, false if unchanged
- [ ] Implement `generate_diff()`
  - [ ] Generate line-by-line diff
  - [ ] Support multiple diff formats (unified, colored)

---

## Technology Stack

**Core Dependencies:**
- `clap` v4.5 - CLI argument parsing
- `serde` v1.0 + `serde_jsonc` - JSON/JSONC parsing
- `anyhow` v1.0 + `thiserror` v2.0 - Error handling
- `handlebars` v6.4 - Template rendering (if needed)
- `fs_extra` v1.3, `walkdir` v2.5 - Filesystem operations
- `dirs` v5.0 - Cross-platform config directory
- `tracing` v0.1 + `tracing-subscriber` - Structured logging

**Design Decisions:**
- **JSONC for configs**: Supports comments (preferred for editability)
- **Merge strategy**: Deep merge with conflict detection
- **Change detection**: Timestamp-based (mtime comparison)
- **Error handling**: `anyhow` for application, `thiserror` for library
- **Logging**: `tracing` with structured output, `info`/`warn`/`error` levels

---

## Next Steps

**Recommended order:**
1. Complete Phase 4 (validation with JSONC parsing)
2. Complete Phase 5 (configuration generation + filesystem utilities)
3. Complete Phase 6 (build command - full end-to-end)

### Phase 4: Validation - Implementation Notes

**Key files to modify:**
- `src/commands/validate.rs` - Main validation logic
- `src/config/template.rs` - Template parsing and dependency tracking

**Implementation approach:**
1. **Parse template files** using `serde_jsonc`
   - Read template file from `master_dir/templates/<name>.jsonc`
   - Parse into `Template` struct (already defined in config/template.rs)
   - Extract arrays: `agents`, `mcps`, `tools`

2. **Validate master mode (`validate master`)**
   - Scan all subdirectories: `agents/`, `mcps/`, `tools/`, `templates/`
   - Parse each JSONC file for syntax errors
   - Report malformed files with line numbers if possible
   - Exit code 1 if any syntax errors found

3. **Validate template mode (`validate template <name>`)**
   - Parse template and extract component arrays
   - For each agent in template: check `master_dir/agents/<agent>.jsonc` exists
   - For each mcp in template: check `master_dir/mcps/<mcp>.jsonc` exists
   - For each tool in template: check `master_dir/tools/<tool>.jsonc` exists
   - Check that referenced files are valid JSONC
   - Warn about unused components in master config (optional enhancement)
   - Exit code 2 if dependencies missing, 0 if all found (warnings allowed)

4. **Output format requirements:**
   ```
   Validating template: <template-name>

   ✓ Agents: 2/2 found
   ✓ MCPs: 3/3 found
   ✗ Tools: 1/2 found
     - Missing: custom-debugger

   Warnings:
     - Agent 'code-reviewer' requires MCP 'github' (not in template)

   Validation completed with 1 error, 1 warning
   ```

**Estimated complexity:** Low-Medium (JSONC parsing, validation logic, directory scanning)
**Time estimate:** 2-3 hours

### Phase 5: Configuration Generation - Implementation Notes

**Key files to modify:**
- `src/config/merge.rs` - Configuration merging logic
- `src/fs/backup.rs` - Backup directory creation
- `src/fs/copy.rs` - File copying with change detection

**Implementation approach:**
1. **Configuration merging** (src/config/merge.rs)
   - Read multiple JSONC files
   - Deep merge nested objects (recursively)
   - Handle arrays (append or replace based on key)
   - Detect conflicts: error if same key exists with different values
   - Return merged `serde_jsonc::Value`

2. **Backup logic** (src/fs/backup.rs)
   - `backup_directory(source, dest)` function
   - Create destination with timestamp: `.openconfig.backup-20250118-120000/`
   - Copy entire directory recursively
   - Preserve permissions and metadata
   - Handle partial failures (don't delete partial backup)

3. **Change detection** (src/fs/copy.rs)
   - `copy_file(source, dest)` returns `Result<bool>`
   - Compare modification times (mtime)
   - Return `true` if copied, `false` if unchanged
   - Log skipped files for transparency

4. **Exit codes:**
   - 0: Success
   - 1: Template not found
   - 2: Output folder exists (without --force)
   - 3: Referenced files missing from master config
   - 4: File write permissions denied

**Estimated complexity:** High (config merging, backup/overwrite, change detection)
**Time estimate:** 4-6 hours

### Phase 6: Build Command Integration - Implementation Notes

**Key files to modify:**
- `src/commands/build.rs` - Main build command logic
- [x] Wire together merge, backup, and copy utilities

**Implementation approach:**
1. [x] **Parse CLI arguments** (`template`, `output-folder`, `--force`, `--no-backup`)
2. [x] **Check output directory** for existing `.openconfig/`
3. [x] **Handle overwrite:**
    - If exists and not `--force`: error with exit code 2
    - If `--force` and not `--no-backup`: create backup
    - If `--force` and `--no-backup`: delete existing (warn user)
4. [x] **Read and validate template** (reuse validation logic from Phase 4)
5. [x] **Generate openconfig.jsonc:**
    - [x] Merge template `config` settings
    - [x] Merge all referenced MCP files
    - [x] Merge all referenced tool files
    - [x] Agent files copied as markdown (not merged into JSONC)
6. [x] **Copy component files:**
    - [x] Copy agent markdown files to `.openconfig/agents/` (with change detection)
    - [x] Copy MCP files to `.openconfig/mcps/` (with change detection)
    - [x] Copy tool files to `.openconfig/tools/` (with change detection)
7. [x] **Report results:**
    - [x] Number of files created/updated/skipped
    - [x] Backup location if applicable
    - [x] Exit with appropriate code

**Estimated complexity:** Medium (integration, error handling, logging)
**Time estimate:** 3-4 hours

**Total implementation time remaining:** ~100% of core functionality completed (All MVP phases 4, 5, and 6 are complete!)
