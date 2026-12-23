#[cfg(all(not(test), not(target_arch = "wasm32")))]
fn save_path(directory: &str, name: &str) -> Option<std::path::PathBuf> {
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
    Some(base.join(directory).join(name))
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
pub fn save(name: &str, data: &str) -> std::io::Result<()> {
    if let Some(file) = save_path("tinyarcade", name) {
        std::fs::create_dir_all(file.parent().unwrap())?;
        let tmp = file.with_extension("tmp");
        std::fs::write(&tmp, data)?;
        std::fs::rename(tmp, file)?;
    }
    Ok(())
}

#[cfg(all(not(test), not(target_arch = "wasm32")))]
pub fn load(name: &str) -> Option<String> {
    // Older releases used a different directory. Never overwrite their files.
    match std::fs::read_to_string(save_path("tinyarcade", name)?) {
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {
            std::fs::read_to_string(save_path("Moonridge", name)?).ok()
        }
        result => result.ok(),
    }
}

#[cfg(all(not(test), target_arch = "wasm32"))]
fn browser_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

#[cfg(all(not(test), target_arch = "wasm32"))]
pub fn load(name: &str) -> Option<String> {
    let store = browser_storage()?;
    store
        .get_item(&format!("tinyarcade:{name}"))
        .ok()?
        .or_else(|| store.get_item(&format!("moonridge:{name}")).ok().flatten())
}

#[cfg(all(not(test), target_arch = "wasm32"))]
pub fn save(name: &str, data: &str) -> std::io::Result<()> {
    browser_storage()
        .and_then(|store| store.set_item(&format!("tinyarcade:{name}"), data).ok())
        .ok_or_else(|| std::io::Error::other("Browser storage unavailable"))
}

// Keep tests independent of each other and of the player's real saves.
#[cfg(test)]
thread_local! {
    static SAVES: std::cell::RefCell<std::collections::HashMap<String, String>> = Default::default();
}

#[cfg(test)]
pub fn load(name: &str) -> Option<String> {
    SAVES.with_borrow(|saves| saves.get(name).cloned())
}

#[cfg(test)]
pub fn save(name: &str, data: &str) -> std::io::Result<()> {
    SAVES.with_borrow_mut(|saves| saves.insert(name.into(), data.into()));
    Ok(())
}

pub fn load_mute(file: &str) -> bool {
    load(file).as_deref() == Some("true")
}

pub fn toggle_mute(file: &str, muted: &mut bool) {
    *muted = !*muted;
    if let Err(e) = save(file, if *muted { "true" } else { "false" }) {
        eprintln!("Could not save {file}: {e}");
    }
}
