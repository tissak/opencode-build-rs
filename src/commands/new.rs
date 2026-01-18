// New command - create stub files for new components
use clap::{Args, Subcommand};
use handlebars::Handlebars;
use serde_jsonc::{Value, json};

const AGENT_TEMPLATE: &str = include_str!("../../templates/agent.md");
const MCP_TEMPLATE: &str = include_str!("../../templates/mcp.jsonc");
const TOOL_TEMPLATE: &str = include_str!("../../templates/tool.ts");
const TEMPLATE_TEMPLATE: &str = include_str!("../../templates/template.jsonc");
const COMMAND_MD_TEMPLATE: &str = include_str!("../../templates/command.md");
const COMMAND_JSONC_TEMPLATE: &str = include_str!("../../templates/command.jsonc");
const SKILL_TEMPLATE: &str = include_str!("../../templates/skill.md");
const INSTRUCTION_TEMPLATE: &str = include_str!("../../templates/instruction.md");

#[derive(Args, Debug)]
pub struct NewArgs {
    #[command(subcommand)]
    pub component_type: ComponentType,
}

#[derive(Subcommand, Debug)]
pub enum ComponentType {
    /// Create a new agent configuration
    Agent {
        /// Name of the agent
        name: String,
    },
    /// Create a new MCP server configuration
    Mcp {
        /// Name of the MCP server
        name: String,
    },
    /// Create a new tool configuration
    Tool {
        /// Name of the tool
        name: String,
    },
    /// Create a new template
    Template {
        /// Name of the template
        name: String,
    },
    /// Create a new command (JSON format, merged into config)
    Command {
        /// Name of the command
        name: String,
    },
    /// Create a new command (Markdown format, stored as file)
    CommandMd {
        /// Name of the command
        name: String,
    },
    /// Create a new skill configuration
    Skill {
        /// Name of the skill
        name: String,
    },
    /// Create a new instruction file
    Instruction {
        /// Name of the instruction
        name: String,
    },
}

pub fn run(args: &NewArgs) -> Result<(), crate::error::ConfigError> {
    let master_dir = crate::config::master::get_master_config_dir().map_err(|e| {
        crate::error::ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string(),
        ))
    })?;

    if !master_dir.exists() {
        return Err(crate::error::ConfigError::MasterConfigNotFound(
            master_dir.to_string_lossy().to_string(),
        ));
    }

    match &args.component_type {
        ComponentType::Agent { name } => {
            create_component(
                &master_dir,
                "agents",
                name,
                "agent.md",
                Some(json!({
                    "description": format!("{} agent description", name)
                })),
            )?;
        }
        ComponentType::Mcp { name } => {
            create_component(
                &master_dir,
                "mcps",
                name,
                "mcp.jsonc",
                Some(json!({
                    "name": name
                })),
            )?;
        }
        ComponentType::Tool { name } => {
            create_component(
                &master_dir,
                "tools",
                name,
                "tool.ts",
                Some(json!({
                    "description": format!("{} tool description", name)
                })),
            )?;
        }
        ComponentType::Template { name } => {
            create_component(&master_dir, "templates", name, "template.jsonc", None)?;
        }
        ComponentType::Command { name } => {
            create_component(
                &master_dir,
                "commands",
                name,
                "command.jsonc",
                Some(json!({
                    "name": name,
                    "description": format!("{} command description", name),
                    "prompt": format!("Execute {} command", name)
                })),
            )?;
        }
        ComponentType::CommandMd { name } => {
            create_component(
                &master_dir,
                "commands",
                name,
                "command.md",
                Some(json!({
                    "description": format!("{} command description", name),
                    "prompt": format!("Execute {} command", name)
                })),
            )?;
        }
        ComponentType::Skill { name } => {
            create_skill(&master_dir, name)?;
        }
        ComponentType::Instruction { name } => {
            create_component(
                &master_dir,
                "instruction",
                name,
                "instruction.md",
                Some(json!({
                    "description": format!("{} instruction", name)
                })),
            )?;
        }
    }

    Ok(())
}

fn create_component(
    master_dir: &std::path::Path,
    subdir: &str,
    name: &str,
    template_file: &str,
    extra_data: Option<Value>,
) -> Result<(), crate::error::ConfigError> {
    validate_name(name)?;

    let dest_dir = master_dir.join(subdir);
    let extension = std::path::Path::new(template_file)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("jsonc");
    let dest_file = dest_dir.join(format!("{}.{}", name, extension));

    if dest_file.exists() {
        return Err(crate::error::ConfigError::FileExists(
            dest_file.to_string_lossy().to_string(),
        ));
    }

    let template_content = get_template_content(template_file)?;
    let rendered = render_template(&template_content, name, extra_data)?;

    std::fs::write(&dest_file, rendered).map_err(|e| {
        crate::error::ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to write {}: {}", dest_file.display(), e),
        ))
    })?;

    tracing::info!("Created: {}", dest_file.display());
    Ok(())
}

