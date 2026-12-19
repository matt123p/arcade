pub fn save_path(name: &str) -> Option<std::path::PathBuf> {
    let home = std::path::PathBuf::from(
        std::env::var_os("HOME").or_else(|| std::env::var_os("USERPROFILE"))?,
    );
    let base = if cfg!(target_os = "macos") {
        home.join("Library/Application Support")
    } else if cfg!(windows) {
        home.join("AppData/Local")
    } else {
        home.join(".local/share")
    };
    Some(base.join("Moonridge").join(name))
}

pub fn save(name: &str, data: &str) -> std::io::Result<()> {
    if let Some(file) = save_path(name) {
        std::fs::create_dir_all(file.parent().unwrap())?;
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, data)?;
        std::fs::rename(tmp, file)?;
    }
    Ok(())
}
