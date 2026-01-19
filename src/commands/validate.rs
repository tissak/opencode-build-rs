use clap::{Args, Subcommand};
use std::fs;

#[derive(Args, Debug)]
pub struct ValidateArgs {
    #[command(subcommand)]
    pub validate_type: ValidateType,
}

#[derive(Subcommand, Debug)]
pub enum ValidateType {
    /// Check all master config files
    Master,
    /// Check specific template dependencies
    Template {
        /// Name of the template to validate
        name: String,
    },
}

pub fn run(args: &ValidateArgs) -> Result<(), crate::error::ConfigError> {
    let master_dir = crate::config::master::get_master_config_dir()
        .map_err(|e| crate::error::ConfigError::MasterConfigNotFound(e.to_string()))?;

    if !master_dir.exists() {
        return Err(crate::error::ConfigError::MasterConfigNotFound(
            master_dir.display().to_string(),
        ));
    }

    match &args.validate_type {
        ValidateType::Master => validate_master(&master_dir),
        ValidateType::Template { name } => validate_template(&master_dir, name),
    }
}

fn validate_master(master_dir: &std::path::PathBuf) -> Result<(), crate::error::ConfigError> {
    println!("Validating master configuration...");

    let subdirs = [
        "agents",
        "mcps",
        "tools",
        "commands",
        "skills",
        "templates",
        "instruction",
    ];
    let mut total_errors = 0;

    for subdir in &subdirs {
        let dir_path = master_dir.join(subdir);
        if !dir_path.exists() {
            continue;
        }

        let entries = fs::read_dir(&dir_path).map_err(|e| crate::error::ConfigError::Io(e))?;

        for entry in entries {
            let entry = entry.map_err(|e| crate::error::ConfigError::Io(e))?;
            let path = entry.path();

            let is_agent_dir = subdir == &"agents";
            let is_tools_dir = subdir == &"tools";
            let is_commands_dir = subdir == &"commands";
            let is_skills_dir = subdir == &"skills";
            let is_instruction_dir = subdir == &"instruction";
            let is_valid_ext = path.extension().map_or(false, |ext| {
                if is_agent_dir || is_instruction_dir {
                    ext == "md"
                } else if is_tools_dir {
                    ext == "ts"
                } else if is_commands_dir {
                    ext == "md" || ext == "jsonc"
                } else if is_skills_dir {
                    ext == "md"
                } else {
                    ext == "jsonc"
                }
            });

            if is_valid_ext {
                if is_agent_dir || is_tools_dir || is_skills_dir || is_instruction_dir {
                    if fs::read_to_string(&path).is_err() {
                        println!("  ✗ {}: Failed to read file", path.display());
                        total_errors += 1;
                    }
                } else if is_commands_dir {
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                    if ext == "jsonc" {
                        let content = fs::read_to_string(&path)
                            .map_err(|e| crate::error::ConfigError::Io(e))?;

                        let mut data = String::from(&content);
                        json_strip_comments::strip(&mut data).map_err(|e| {
                            crate::error::ConfigError::ParseError(format!(
                                "Failed to strip comments from {}: {}",
                                path.display(),
                                e
                            ))
                        })?;
                        match serde_jsonc::from_str::<serde_jsonc::Value>(&data) {
                            Ok(_) => {}
                            Err(e) => {
                                println!("  ✗ {}: {}", path.display(), e);
                                total_errors += 1;
                            }
                        }
                    } else {
                        if fs::read_to_string(&path).is_err() {
                            println!("  ✗ {}: Failed to read file", path.display());
                            total_errors += 1;
                        }
                    }
                } else {
                    let content =
                        fs::read_to_string(&path).map_err(|e| crate::error::ConfigError::Io(e))?;

                    let mut data = String::from(&content);
                    json_strip_comments::strip(&mut data).map_err(|e| {
                        crate::error::ConfigError::ParseError(format!(
                            "Failed to strip comments from {}: {}",
                            path.display(),
                            e
                        ))
                    })?;
                    match serde_jsonc::from_str::<serde_jsonc::Value>(&data) {
                        Ok(_) => {}
                        Err(e) => {
                            println!("  ✗ {}: {}", path.display(), e);
                            total_errors += 1;
                        }
                    }
                }
            }
        }
    }

    if total_errors > 0 {
        eprintln!("\nValidation completed with {} error(s)", total_errors);
        std::process::exit(1);
    }

    println!("\nAll files are valid");
    Ok(())
}

