use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::Path;
use pyra_sdk::SettingValue;

/// General Pyra client-mod settings under Settings -> Pyra -> Pyra.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PyraGeneralSettings {
    pub safe_mode: bool,
    pub auto_update: bool,
    pub developer_mode: bool,
    pub hot_reload_css: bool,
    pub show_notifications: bool,
}

impl Default for PyraGeneralSettings {
    fn default() -> Self {
        Self {
            safe_mode: false,
            auto_update: true,
            developer_mode: false,
            hot_reload_css: true,
            show_notifications: true,
        }
    }
}

/// Persistent per-plugin configuration stored on disk (`pyra-config.json`).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PluginConfig {
    pub enabled: bool,
    pub settings: HashMap<String, SettingValue>,
}

/// Root Pyra configuration persisted to disk.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PyraConfig {
    pub general: PyraGeneralSettings,
    pub active_themes: Vec<String>,
    pub quick_css: String,
    pub plugins: HashMap<String, PluginConfig>,
}

impl PyraConfig {
    pub fn load_from_file(path: &Path) -> Result<Self, std::io::Error> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let raw = fs::read_to_string(path)?;
        let cfg = serde_json::from_str(&raw)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        Ok(cfg)
    }

    pub fn save_to_file(&self, path: &Path) -> Result<(), std::io::Error> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let raw = serde_json::to_string_pretty(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(path, raw)
    }
}
