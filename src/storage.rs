//! Persistent JSON storage for calculation history and calculator preferences.
//!
//! # Storage Location & Safety
//! - Uses `$XDG_DATA_HOME/rus-calculator/history.json`, falling back to
//!   `$HOME/.local/share/rus-calculator/history.json`, or `history.json`.
//! - Writes atomically via a temporary sibling file followed by `fs::rename`.
//! - Backward-compatible with v0.3 `History`-only JSON files.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::calculator::AngleMode;
use crate::history::History;

/// Persistent calculator state saved between TUI sessions.
#[derive(Debug, Default, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PersistedState {
    /// Preferred trigonometric angle mode (`Rad` or `Deg`).
    #[serde(default)]
    pub angle_mode: AngleMode,
    /// Saved calculation history.
    #[serde(default)]
    pub history: History,
}

/// Errors returned when reading or writing persistent calculator data.
#[derive(Debug, Error)]
pub enum StorageError {
    /// Underlying filesystem error.
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON parsing or formatting error.
    #[error("JSON serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Resolves the default platform path for persisted calculator state/history.
pub fn default_history_path() -> PathBuf {
    if let Some(xdg_data) = std::env::var_os("XDG_DATA_HOME")
        && !xdg_data.is_empty()
    {
        return PathBuf::from(xdg_data)
            .join("rus-calculator")
            .join("history.json");
    }

    if let Some(home) = std::env::var_os("HOME")
        && !home.is_empty()
    {
        return PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("rus-calculator")
            .join("history.json");
    }

    PathBuf::from("history.json")
}

/// Loads [`PersistedState`] from JSON, supporting legacy v0.3 [`History`] files.
pub fn load_state(path: &Path) -> Result<PersistedState, StorageError> {
    if !path.exists() {
        return Ok(PersistedState::default());
    }
    let contents = fs::read_to_string(path)?;
    if let Ok(state) = serde_json::from_str::<PersistedState>(&contents) {
        return Ok(state);
    }

    // Legacy v0.3 fallback: top-level History `{ "entries": [...] }`.
    let history: History = serde_json::from_str(&contents)?;
    Ok(PersistedState {
        angle_mode: AngleMode::default(),
        history,
    })
}

/// Atomically saves [`PersistedState`] as pretty-printed JSON.
pub fn save_state(path: &Path, state: &PersistedState) -> Result<(), StorageError> {
    write_json_atomic(path, state)
}

/// Loads only [`History`] from a JSON file, returning an empty [`History`] if missing.
pub fn load_history(path: &Path) -> Result<History, StorageError> {
    Ok(load_state(path)?.history)
}

/// Atomically saves [`History`] to a JSON file, creating parent directories when needed.
pub fn save_history(path: &Path, history: &History) -> Result<(), StorageError> {
    write_json_atomic(path, history)
}

fn write_json_atomic<T: Serialize>(path: &Path, value: &T) -> Result<(), StorageError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let json = serde_json::to_string_pretty(value)?;
    let tmp_name = format!(
        ".{}.{}.tmp",
        path.file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("history.json"),
        std::process::id()
    );
    let tmp_path = path.with_file_name(tmp_name);

    fs::write(&tmp_path, json)?;
    if let Err(err) = fs::rename(&tmp_path, path) {
        let _ = fs::remove_file(&tmp_path);
        return Err(StorageError::Io(err));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_history_via_serde_json() {
        let mut history = History::new();
        history.push("sqrt(9)", "3");

        let json = serde_json::to_string(&history).expect("serialize");
        let decoded: History = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(history, decoded);
    }

    #[test]
    fn saves_and_loads_state_atomically_with_legacy_fallback() {
        let dir = std::env::temp_dir().join(format!(
            "rus_calc_storage_test_{}",
            std::process::id()
        ));
        let file = dir.join("nested").join("history.json");

        // Missing file returns default state cleanly.
        let initial = load_state(&file).expect("missing file should succeed");
        assert_eq!(initial, PersistedState::default());

        // Legacy v0.3 History-only file loads cleanly.
        let mut legacy = History::new();
        legacy.push("2^10", "1024");
        save_history(&file, &legacy).expect("save legacy history");
        let from_legacy = load_state(&file).expect("load legacy into PersistedState");
        assert_eq!(from_legacy.history, legacy);
        assert_eq!(from_legacy.angle_mode, AngleMode::Rad);

        // Full v0.4 PersistedState preserves both angle_mode and history.
        let state = PersistedState {
            angle_mode: AngleMode::Deg,
            history: legacy,
        };
        save_state(&file, &state).expect("save full state");
        let loaded = load_state(&file).expect("load saved state");
        assert_eq!(loaded, state);

        let _ = fs::remove_dir_all(&dir);
    }
}