fn validate_template(
    master_dir: &std::path::PathBuf,
    template_name: &str,
) -> Result<(), crate::error::ConfigError> {
    let template_path = master_dir
        .join("templates")
        .join(format!("{}.jsonc", template_name));

    if !template_path.exists() {
        return Err(crate::error::ConfigError::TemplateNotFound(
            template_name.to_string(),
        ));
    }

    println!("Validating template: {}", template_name);

    let template = crate::config::template::parse_template_file(&template_path)
        .map_err(|e| crate::error::ConfigError::ParseError(e.to_string()))?;

    let mut missing_agents = Vec::new();
    let mut missing_mcps = Vec::new();
    let mut missing_tools = Vec::new();
    let mut missing_commands = Vec::new();
    let mut missing_skills = Vec::new();
    let mut missing_instructions = Vec::new();

    for agent_name in &template.agents {
        let agent_path = master_dir.join("agents").join(format!("{}.md", agent_name));
        if !agent_path.exists() {
            missing_agents.push(agent_name.clone());
        }
    }

    for mcp_name in &template.mcps {
        let mcp_path = master_dir.join("mcps").join(format!("{}.jsonc", mcp_name));
        if !mcp_path.exists() {
            missing_mcps.push(mcp_name.clone());
        } else {
            validate_jsonc_syntax(&mcp_path)?;
        }
    }

    for tool_name in &template.custom_tools {
        let tool_path = master_dir.join("tools").join(format!("{}.ts", tool_name));
        if !tool_path.exists() {
            missing_tools.push(tool_name.clone());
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
            missing_commands.push(command_name.clone());
        } else if md_path.exists() {
            validate_markdown_syntax(&md_path)?;
        } else if jsonc_path.exists() {
            validate_jsonc_syntax(&jsonc_path)?;
        }
    }

    for skill_name in &template.skills {
        let skill_dir = master_dir.join("skills").join(skill_name);
        let skill_file = skill_dir.join("SKILL.md");
        if !skill_file.exists() {
            missing_skills.push(skill_name.clone());
        } else {
            validate_skill_folder(&skill_dir)?;
        }
    }

    for instruction_name in &template.instructions {
        let instruction_path = master_dir
            .join("instruction")
            .join(format!("{}.md", instruction_name));
        if !instruction_path.exists() {
            missing_instructions.push(instruction_name.clone());
        } else {
            validate_markdown_syntax(&instruction_path)?;
        }
    }

    println!();
    if template.agents.is_empty() {
        println!("  Agents: none configured");
    } else {
        let found = template.agents.len() - missing_agents.len();
        if missing_agents.is_empty() {
            println!("  ✓ Agents: {}/{} found", found, template.agents.len());
        } else {
            println!("  ✗ Agents: {}/{} found", found, template.agents.len());
            for agent in &missing_agents {
                println!("    - Missing: {}", agent);
            }
        }
    }

    if template.mcps.is_empty() {
        println!("  MCPs: none configured");
    } else {
        let found = template.mcps.len() - missing_mcps.len();
        if missing_mcps.is_empty() {
            println!("  ✓ MCPs: {}/{} found", found, template.mcps.len());
        } else {
            println!("  ✗ MCPs: {}/{} found", found, template.mcps.len());
            for mcp in &missing_mcps {
                println!("    - Missing: {}", mcp);
            }
        }
    }

    if template.custom_tools.is_empty() {
        println!("  Custom Tools: none configured");
    } else {
        let found = template.custom_tools.len() - missing_tools.len();
        if missing_tools.is_empty() {
            println!(
                "  ✓ Custom Tools: {}/{} found",
                found,
                template.custom_tools.len()
            );
        } else {
            println!(
                "  ✗ Custom Tools: {}/{} found",
                found,
                template.custom_tools.len()
            );
            for tool in &missing_tools {
                println!("    - Missing: {}", tool);
            }
        }
    }

    if template.commands.is_empty() {
        println!("  Commands: none configured");
    } else {
        let found = template.commands.len() - missing_commands.len();
        if missing_commands.is_empty() {
            println!("  ✓ Commands: {}/{} found", found, template.commands.len());
        } else {
            println!("  ✗ Commands: {}/{} found", found, template.commands.len());
            for command in &missing_commands {
                println!("    - Missing: {}", command);
            }
        }
    }

    if template.skills.is_empty() {
        println!("  Skills: none configured");
    } else {
        let found = template.skills.len() - missing_skills.len();
        if missing_skills.is_empty() {
            println!("  ✓ Skills: {}/{} found", found, template.skills.len());
        } else {
            println!("  ✗ Skills: {}/{} found", found, template.skills.len());
            for skill in &missing_skills {
                println!("    - Missing: {}", skill);
            }
        }
    }

    if template.instructions.is_empty() {
        println!("  Instructions: none configured");
    } else {
        let found = template.instructions.len() - missing_instructions.len();
        if missing_instructions.is_empty() {
            println!(
                "  ✓ Instructions: {}/{} found",
                found,
                template.instructions.len()
            );
        } else {
            println!(
                "  ✗ Instructions: {}/{} found",
                found,
                template.instructions.len()
            );
            for instruction in &missing_instructions {
                println!("    - Missing: {}", instruction);
            }
        }
    }

    let total_missing = missing_agents.len()
        + missing_mcps.len()
        + missing_tools.len()
        + missing_commands.len()
        + missing_skills.len()
        + missing_instructions.len();

    if total_missing > 0 {
        eprintln!("\nValidation completed with {} error(s)", total_missing);
        std::process::exit(2);
    }

    println!("\nAll dependencies found");
    Ok(())
}

