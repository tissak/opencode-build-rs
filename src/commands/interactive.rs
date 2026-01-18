use clap::Args;
use dialoguer::{Confirm, MultiSelect};
use serde_jsonc::{json, to_string_pretty};
use std::fs;
use std::path::Path;

#[derive(Args, Debug)]
pub struct InteractiveArgs {
    /// Name of the template to create
    pub template_name: String,
}

struct AvailableComponents {
    agents: Vec<String>,
    mcps: Vec<String>,
    tools: Vec<String>,
    commands: Vec<String>,
    skills: Vec<String>,
    instructions: Vec<String>,
}

fn list_directory(dir: &Path, extension: &str) -> Vec<String> {
    if !dir.exists() {
        return vec![];
    }

    fs::read_dir(dir)
        .unwrap_or_else(|_| panic!("Failed to read directory: {}", dir.display()))
        .filter_map(Result::ok)
        .filter(|entry| {
            entry
                .path()
                .extension()
                .map(|e| e.to_string_lossy() == extension)
                .unwrap_or(false)
        })
        .filter_map(|entry| {
            entry
                .path()
                .file_stem()
                .and_then(|s| s.to_str())
                .map(String::from)
        })
        .collect()
}

fn list_skill_directories(dir: &Path) -> Vec<String> {
    if !dir.exists() {
        return vec![];
    }

    fs::read_dir(dir)
        .unwrap_or_else(|_| panic!("Failed to read directory: {}", dir.display()))
        .filter_map(Result::ok)
        .filter(|entry| {
            let path = entry.path();
            path.is_dir() && path.join("SKILL.md").exists()
        })
        .filter_map(|entry| {
            entry
                .path()
                .file_name()
                .and_then(|s| s.to_str())
                .map(String::from)
        })
        .collect()
}

fn get_available_components(master_dir: &Path) -> AvailableComponents {
    AvailableComponents {
        agents: list_directory(&master_dir.join("agents"), "md"),
        mcps: list_directory(&master_dir.join("mcps"), "jsonc"),
        tools: list_directory(&master_dir.join("tools"), "ts"),
        commands: {
            let commands_dir = master_dir.join("commands");
            let mut md_commands = list_directory(&commands_dir, "md");
            let jsonc_commands = list_directory(&commands_dir, "jsonc");
            md_commands.extend(jsonc_commands);
            md_commands.sort();
            md_commands.dedup();
            md_commands
        },
        skills: list_skill_directories(&master_dir.join("skills")),
        instructions: list_directory(&master_dir.join("instruction"), "md"),
    }
}

fn prompt_selection<T: AsRef<str> + std::fmt::Display>(category: &str, items: &[T]) -> Vec<String> {
    if items.is_empty() {
        println!("No {} available.", category);
        return vec![];
    }

    let selection = MultiSelect::new()
        .with_prompt(&format!(
            "Select {} to include in template (space to select, enter to continue)",
            category
        ))
        .items(items)
        .interact()
        .unwrap_or_else(|e| panic!("Failed to get selection: {}", e));

    selection
        .into_iter()
        .map(|idx| items[idx].as_ref().to_string())
        .collect()
}

fn create_template_file(
    master_dir: &Path,
    template_name: &str,
    selected_components: &AvailableComponents,
) -> Result<(), crate::error::ConfigError> {
    let template_content = json!({
        "agents": selected_components.agents,
        "mcps": selected_components.mcps,
        "commands": selected_components.commands,
        "skills": selected_components.skills,
        "instructions": selected_components.instructions,
        "config": {}
    });

    let template_path = master_dir
        .join("templates")
        .join(format!("{}.jsonc", template_name));

    if template_path.exists() {
        return Err(crate::error::ConfigError::FileExists(
            template_path.to_string_lossy().to_string(),
        ));
    }

    fs::write(
        &template_path,
        to_string_pretty(&template_content)
            .map_err(|e| crate::error::ConfigError::ParseError(e.to_string()))?,
    )
    .map_err(|e| crate::error::ConfigError::Io(e))?;

    Ok(())
}

pub fn run(args: &InteractiveArgs) -> Result<(), crate::error::ConfigError> {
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

    println!("Interactive Template Builder");
    println!("Creating template: {}", args.template_name);
    println!();

    let available = get_available_components(&master_dir);

    let selected = AvailableComponents {
        agents: prompt_selection("agents", &available.agents),
        mcps: prompt_selection("MCP servers", &available.mcps),
        tools: prompt_selection("tools", &available.tools),
        commands: prompt_selection("commands", &available.commands),
        skills: prompt_selection("skills", &available.skills),
        instructions: prompt_selection("instructions", &available.instructions),
    };

    println!();
    println!("Selected components:");
    if !selected.agents.is_empty() {
        println!("  Agents: {}", selected.agents.join(", "));
    }
    if !selected.mcps.is_empty() {
        println!("  MCP Servers: {}", selected.mcps.join(", "));
    }
    if !selected.tools.is_empty() {
        println!("  Tools: {}", selected.tools.join(", "));
    }
    if !selected.commands.is_empty() {
        println!("  Commands: {}", selected.commands.join(", "));
    }
    if !selected.skills.is_empty() {
        println!("  Skills: {}", selected.skills.join(", "));
    }
    if !selected.instructions.is_empty() {
        println!("  Instructions: {}", selected.instructions.join(", "));
    }

    let empty_selection = selected.agents.is_empty()
        && selected.mcps.is_empty()
        && selected.tools.is_empty()
        && selected.commands.is_empty()
        && selected.skills.is_empty()
        && selected.instructions.is_empty();

    if empty_selection {
        println!();
        println!("Warning: No components selected. Template will be empty.");
    }

    println!();

    let confirm = Confirm::new()
        .with_prompt("Create template with these selections?")
        .interact()
        .unwrap_or_else(|e| panic!("Failed to get confirmation: {}", e));

    if !confirm {
        println!("Template creation cancelled.");
        return Ok(());
    }

    create_template_file(&master_dir, &args.template_name, &selected)?;

    println!();
    println!("Template '{}' created successfully!", args.template_name);
    println!(
        "Location: {}/templates/{}.jsonc",
        master_dir.display(),
        args.template_name
    );

    Ok(())
}
