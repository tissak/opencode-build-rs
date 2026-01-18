pub fn copy_file(source: &std::path::Path, dest: &std::path::Path) -> anyhow::Result<bool> {
    let source_modified = std::fs::metadata(source)?
        .modified()
        .map_err(|e| anyhow::anyhow!("Failed to get source modification time: {}", e))?;

    if dest.exists() {
        let dest_modified = std::fs::metadata(dest)?
            .modified()
            .map_err(|e| anyhow::anyhow!("Failed to get dest modification time: {}", e))?;

        if source_modified <= dest_modified {
            return Ok(false);
        }
    }

    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent)?;
    }

    std::fs::copy(source, dest)?;

    Ok(true)
}

pub fn copy_directory(source: &std::path::Path, dest: &std::path::Path) -> anyhow::Result<bool> {
    let mut copied = false;

    for entry in walkdir::WalkDir::new(source).min_depth(1) {
        let entry = entry?;
        let rel_path = entry.path().strip_prefix(source)?;
        let dest_path = dest.join(rel_path);

        if entry.file_type().is_dir() {
            std::fs::create_dir_all(&dest_path)?;
        } else if copy_file(entry.path(), &dest_path)? {
            copied = true;
        }
    }

    Ok(copied)
}
