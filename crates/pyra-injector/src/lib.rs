use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;
use pyra_core::PyraConfig;

#[derive(Debug, Error)]
pub enum InjectorError {
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("json error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("target installation path does not exist: {0}")]
    TargetNotFound(PathBuf),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PhoenixChannel {
    PhoenixStable,
    PhoenixCanary,
    PhoenixPtb,
    Custom,
}

impl std::fmt::Display for PhoenixChannel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::PhoenixStable => write!(f, "Discord Phoenix (Stable)"),
            Self::PhoenixCanary => write!(f, "Discord Phoenix (Canary)"),
            Self::PhoenixPtb => write!(f, "Discord Phoenix (PTB)"),
            Self::Custom => write!(f, "Custom Phoenix Path"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhoenixInstall {
    pub channel: PhoenixChannel,
    pub root_dir: PathBuf,
    pub executable: PathBuf,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PyraLoaderManifest {
    pub pyra_version: String,
    pub target_dir: PathBuf,
    pub config_file: PathBuf,
    pub themes_dir: PathBuf,
    pub quick_css_file: PathBuf,
    pub safe_mode: bool,
}

pub fn discover_phoenix_installs() -> Vec<PhoenixInstall> {
    let mut found = Vec::new();
    let mut candidates: Vec<(PhoenixChannel, PathBuf, &str)> = Vec::new();

    if let Some(local_app_data) = dirs::data_local_dir() {
        candidates.push((
            PhoenixChannel::PhoenixStable,
            local_app_data.join("DiscordPhoenix"),
            "DiscordPhoenix.exe",
        ));
        candidates.push((
            PhoenixChannel::PhoenixCanary,
            local_app_data.join("DiscordPhoenixCanary"),
            "DiscordPhoenixCanary.exe",
        ));
        candidates.push((
            PhoenixChannel::PhoenixPtb,
            local_app_data.join("DiscordPhoenixPTB"),
            "DiscordPhoenixPTB.exe",
        ));
    }

    for (channel, dir, exe_name) in candidates {
        if dir.exists() {
            found.push(PhoenixInstall {
                channel,
                executable: dir.join(exe_name),
                root_dir: dir,
            });
        }
    }
    found
}

pub fn default_pyra_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Pyra")
}

pub fn is_pyra_installed(target_dir: &Path) -> bool {
    target_dir.join("pyra-loader.json").exists()
}

pub fn install_pyra(
    target_dir: &Path,
    data_dir: &Path,
    initial_config: &PyraConfig,
) -> Result<PyraLoaderManifest, InjectorError> {
    if !target_dir.exists() {
        return Err(InjectorError::TargetNotFound(target_dir.to_path_buf()));
    }

    let themes_dir = data_dir.join("themes");
    let config_file = data_dir.join("pyra-config.json");
    let quick_css_file = data_dir.join("quick.css");

    fs::create_dir_all(data_dir)?;
    fs::create_dir_all(&themes_dir)?;

    if !quick_css_file.exists() {
        fs::write(
            &quick_css_file,
            "/* Pyra QuickCSS for Discord Phoenix */\n:root {\n  --pyra-accent: #5865f2;\n}\n",
        )?;
    }
    if !config_file.exists() {
        initial_config.save_to_file(&config_file)?;
    }

    let manifest = PyraLoaderManifest {
        pyra_version: env!("CARGO_PKG_VERSION").to_string(),
        target_dir: target_dir.to_path_buf(),
        config_file,
        themes_dir,
        quick_css_file,
        safe_mode: false,
    };

    let manifest_path = target_dir.join("pyra-loader.json");
    fs::write(manifest_path, serde_json::to_string_pretty(&manifest)?)?;
    Ok(manifest)
}

pub fn repair_pyra(
    target_dir: &Path,
    data_dir: &Path,
    default_config: &PyraConfig,
) -> Result<PyraLoaderManifest, InjectorError> {
    if !target_dir.exists() {
        return Err(InjectorError::TargetNotFound(target_dir.to_path_buf()));
    }
    let _ = uninstall_pyra(target_dir);
    let themes_dir = data_dir.join("themes");
    let config_file = data_dir.join("pyra-config.json");
    let quick_css_file = data_dir.join("quick.css");

    fs::create_dir_all(data_dir)?;
    fs::create_dir_all(&themes_dir)?;
    if !quick_css_file.exists() {
        fs::write(
            &quick_css_file,
            "/* Pyra QuickCSS for Discord Phoenix */\n:root {\n  --pyra-accent: #5865f2;\n}\n",
        )?;
    }
    if !config_file.exists() {
        default_config.save_to_file(&config_file)?;
    }

    let manifest = PyraLoaderManifest {
        pyra_version: env!("CARGO_PKG_VERSION").to_string(),
        target_dir: target_dir.to_path_buf(),
        config_file,
        themes_dir,
        quick_css_file,
        safe_mode: false,
    };
    fs::write(
        target_dir.join("pyra-loader.json"),
        serde_json::to_string_pretty(&manifest)?,
    )?;
    Ok(manifest)
}

pub fn uninstall_pyra(target_dir: &Path) -> Result<bool, InjectorError> {
    let manifest_path = target_dir.join("pyra-loader.json");
    if manifest_path.exists() {
        fs::remove_file(manifest_path)?;
        Ok(true)
    } else {
        Ok(false)
    }
}
