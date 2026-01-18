use thiserror::Error;

/// Library errors for opencode-builder
#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("Master configuration directory not found at {0}")]
    MasterConfigNotFound(String),

    #[error("Template file not found: {0}")]
    TemplateNotFound(String),

    #[error("Invalid JSONC syntax in {0}: {1}")]
    InvalidJsonc(String, String),

    #[error("Missing dependency: {0} not found in master config")]
    MissingDependency(String),

    #[error("File already exists: {0}")]
    FileExists(String),

    #[error("Invalid component name: {0}")]
    InvalidName(String),

    #[error("Permission denied: {0}")]
    PermissionDenied(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Configuration parsing error: {0}")]
    ParseError(String),
}

impl From<anyhow::Error> for ConfigError {
    fn from(err: anyhow::Error) -> Self {
        ConfigError::ParseError(err.to_string())
    }
}

impl From<serde_jsonc::Error> for ConfigError {
    fn from(err: serde_jsonc::Error) -> Self {
        ConfigError::ParseError(err.to_string())
    }
}
