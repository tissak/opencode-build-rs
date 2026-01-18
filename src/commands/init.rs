use crate::config::master;
use clap::Args;

#[derive(Args, Debug)]
pub struct InitArgs {
    #[arg(long)]
    pub force: bool,
}

pub fn run(args: &InitArgs) -> Result<(), crate::error::ConfigError> {
    let master_dir = master::get_master_config_dir().map_err(|e| {
        crate::error::ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            e.to_string(),
        ))
    })?;

    if master_dir.exists() {
        if args.force {
            tracing::warn!("Master configuration already exists. Overwriting due to --force");
        } else {
            return Err(crate::error::ConfigError::FileExists(
                master_dir.to_string_lossy().to_string(),
            ));
        }
    }

    master::ensure_master_config_exists().map_err(|_e| {
        crate::error::ConfigError::Io(std::io::Error::new(
            std::io::ErrorKind::Other,
            "Failed to ensure master config directory exists".to_string(),
        ))
    })?;

    copy_example_files(&master_dir)?;

    tracing::info!(
        "Master configuration initialized at: {}",
        master_dir.display()
    );
    tracing::info!(
        "Edit files in {} to configure your components",
        master_dir.display()
    );
    Ok(())
}

fn copy_example_files(master_dir: &std::path::Path) -> Result<(), crate::error::ConfigError> {
    use std::path::Path;

    let examples = [
        ("examples/code-reviewer.md", "agents/code-reviewer.md"),
        ("examples/filesystem.jsonc", "mcps/filesystem.jsonc"),
        ("examples/bash.ts", "tools/bash.ts"),
        ("examples/instruction.md", "instruction/example.md"),
        ("examples/minimal.jsonc", "templates/minimal.jsonc"),
    ];

    for (src, dest) in examples {
        let src_path = Path::new(src);
        let dest_path = master_dir.join(dest);

        if !src_path.exists() {
            tracing::warn!("Example file not found: {}, skipping", src);
            continue;
        }

        let dest_parent = dest_path.parent().unwrap();
        std::fs::create_dir_all(dest_parent).map_err(|e| {
            crate::error::ConfigError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                e.to_string(),
            ))
        })?;

        std::fs::copy(src_path, &dest_path).map_err(|_| {
            crate::error::ConfigError::Io(std::io::Error::new(
                std::io::ErrorKind::Other,
                format!(
                    "Failed to copy {} to {}",
                    src_path.display(),
                    dest_path.display()
                ),
            ))
        })?;

        tracing::debug!("Created: {}", dest_path.display());
    }

    Ok(())
}
