use clap::Args;
use json_strip_comments::StripComments;
use std::path::PathBuf;

#[derive(Args, Debug)]
pub struct BuildArgs {
    /// Name of the template to build
    pub template: String,

    /// Output directory (defaults to current directory)
    pub output_folder: Option<String>,

    /// Overwrite existing .openconfig folder
    #[arg(long)]
    pub force: bool,

    /// Skip backup creation (requires --force)
    #[arg(long, requires = "force")]
    pub no_backup: bool,
}

pub fn run(args: &BuildArgs) -> Result<(), crate::error::ConfigError> {
    let master_dir = crate::config::master::get_master_config_dir()
        .map_err(|e| crate::error::ConfigError::MasterConfigNotFound(e.to_string()))?;

    let output_dir = args
        .output_folder
        .as_ref()
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap());

    // OpenCode expects:
    // - opencode.jsonc at project root (main config)
    // - .opencode/ directory for agents, commands, tools, skills, etc.
    let opencode_dir = output_dir.join(".opencode");
    let opencode_config_file = output_dir.join("opencode.jsonc");

    std::fs::create_dir_all(&output_dir)?;

    // Check if either the config file or directory exists
    let config_exists = opencode_config_file.exists();
    let dir_exists = opencode_dir.exists();

    if (config_exists || dir_exists) && !args.force {
        let existing = if config_exists && dir_exists {
            format!(
                "{} and {}",
                opencode_config_file.display(),
                opencode_dir.display()
            )
        } else if config_exists {
            opencode_config_file.display().to_string()
        } else {
            opencode_dir.display().to_string()
        };
        return Err(crate::error::ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            format!("{} exists. Use --force to overwrite", existing),
        )));
    }

    if args.force {
        if args.no_backup {
            if opencode_dir.exists() {
                std::fs::remove_dir_all(&opencode_dir)?;
                eprintln!("Removed existing {}", opencode_dir.display());
            }
            if opencode_config_file.exists() {
                std::fs::remove_file(&opencode_config_file)?;
                eprintln!("Removed existing {}", opencode_config_file.display());
            }
        } else {
            // Backup both if they exist
            if opencode_dir.exists() {
                crate::fs::backup::backup_directory(&opencode_dir, &opencode_dir)?;
                std::fs::remove_dir_all(&opencode_dir)?;
            }
            if opencode_config_file.exists() {
                let backup_name = format!(
                    "opencode.jsonc.backup-{}",
                    chrono::Local::now().format("%Y%m%d-%H%M%S")
                );
                let backup_path = output_dir.join(&backup_name);
                std::fs::copy(&opencode_config_file, &backup_path)?;
                eprintln!(
                    "Backed up {} to {}",
                    opencode_config_file.display(),
                    backup_path.display()
                );
                std::fs::remove_file(&opencode_config_file)?;
            }
        }
    }

    let template_path = master_dir
        .join("templates")
        .join(format!("{}.jsonc", args.template));

    if !template_path.exists() {
        return Err(crate::error::ConfigError::TemplateNotFound(
            args.template.clone(),
        ));
    }

    let template = crate::config::template::parse_template_file(&template_path)
        .map_err(|e| crate::error::ConfigError::ParseError(e.to_string()))?;

    for agent_name in &template.agents {
        let agent_path = master_dir.join("agents").join(format!("{}.md", agent_name));
        if !agent_path.exists() {
            return Err(crate::error::ConfigError::MissingDependency(format!(
                "Agent '{}' not found in master config",
                agent_name
            )));
        }
    }

    for mcp_name in &template.mcps {
        let mcp_path = master_dir.join("mcps").join(format!("{}.jsonc", mcp_name));
        if !mcp_path.exists() {
            return Err(crate::error::ConfigError::MissingDependency(format!(
                "MCP '{}' not found in master config",
                mcp_name
            )));
        }
    }

    for tool_name in &template.custom_tools {
        let tool_path = master_dir.join("tools").join(format!("{}.ts", tool_name));
        if !tool_path.exists() {
            return Err(crate::error::ConfigError::MissingDependency(format!(
                "Custom tool '{}' not found in master config",
                tool_name
            )));
        }
    }

    for command_name in &template.commands {
        let md_path = master_dir
            .join("commands")
            .join(format!("{}.md", command_name));
        let jsonc_path = master_dir
            .join("commands")
            .join(format!("{}.jsonc", command_name));

        if !md_path.exists() && !jsonc_path.exists() {
            return Err(crate::error::ConfigError::MissingDependency(format!(
                "Command '{}' not found in master config",
                command_name
            )));
        }
    }

    for skill_name in &template.skills {
        let skill_dir = master_dir.join("skills").join(skill_name);
        let skill_file = skill_dir.join("SKILL.md");
        if !skill_file.exists() {
            return Err(crate::error::ConfigError::MissingDependency(format!(
                "Skill '{}' not found in master config",
                skill_name
            )));
        }
    }

    for instruction_name in &template.instructions {
        let instruction_path = master_dir
            .join("instruction")
            .join(format!("{}.md", instruction_name));
        if !instruction_path.exists() {
            return Err(crate::error::ConfigError::MissingDependency(format!(
                "Instruction '{}' not found in master config",
                instruction_name
            )));
        }
    }

    std::fs::create_dir_all(&opencode_dir)?;

    let mut merged = serde_jsonc::Map::new();

    for (key, value) in template
        .config
        .as_object()
        .unwrap_or(&serde_jsonc::Map::new())
    {
        if key != "$schema" {
            merged.insert(key.clone(), value.clone());
        }
    }

    merged.insert(
        "$schema".to_string(),
        serde_jsonc::Value::String("https://opencode.ai/config.json".to_string()),
    );

    let mut mcp_configs = serde_jsonc::Map::new();
    for mcp_name in &template.mcps {
        let mcp_path = master_dir.join("mcps").join(format!("{}.jsonc", mcp_name));
        let content = std::fs::read_to_string(&mcp_path)?;
        let mut data = String::from(&content);
        json_strip_comments::strip(&mut data).map_err(|e| {
            anyhow::anyhow!(
                "Failed to strip comments from {}: {}",
                mcp_path.display(),
                e
            )
        })?;
        let mcp_config: serde_jsonc::Value = serde_jsonc::from_str(&data)?;
        mcp_configs.insert(mcp_name.clone(), mcp_config);
    }
    if !mcp_configs.is_empty() {
        merged.insert("mcp".to_string(), serde_jsonc::Value::Object(mcp_configs));
    }

    let mut commands = serde_jsonc::Map::new();
    for command_name in &template.commands {
        let jsonc_path = master_dir
            .join("commands")
            .join(format!("{}.jsonc", command_name));
        if jsonc_path.exists() {
            let content = std::fs::read_to_string(&jsonc_path)?;
            let mut data = String::from(&content);
            json_strip_comments::strip(&mut data).map_err(|e| {
                anyhow::anyhow!(
                    "Failed to strip comments from {}: {}",
                    jsonc_path.display(),
                    e
                )
            })?;
            let command_config: serde_jsonc::Value = serde_jsonc::from_str(&data)?;
            commands.insert(command_name.clone(), command_config);
        }
    }
    if !commands.is_empty() {
        merged.insert("command".to_string(), serde_jsonc::Value::Object(commands));
    }

    if let Some(tools_config) = &template.tools_config {
        if let serde_jsonc::Value::Object(tools_obj) = tools_config {
            if !tools_obj.is_empty() {
                merged.insert("tools".to_string(), tools_config.clone());
            }
        }
    }

    let instructions_array = serde_jsonc::Value::Array(
        template
            .instructions
            .iter()
            .map(|name| serde_jsonc::Value::String(format!(".opencode/instruction/{}.md", name)))
            .collect(),
    );

    if !instructions_array.as_array().unwrap().is_empty() {
        merged.insert("instructions".to_string(), instructions_array);
    }

    let output_json = serde_jsonc::to_string_pretty(&serde_jsonc::Value::Object(merged))?;
    std::fs::write(&opencode_config_file, output_json)?;

    let mut copied_count = 0;
    let mut skipped_count = 0;

    for agent_name in &template.agents {
        let agent_path = master_dir.join("agents").join(format!("{}.md", agent_name));
        let dest_path = opencode_dir.join("agents");
        std::fs::create_dir_all(&dest_path)?;
        let dest_file = dest_path.join(format!("{}.md", agent_name));

        if crate::fs::copy::copy_file(&agent_path, &dest_file)? {
            copied_count += 1;
        } else {
            skipped_count += 1;
        }
    }

    for tool_name in &template.custom_tools {
        let tool_path = master_dir.join("tools").join(format!("{}.ts", tool_name));
        let dest_path = opencode_dir.join("tools");
        std::fs::create_dir_all(&dest_path)?;
        let dest_file = dest_path.join(format!("{}.ts", tool_name));

        if crate::fs::copy::copy_file(&tool_path, &dest_file)? {
            copied_count += 1;
        } else {
            skipped_count += 1;
        }
    }

    for command_name in &template.commands {
        let md_path = master_dir
            .join("commands")
            .join(format!("{}.md", command_name));
        let dest_path = opencode_dir.join("commands");
        std::fs::create_dir_all(&dest_path)?;
        let dest_file = dest_path.join(format!("{}.md", command_name));

        if md_path.exists() {
            if crate::fs::copy::copy_file(&md_path, &dest_file)? {
                copied_count += 1;
            } else {
                skipped_count += 1;
            }
        }
    }

    for skill_name in &template.skills {
        let skill_src = master_dir.join("skills").join(skill_name);
        let skill_dest = opencode_dir.join("skills").join(skill_name);

        std::fs::create_dir_all(&skill_dest)?;

        if crate::fs::copy::copy_directory(&skill_src, &skill_dest)? {
            copied_count += 1;
        } else {
            skipped_count += 1;
        }
    }

    for instruction_name in &template.instructions {
        let instruction_path = master_dir
            .join("instruction")
            .join(format!("{}.md", instruction_name));
        let dest_path = opencode_dir.join("instruction");
        std::fs::create_dir_all(&dest_path)?;
        let dest_file = dest_path.join(format!("{}.md", instruction_name));

        if crate::fs::copy::copy_file(&instruction_path, &dest_file)? {
            copied_count += 1;
        } else {
            skipped_count += 1;
        }
    }

    println!("\nBuild completed successfully:");
    println!("  Config: {}", opencode_config_file.display());
    println!("  Directory: {}", opencode_dir.display());
    println!("  Files copied: {}", copied_count);
    if skipped_count > 0 {
        println!("  Files skipped (unchanged): {}", skipped_count);
    }

    Ok(())
}
