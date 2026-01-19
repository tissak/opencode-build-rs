use crate::config::master;
use clap::{Args, Subcommand};
use json_strip_comments;
use serde_jsonc;

#[derive(Args, Debug)]
pub struct ListArgs {
    #[command(subcommand)]
    pub list_type: ListType,
}

#[derive(Subcommand, Debug)]
pub enum ListType {
    Agents,
    Mcps,
    Tools,
    Commands,
    Skills,
    Instructions,
    Templates,
}

enum Filetype {
    Markdown,
    SkillDirectory,
    TypeScript,
    Jsonc,
    Mixed,
}

fn list_directory(
    dir: &std::path::Path,
    extension: &str,
) -> Result<Vec<std::path::PathBuf>, crate::error::ConfigError> {
    if !dir.exists() {
        return Ok(vec![]);
    }

    let entries = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .filter(|entry| {
            entry.path().extension().map(|e| e.to_string_lossy()) == Some(extension.into())
        })
        .map(|entry| entry.path())
        .collect();

    Ok(entries)
}

fn validate_jsonc_file(path: &std::path::Path) -> Result<(), crate::error::ConfigError> {
    let content = std::fs::read_to_string(path)?;
    let mut data = String::from(&content);
    json_strip_comments::strip(&mut data).map_err(|e| {
        crate::error::ConfigError::ParseError(format!(
            "Failed to strip comments from {}: {}",
            path.display(),
            e
        ))
    })?;

    if let Err(e) = serde_jsonc::from_str::<serde_jsonc::Value>(&data) {
        tracing::warn!("Invalid JSONC in {}: {}", path.display(), e);
        Err(crate::error::ConfigError::InvalidJsonc(
            path.to_string_lossy().to_string(),
            e.to_string(),
        ))
    } else {
        Ok(())
    }
}

fn validate_markdown_file(path: &std::path::Path) -> Result<(), crate::error::ConfigError> {
    if std::fs::read_to_string(path).is_err() {
        tracing::warn!("Failed to read markdown file: {}", path.display());
        Err(crate::error::ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to read {}", path.display()),
        )))
    } else {
        Ok(())
    }
}

fn validate_typescript_file(path: &std::path::Path) -> Result<(), crate::error::ConfigError> {
    if std::fs::read_to_string(path).is_err() {
        tracing::warn!("Failed to read TypeScript file: {}", path.display());
        Err(crate::error::ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            format!("Failed to read {}", path.display()),
        )))
    } else {
        Ok(())
    }
}

fn format_timestamp(modified: std::time::SystemTime) -> String {
    use std::time::SystemTime;

    let duration_since_epoch = modified
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap_or_default();

    let days_since_epoch = (duration_since_epoch.as_secs() / 86400) as i64;
    let approx_year = 1970 + (days_since_epoch / 365);

    format!("{}", approx_year)
}

pub fn run(args: &ListArgs) -> Result<(), crate::error::ConfigError> {
    let master_dir = master::get_master_config_dir().map_err(|e| {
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

    let (entries, file_type) = match args.list_type {
        ListType::Agents => {
            let agents_dir = master_dir.join("agents");
            (list_directory(&agents_dir, "md")?, Filetype::Markdown)
        }
        ListType::Mcps => {
            let mcps_dir = master_dir.join("mcps");
            (list_directory(&mcps_dir, "jsonc")?, Filetype::Jsonc)
        }
        ListType::Tools => {
            let tools_dir = master_dir.join("tools");
            (list_directory(&tools_dir, "ts")?, Filetype::TypeScript)
        }
        ListType::Commands => {
            let commands_dir = master_dir.join("commands");
            let md_entries = list_directory(&commands_dir, "md")?;
            let jsonc_entries = list_directory(&commands_dir, "jsonc")?;
            let mut all_entries = md_entries;
            all_entries.extend(jsonc_entries);
            (all_entries, Filetype::Mixed)
        }
        ListType::Skills => {
            let skills_dir = master_dir.join("skills");
            (
                list_skill_directories(&skills_dir)?,
                Filetype::SkillDirectory,
            )
        }
        ListType::Instructions => {
            let instruction_dir = master_dir.join("instruction");
            (list_directory(&instruction_dir, "md")?, Filetype::Markdown)
        }
        ListType::Templates => {
            let templates_dir = master_dir.join("templates");
            (list_directory(&templates_dir, "jsonc")?, Filetype::Jsonc)
        }
    };

    if entries.is_empty() {
        println!(
            "No {} found",
            match args.list_type {
                ListType::Agents => "agents",
                ListType::Mcps => "MCP servers",
                ListType::Tools => "tools",
                ListType::Commands => "commands",
                ListType::Skills => "skills",
                ListType::Instructions => "instructions",
                ListType::Templates => "templates",
            }
        );
    } else {
        println!(
            "{}:",
            match args.list_type {
                ListType::Agents => "Agents",
                ListType::Mcps => "MCP Servers",
                ListType::Tools => "Tools",
                ListType::Commands => "Commands",
                ListType::Skills => "Skills",
                ListType::Instructions => "Instructions",
                ListType::Templates => "Templates",
            }
        );
        let count = entries.len();

        for path in entries.iter() {
            let name = match file_type {
                Filetype::Markdown => path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown"),
                Filetype::SkillDirectory => path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown"),
                _ => path
                    .file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("unknown"),
            };

            let has_issues = match file_type {
                Filetype::Markdown => validate_markdown_file(path).is_err(),
                Filetype::SkillDirectory => {
                    let skill_file = path.join("SKILL.md");
                    validate_markdown_file(&skill_file).is_err()
                }
                Filetype::TypeScript => validate_typescript_file(path).is_err(),
                Filetype::Jsonc => validate_jsonc_file(path).is_err(),
                Filetype::Mixed => {
                    let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
                    match ext {
                        "md" => validate_markdown_file(path).is_err(),
                        "jsonc" => validate_jsonc_file(path).is_err(),
                        _ => false,
                    }
                }
            };

            let modified = if matches!(file_type, Filetype::SkillDirectory) {
                let skill_file = path.join("SKILL.md");
                std::fs::metadata(&skill_file)
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
            } else {
                std::fs::metadata(path)
                    .and_then(|m| m.modified())
                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH)
            };

            let status = if has_issues { " ⚠" } else { "" };
            println!(
                "  {}{}  (modified: {})",
                name,
                status,
                format_timestamp(modified)
            );
        }

        println!(
            "\n{} {} found",
            count,
            match args.list_type {
                ListType::Agents => "agent",
                ListType::Mcps => "MCP server",
                ListType::Tools => "tool",
                ListType::Commands => "command",
                ListType::Skills => "skill",
                ListType::Instructions => "instruction",
                ListType::Templates => "template",
            }
        );
    }

    Ok(())
}

fn list_skill_directories(
    dir: &std::path::Path,
) -> Result<Vec<std::path::PathBuf>, crate::error::ConfigError> {
    if !dir.exists() {
        return Ok(vec![]);
    }

    let entries = std::fs::read_dir(dir)?
        .filter_map(Result::ok)
        .filter(|entry| {
            let path = entry.path();
            path.is_dir() && path.join("SKILL.md").exists()
        })
        .map(|entry| entry.path())
        .collect();

    Ok(entries)
}
