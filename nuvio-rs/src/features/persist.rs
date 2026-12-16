//! On-disk persistence. Replaces the Kotlin `DesktopStorage` helpers with a
//! small JSON-file store under the platform config directory.

use serde::{Serialize, de::DeserializeOwned};
use std::path::{Path, PathBuf};

/// Root data directory for Nuvio (`%APPDATA%\Nuvio` on Windows).
pub fn data_dir() -> PathBuf {
    directories::ProjectDirs::from("tv", "Nuvio", "Nuvio")
        .map(|d| d.data_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."))
}

/// Ensures the data directory exists and returns it.
pub fn ensure_data_dir() -> std::io::Result<PathBuf> {
    let dir = data_dir();
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

fn path_for(name: &str) -> PathBuf {
    data_dir().join(name)
}

/// Read a JSON document, returning `None` when missing or invalid.
pub fn load_json<T: DeserializeOwned>(name: &str) -> Option<T> {
    let path = path_for(name);
    let text = std::fs::read_to_string(&path).ok()?;
    serde_json::from_str(&text).ok()
}

/// Write a JSON document atomically (write temp, then rename).
pub fn save_json<T: Serialize>(name: &str, value: &T) -> std::io::Result<()> {
    ensure_data_dir()?;
    let path = path_for(name);
    let tmp = path.with_extension("json.tmp");
    let text = serde_json::to_string_pretty(value)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(&tmp, text)?;
    std::fs::rename(&tmp, &path)?;
    Ok(())
}

/// Remove a stored document.
pub fn remove(name: &str) {
    let _ = std::fs::remove_file(path_for(name));
}

/// File names used across the app.
pub mod files {
    pub const SETTINGS: &str = "settings.json";
    pub const ADDONS: &str = "addons.json";
    pub const LIBRARY: &str = "library.json";
    pub const WATCH_PROGRESS: &str = "watch_progress.json";
    pub const SEARCH_HISTORY: &str = "search_history.json";
    pub const WINDOW_STATE: &str = "window.json";
    pub const COLLECTIONS: &str = "collections.json";
    pub const DOWNLOADS: &str = "downloads.json";
    pub const TRACKERS: &str = "trackers.json";
    pub const NOTIFICATIONS: &str = "notifications.json";
}

/// Window geometry persisted between launches (`DesktopWindowModeStorage`).
#[derive(Debug, Clone, PartialEq, Serialize, serde::Deserialize)]
#[serde(default)]
pub struct WindowState {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
    pub fullscreen: bool,
}

impl Default for WindowState {
    fn default() -> Self {
        Self {
            x: f32::NAN,
            y: f32::NAN,
            width: 1280.0,
            height: 820.0,
            maximized: false,
            fullscreen: false,
        }
    }
}

impl WindowState {
    pub fn has_position(&self) -> bool {
        self.x.is_finite() && self.y.is_finite()
    }
}

/// Small typed wrapper around a single JSON file.
pub struct JsonFile<T> {
    name: &'static str,
    pub value: T,
}

impl<T: Serialize + DeserializeOwned + Default> JsonFile<T> {
    pub fn load(name: &'static str) -> Self {
        Self {
            name,
            value: load_json(name).unwrap_or_default(),
        }
    }

    pub fn save(&self) -> std::io::Result<()> {
        save_json(self.name, &self.value)
    }

    pub fn path(&self) -> PathBuf {
        path_for(self.name)
    }
}

/// Copy `from` to `to` only if `from` exists (used by exporter helpers).
pub fn copy_if_exists(from: &Path, to: &Path) -> std::io::Result<bool> {
    if !from.exists() {
        return Ok(false);
    }
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::copy(from, to)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_state_round_trip() {
        let ws = WindowState {
            x: 120.0,
            y: 80.0,
            width: 1440.0,
            height: 900.0,
            maximized: true,
            fullscreen: false,
        };
        let json = serde_json::to_string(&ws).unwrap();
        let back: WindowState = serde_json::from_str(&json).unwrap();
        assert_eq!(ws, back);
        assert!(back.has_position());
    }

    #[test]
    fn default_window_state_has_no_position() {
        let ws = WindowState::default();
        assert!(!ws.has_position());
        assert_eq!(ws.width, 1280.0);
        assert_eq!(ws.height, 820.0);
    }
}