fn validate_jsonc_syntax(path: &std::path::Path) -> Result<(), crate::error::ConfigError> {
    let content = fs::read_to_string(path).map_err(|e| crate::error::ConfigError::Io(e))?;

    let mut data = String::from(&content);
    json_strip_comments::strip(&mut data).map_err(|e| {
        crate::error::ConfigError::ParseError(format!(
            "Failed to strip comments from {}: {}",
            path.display(),
            e
        ))
    })?;
    serde_jsonc::from_str::<serde_jsonc::Value>(&data).map_err(|e| {
        crate::error::ConfigError::InvalidJsonc(path.display().to_string(), e.to_string())
    })?;

    Ok(())
}

fn validate_markdown_syntax(path: &std::path::Path) -> Result<(), crate::error::ConfigError> {
    fs::read_to_string(path).map_err(|e| crate::error::ConfigError::Io(e))?;

    Ok(())
}

fn validate_skill_folder(skill_dir: &std::path::Path) -> Result<(), crate::error::ConfigError> {
    let skill_file = skill_dir.join("SKILL.md");
    if !skill_file.exists() {
        return Err(crate::error::ConfigError::MissingDependency(format!(
            "SKILL.md not found in {}",
            skill_dir.display()
        )));
    }

    let content = fs::read_to_string(&skill_file).map_err(|e| crate::error::ConfigError::Io(e))?;
    validate_skill_frontmatter(&content, &skill_file)?;
    Ok(())
}

fn validate_skill_frontmatter(
    content: &str,
    path: &std::path::Path,
) -> Result<(), crate::error::ConfigError> {
    if !content.starts_with("---") {
        return Err(crate::error::ConfigError::ParseError(format!(
            "{}: Missing YAML frontmatter",
            path.display()
        )));
    }

    let end = content[3..].find("---").ok_or_else(|| {
        crate::error::ConfigError::ParseError(format!("{}: Unclosed frontmatter", path.display()))
    })?;

    let yaml_str = &content[3..end + 3];
    let frontmatter: serde_yaml::Value = serde_yaml::from_str(yaml_str).map_err(|e| {
        crate::error::ConfigError::ParseError(format!("{}: Invalid YAML: {}", path.display(), e))
    })?;

    let obj = frontmatter.as_mapping().ok_or_else(|| {
        crate::error::ConfigError::ParseError(format!(
            "{}: Frontmatter must be a mapping",
            path.display()
        ))
    })?;

    if !obj.contains_key(&serde_yaml::Value::String("name".into())) {
        return Err(crate::error::ConfigError::ParseError(format!(
            "{}: Missing required 'name' field",
            path.display()
        )));
    }

    if !obj.contains_key(&serde_yaml::Value::String("description".into())) {
        return Err(crate::error::ConfigError::ParseError(format!(
            "{}: Missing required 'description' field",
            path.display()
        )));
    }

    if let Some(desc) = obj.get(&serde_yaml::Value::String("description".into())) {
        if let Some(s) = desc.as_str() {
            if s.is_empty() || s.len() > 1024 {
                return Err(crate::error::ConfigError::ParseError(format!(
                    "{}: Description must be 1-1024 characters",
                    path.display()
                )));
            }
        }
    }

    Ok(())
}
