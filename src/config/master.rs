use anyhow::Context;

/// Get the master configuration directory path
/// Returns ~/.config/opencode-builder/ on Unix-like systems (including macOS)
/// Returns ~\AppData\Roaming\opencode-builder on Windows
pub fn get_master_config_dir() -> anyhow::Result<std::path::PathBuf> {
    #[cfg(target_os = "macos")]
    {
        // On macOS, explicitly use ~/.config instead of ~/Library/Application Support
        let home_dir = std::env::var("HOME")
            .map_err(|_| anyhow::anyhow!("Failed to determine HOME directory"))?;
        let config_dir = std::path::PathBuf::from(home_dir).join(".config");
        Ok(config_dir.join("opencode-builder"))
    }

    #[cfg(not(target_os = "macos"))]
    {
        // On Linux and Windows, use dirs::config_dir()
        use dirs::config_dir;
        let config_dir =
            config_dir().ok_or_else(|| anyhow::anyhow!("Failed to determine config directory"))?;
        Ok(config_dir.join("opencode-builder"))
    }
}

/// Create master configuration directory structure if it doesn't exist
/// Creates the following structure:
/// ~/.config/opencode-builder/
/// ├── agents/
/// ├── mcps/
/// ├── tools/
/// ├── commands/
/// ├── skills/
/// └── templates/
pub fn ensure_master_config_exists() -> anyhow::Result<()> {
    let master_dir = get_master_config_dir()?;

    std::fs::create_dir_all(&master_dir).context(format!(
        "Failed to create master config directory at {}",
        master_dir.display()
    ))?;

    let subdirs = ["agents", "mcps", "tools", "commands", "skills", "templates"];
    for subdir in subdirs {
        let dir_path = master_dir.join(subdir);
        std::fs::create_dir_all(&dir_path).context(format!(
            "Failed to create subdirectory {}",
            dir_path.display()
        ))?;
    }

    Ok(())
}
