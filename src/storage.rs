//! Keeps small pieces of text between runs: a file in the user's config folder
//! on the desktop, the browser's local storage on the web.

/// The stored text for `key`, if there is any.
pub fn load(key: &str) -> Option<String> {
    imp::load(key)
}

/// Stores `value` under `key`. Failing is not fatal, the game just forgets.
pub fn save(key: &str, value: &str) {
    imp::save(key, value);
}

#[cfg(not(target_arch = "wasm32"))]
mod imp {
    use std::env;
    use std::path::PathBuf;

    use bevy::log::warn;

    /// Overrides where files go, for tests.
    const DIR_VARIABLE: &str = "PITCHBIRD_CONFIG_DIR";

    fn dir() -> Option<PathBuf> {
        if let Some(dir) = env::var_os(DIR_VARIABLE) {
            return Some(dir.into());
        }
        let base = env::var_os("APPDATA")
            .or_else(|| env::var_os("XDG_CONFIG_HOME"))
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".config")))?;
        Some(base.join("pitchbird"))
    }

    pub fn load(key: &str) -> Option<String> {
        std::fs::read_to_string(dir()?.join(key)).ok()
    }

    pub fn save(key: &str, value: &str) {
        let Some(dir) = dir() else {
            warn!("no place to store {key}");
            return;
        };
        let result =
            std::fs::create_dir_all(&dir).and_then(|()| std::fs::write(dir.join(key), value));
        if let Err(error) = result {
            warn!("could not store {key}: {error}");
        }
    }
}

#[cfg(target_arch = "wasm32")]
mod imp {
    use bevy::log::warn;

    fn storage() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok()?
    }

    pub fn load(key: &str) -> Option<String> {
        storage()?.get_item(&format!("pitchbird.{key}")).ok()?
    }

    pub fn save(key: &str, value: &str) {
        let stored = storage().map(|storage| storage.set_item(&format!("pitchbird.{key}"), value));
        if !matches!(stored, Some(Ok(()))) {
            warn!("could not store {key}");
        }
    }
}
