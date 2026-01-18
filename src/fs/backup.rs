use chrono::Utc;

pub fn backup_directory(source: &std::path::Path, dest: &std::path::Path) -> anyhow::Result<()> {
    let timestamp = Utc::now().format("%Y%m%d-%H%M%S").to_string();
    let backup_name = format!(
        "{}.backup-{}",
        dest.file_name().unwrap().to_str().unwrap(),
        timestamp
    );
    let backup_path = dest.parent().unwrap().join(&backup_name);

    fs_extra::copy_items(&[source], &backup_path, &fs_extra::dir::CopyOptions::new())
        .map_err(|e| anyhow::anyhow!("Failed to backup directory: {}", e))?;

    Ok(())
}
