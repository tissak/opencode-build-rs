use std::fs;

#[derive(Debug, serde::Deserialize)]
struct RawTemplate {
    #[serde(default)]
    agents: Vec<String>,
    #[serde(default)]
    mcps: Vec<String>,
    #[serde(default)]
    commands: Vec<String>,
    #[serde(default)]
    skills: Vec<String>,
    #[serde(default)]
    instructions: Vec<String>,
    #[serde(default)]
    config: serde_jsonc::Value,
    #[serde(default)]
    tools: Option<serde_jsonc::Value>,
    #[serde(default)]
    custom_tools: Vec<String>,
}

#[derive(Debug)]
pub struct Template {
    pub agents: Vec<String>,
    pub mcps: Vec<String>,
    pub commands: Vec<String>,
    pub skills: Vec<String>,
    pub instructions: Vec<String>,
    pub config: serde_jsonc::Value,
    pub tools_config: Option<serde_jsonc::Value>,
    pub custom_tools: Vec<String>,
}

impl From<RawTemplate> for Template {
    fn from(raw: RawTemplate) -> Self {
        let (tools_config, custom_tools) = match raw.tools {
            Some(serde_jsonc::Value::Array(arr)) => {
                let tools: Vec<String> = arr
                    .into_iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect();
                (None, tools)
            }
            Some(serde_jsonc::Value::Object(obj)) => {
                (Some(serde_jsonc::Value::Object(obj)), raw.custom_tools)
            }
            _ => (None, raw.custom_tools),
        };

        Template {
            agents: raw.agents,
            mcps: raw.mcps,
            commands: raw.commands,
            skills: raw.skills,
            instructions: raw.instructions,
            config: raw.config,
            tools_config,
            custom_tools,
        }
    }
}

use json_strip_comments;

pub fn parse_template_file(path: &std::path::Path) -> anyhow::Result<Template> {
    let content = fs::read_to_string(path)?;
    let mut data = String::from(&content);
    json_strip_comments::strip(&mut data).map_err(|e| {
        anyhow::anyhow!(
            "Failed to strip comments from template file {}: {}",
            path.display(),
            e
        )
    })?;
    let raw: RawTemplate = serde_jsonc::from_str(&data)
        .map_err(|e| anyhow::anyhow!("Failed to parse template file {}: {}", path.display(), e))?;
    Ok(raw.into())
}