fn validate_name(name: &str) -> Result<(), crate::error::ConfigError> {
    if name.is_empty() {
        return Err(crate::error::ConfigError::InvalidName(
            "Name cannot be empty".to_string(),
        ));
    }

    if !name
        .chars()
        .all(|c| c.is_alphanumeric() || c == '-' || c == '_')
    {
        return Err(crate::error::ConfigError::InvalidName(format!(
            "Invalid name '{}': only alphanumeric characters, hyphens, and underscores are allowed",
            name
        )));
    }

    if name.starts_with('-') || name.starts_with('_') {
        return Err(crate::error::ConfigError::InvalidName(format!(
            "Invalid name '{}': cannot start with hyphen or underscore",
            name
        )));
    }

    Ok(())
}

fn get_template_content(template_file: &str) -> Result<String, crate::error::ConfigError> {
    let content = match template_file {
        "agent.md" => AGENT_TEMPLATE,
        "mcp.jsonc" => MCP_TEMPLATE,
        "tool.ts" => TOOL_TEMPLATE,
        "template.jsonc" => TEMPLATE_TEMPLATE,
        "command.jsonc" => COMMAND_JSONC_TEMPLATE,
        "command.md" => COMMAND_MD_TEMPLATE,
        "skill.md" => SKILL_TEMPLATE,
        "instruction.md" => INSTRUCTION_TEMPLATE,
        _ => {
            return Err(crate::error::ConfigError::Io(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                format!("Unknown template: {}", template_file),
            )));
        }
    };
    Ok(content.to_string())
}

fn create_skill(master_dir: &std::path::Path, name: &str) -> Result<(), crate::error::ConfigError> {
    validate_skill_name(name)?;

    let skill_dir = master_dir.join("skills").join(name);
    let skill_file = skill_dir.join("SKILL.md");

    if skill_dir.exists() {
        return Err(crate::error::ConfigError::FileExists(
            skill_dir.to_string_lossy().to_string(),
        ));
    }

    std::fs::create_dir_all(&skill_dir).map_err(|e| {
        crate::error::ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to create {}: {}", skill_dir.display(), e),
        ))
    })?;

    let content = render_template(
        SKILL_TEMPLATE,
        name,
        Some(json!({
            "description": format!("{} skill", name)
        })),
    )?;

    std::fs::write(&skill_file, content).map_err(|e| {
        crate::error::ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to write {}: {}", skill_file.display(), e),
        ))
    })?;

    tracing::info!("Created: {}", skill_dir.display());
    Ok(())
}

fn validate_skill_name(name: &str) -> Result<(), crate::error::ConfigError> {
    use regex::Regex;

    if name.is_empty() {
        return Err(crate::error::ConfigError::InvalidName(
            "Name cannot be empty".to_string(),
        ));
    }

    if name.len() > 64 {
        return Err(crate::error::ConfigError::InvalidName(format!(
            "Name '{}' exceeds 64 character limit",
            name
        )));
    }

    let re = Regex::new(r"^[a-z0-9]+(-[a-z0-9]+)*$").unwrap();
    if !re.is_match(name) {
        return Err(crate::error::ConfigError::InvalidName(format!(
            "Invalid name '{}': must be lowercase alphanumeric with single hyphen separators, 1-64 characters",
            name
        )));
    }

    Ok(())
}

fn render_template(
    template_content: &str,
    name: &str,
    extra_data: Option<Value>,
) -> Result<String, crate::error::ConfigError> {
    let handlebars = Handlebars::new();

    let mut data = json!({
        "name": name,
        "description": format!("{} configuration", name),
    });

    if let Some(extra_data) = extra_data {
        if let Value::Object(extra_fields) = extra_data {
            if let Value::Object(mut base_fields) = data {
                for (key, value) in extra_fields {
                    base_fields.insert(key, value);
                }
                data = Value::Object(base_fields);
            }
        }
    }

    handlebars
        .render_template(template_content, &data)
        .map_err(|e| {
            crate::error::ConfigError::ParseError(format!("Failed to render template: {}", e))
        })
}
