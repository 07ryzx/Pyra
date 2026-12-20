use crate::config::{PluginConfig, PyraConfig, PyraGeneralSettings};
use crate::settings_ui::{
    build_pyra_settings_category, settings_category_ui_elements, PluginCatalogEntry,
};
use std::collections::HashMap;
use std::path::PathBuf;
use thiserror::Error;
use pyra_sdk::{
    CommandDefinition, CommandOutput, GatewayEvent, HttpRequest, InterceptAction, MessageData,
    PluginContext, PluginMeta, PluginSetting, PresenceActivity, PyraPlugin, SdkError,
    SettingValue, SettingsCategory, UiElement, UiSlot,
};
use pyra_theming::{ComputedStyle, NodeQuery, ThemeCatalogEntry, ThemeError, ThemeManager};

#[derive(Debug, Error)]
pub enum CoreError {
    #[error("sdk error: {0}")]
    Sdk(#[from] SdkError),
    #[error("theme error: {0}")]
    Theme(#[from] ThemeError),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("plugin '{0}' is already registered")]
    DuplicatePlugin(String),
    #[error("plugin '{0}' requires dependency '{1}' which is not enabled")]
    MissingDependency(String, String),
}

struct RegisteredPlugin {
    plugin: Box<dyn PyraPlugin>,
    meta: PluginMeta,
    schema: Vec<PluginSetting>,
    enabled: bool,
    settings: HashMap<String, SettingValue>,
}

/// Central Pyra runtime embedded inside Discord Phoenix.
pub struct PyraRuntime {
    plugins: HashMap<String, RegisteredPlugin>,
    plugin_order: Vec<String>,
    pub general: PyraGeneralSettings,
    pub themes: ThemeManager,
    config_path: Option<PathBuf>,
    notifications: Vec<String>,
    current_presence: Option<PresenceActivity>,
    plugin_css: Vec<String>,
}

impl Default for PyraRuntime {
    fn default() -> Self {
        Self::new()
    }
}

impl PyraRuntime {
    pub fn new() -> Self {
        Self {
            plugins: HashMap::new(),
            plugin_order: Vec::new(),
            general: PyraGeneralSettings::default(),
            themes: ThemeManager::with_builtin_themes(),
            config_path: None,
            notifications: Vec::new(),
            current_presence: None,
            plugin_css: Vec::new(),
        }
    }

    pub fn with_config_path(mut self, path: PathBuf) -> Result<Self, CoreError> {
        let cfg = PyraConfig::load_from_file(&path)?;
        self.config_path = Some(path);
        self.apply_config(&cfg);
        Ok(self)
    }

    /// Returns the `Pyra` Settings Category (`Pyra`, `Plugins`, `Themes`) for Discord Phoenix Settings.
    pub fn settings_category(&self) -> SettingsCategory {
        build_pyra_settings_category()
    }

    /// Returns the combined Plugin Catalog (installed Rust plugins + searchable catalog entries).
    pub fn plugin_catalog(&self, query: Option<&str>) -> Vec<PluginCatalogEntry> {
        let q = query.map(|s| s.to_ascii_lowercase());
        self.plugin_order
            .iter()
            .filter_map(|id| self.plugins.get(id))
            .filter(|entry| match &q {
                None => true,
                Some(needle) => {
                    entry.meta.name.to_ascii_lowercase().contains(needle)
                        || entry.meta.description.to_ascii_lowercase().contains(needle)
                        || entry.meta.id.to_ascii_lowercase().contains(needle)
                }
            })
            .map(|entry| PluginCatalogEntry {
                id: entry.meta.id.clone(),
                name: entry.meta.name.clone(),
                author: entry.meta.author.clone(),
                version: entry.meta.version.clone(),
                description: entry.meta.description.clone(),
                category: entry.meta.category,
                installed: true,
                enabled: entry.enabled,
            })
            .collect()
    }

    /// Returns the Theme Catalog (installed themes + remote catalog themes).
    pub fn theme_catalog(&self, query: Option<&str>) -> Vec<ThemeCatalogEntry> {
        let q = query.map(|s| s.to_ascii_lowercase());
        self.themes
            .catalog()
            .into_iter()
            .filter(|t| match &q {
                None => true,
                Some(needle) => {
                    t.name.to_ascii_lowercase().contains(needle)
                        || t.description.to_ascii_lowercase().contains(needle)
                        || t.id.to_ascii_lowercase().contains(needle)
                }
            })
            .collect()
    }

    pub fn register_plugin(&mut self, mut plugin: Box<dyn PyraPlugin>) -> Result<(), CoreError> {
        let meta = plugin.meta();
        let id = meta.id.clone();
        if self.plugins.contains_key(&id) {
            return Err(CoreError::DuplicatePlugin(id));
        }

        let schema = plugin.settings_schema();
        let mut settings = HashMap::new();
        for s in &schema {
            settings.insert(s.key.clone(), s.default.clone());
        }

        let enabled = meta.default_enabled && !self.general.safe_mode;
        if enabled {
            let mut ctx = PluginContext {
                settings: &settings,
                notifications: &mut self.notifications,
                outgoing_presence: &mut self.current_presence,
                extra_css: &mut self.plugin_css,
            };
            plugin.on_start(&mut ctx)?;
            self.themes.set_plugin_css(self.plugin_css.clone());
        }

        self.plugin_order.push(id.clone());
        self.plugins.insert(
            id,
            RegisteredPlugin {
                plugin,
                meta,
                schema,
                enabled,
                settings,
            },
        );
        Ok(())
    }

    pub fn enable_plugin(&mut self, id: &str) -> Result<(), CoreError> {
        let deps = {
            let entry = self
                .plugins
                .get(id)
                .ok_or_else(|| SdkError::PluginNotFound(id.to_string()))?;
            entry.meta.dependencies.clone()
        };

        for dep in deps {
            let dep_enabled = self.plugins.get(&dep).map(|p| p.enabled).unwrap_or(false);
            if !dep_enabled {
                return Err(CoreError::MissingDependency(id.to_string(), dep));
            }
        }

        let entry = self
            .plugins
            .get_mut(id)
            .ok_or_else(|| SdkError::PluginNotFound(id.to_string()))?;
        if !entry.enabled {
            let mut ctx = PluginContext {
                settings: &entry.settings,
                notifications: &mut self.notifications,
                outgoing_presence: &mut self.current_presence,
                extra_css: &mut self.plugin_css,
            };
            entry.plugin.on_start(&mut ctx)?;
            entry.enabled = true;
            self.themes.set_plugin_css(self.plugin_css.clone());
        }
        Ok(())
    }

    pub fn disable_plugin(&mut self, id: &str) -> Result<(), CoreError> {
        let entry = self
            .plugins
            .get_mut(id)
            .ok_or_else(|| SdkError::PluginNotFound(id.to_string()))?;
        if entry.enabled {
            entry.plugin.on_stop()?;
            entry.enabled = false;
        }
        Ok(())
    }

    pub fn is_enabled(&self, id: &str) -> bool {
        self.plugins.get(id).map(|p| p.enabled).unwrap_or(false)
    }

    pub fn set_plugin_setting(
        &mut self,
        plugin_id: &str,
        key: &str,
        value: SettingValue,
    ) -> Result<(), CoreError> {
        let entry = self
            .plugins
            .get_mut(plugin_id)
            .ok_or_else(|| SdkError::PluginNotFound(plugin_id.to_string()))?;
        if !entry.schema.iter().any(|s| s.key == key) {
            return Err(SdkError::InvalidSetting {
                plugin: plugin_id.to_string(),
                key: key.to_string(),
                reason: "unknown setting key".to_string(),
            }
            .into());
        }
        entry.settings.insert(key.to_string(), value);
        Ok(())
    }

    pub fn list_plugins(&self) -> Vec<(&PluginMeta, bool)> {
        self.plugin_order
            .iter()
            .filter_map(|id| self.plugins.get(id))
            .map(|p| (&p.meta, p.enabled))
            .collect()
    }

    pub fn plugin_count(&self) -> usize {
        self.plugins.len()
    }

    pub fn enabled_count(&self) -> usize {
        self.plugins.values().filter(|p| p.enabled).count()
    }

    pub fn list_commands(&self) -> Vec<(String, CommandDefinition)> {
        let mut cmds = Vec::new();
        for id in &self.plugin_order {
            if let Some(entry) = self.plugins.get(id) {
                if entry.enabled {
                    for cmd in entry.plugin.commands() {
                        cmds.push((id.clone(), cmd));
                    }
                }
            }
        }
        cmds
    }

    pub fn dispatch_http_request(&mut self, req: &mut HttpRequest) -> Result<InterceptAction, CoreError> {
        for id in &self.plugin_order {
            if let Some(entry) = self.plugins.get_mut(id) {
                if !entry.enabled {
                    continue;
                }
                let mut ctx = PluginContext {
                    settings: &entry.settings,
                    notifications: &mut self.notifications,
                    outgoing_presence: &mut self.current_presence,
                    extra_css: &mut self.plugin_css,
                };
                if entry.plugin.on_http_request(req, &mut ctx)? == InterceptAction::Cancel {
                    return Ok(InterceptAction::Cancel);
                }
            }
        }
        Ok(InterceptAction::Continue)
    }

    pub fn dispatch_gateway_event(
        &mut self,
        event: &mut GatewayEvent,
    ) -> Result<InterceptAction, CoreError> {
        for id in &self.plugin_order {
            if let Some(entry) = self.plugins.get_mut(id) {
                if !entry.enabled {
                    continue;
                }
                let mut ctx = PluginContext {
                    settings: &entry.settings,
                    notifications: &mut self.notifications,
                    outgoing_presence: &mut self.current_presence,
                    extra_css: &mut self.plugin_css,
                };
                if entry.plugin.on_gateway_event(event, &mut ctx)? == InterceptAction::Cancel {
                    return Ok(InterceptAction::Cancel);
                }
            }
        }
        Ok(InterceptAction::Continue)
    }

    pub fn dispatch_message_send(
        &mut self,
        msg: &mut MessageData,
    ) -> Result<InterceptAction, CoreError> {
        for id in &self.plugin_order {
            if let Some(entry) = self.plugins.get_mut(id) {
                if !entry.enabled {
                    continue;
                }
                let mut ctx = PluginContext {
                    settings: &entry.settings,
                    notifications: &mut self.notifications,
                    outgoing_presence: &mut self.current_presence,
                    extra_css: &mut self.plugin_css,
                };
                if entry.plugin.on_message_send(msg, &mut ctx)? == InterceptAction::Cancel {
                    return Ok(InterceptAction::Cancel);
                }
            }
        }
        Ok(InterceptAction::Continue)
    }

    pub fn dispatch_message_render(&mut self, msg: &mut MessageData) -> Result<(), CoreError> {
        for id in &self.plugin_order {
            if let Some(entry) = self.plugins.get_mut(id) {
                if !entry.enabled {
                    continue;
                }
                let mut ctx = PluginContext {
                    settings: &entry.settings,
                    notifications: &mut self.notifications,
                    outgoing_presence: &mut self.current_presence,
                    extra_css: &mut self.plugin_css,
                };
                entry.plugin.on_message_render(msg, &mut ctx)?;
            }
        }
        Ok(())
    }

    pub fn collect_ui_slot(&mut self, slot: UiSlot) -> Vec<UiElement> {
        let mut elements = Vec::new();
        if slot == UiSlot::SettingsSection {
            elements.extend(settings_category_ui_elements());
        }
        for id in &self.plugin_order {
            if let Some(entry) = self.plugins.get(id) {
                if !entry.enabled {
                    continue;
                }
                let mut dummy_presence = self.current_presence.clone();
                let mut dummy_notes = Vec::new();
                let mut dummy_css = Vec::new();
                let ctx = PluginContext {
                    settings: &entry.settings,
                    notifications: &mut dummy_notes,
                    outgoing_presence: &mut dummy_presence,
                    extra_css: &mut dummy_css,
                };
                elements.extend(entry.plugin.render_ui_slot(slot, &ctx));
            }
        }
        elements
    }

    pub fn execute_command(
        &mut self,
        name: &str,
        args: &[&str],
    ) -> Result<Option<CommandOutput>, CoreError> {
        let cmd_name = name.trim_start_matches('/');
        for id in &self.plugin_order {
            if let Some(entry) = self.plugins.get_mut(id) {
                if !entry.enabled {
                    continue;
                }
                if entry.plugin.commands().iter().any(|c| c.name == cmd_name) {
                    let mut ctx = PluginContext {
                        settings: &entry.settings,
                        notifications: &mut self.notifications,
                        outgoing_presence: &mut self.current_presence,
                        extra_css: &mut self.plugin_css,
                    };
                    let res = entry.plugin.on_command(cmd_name, args, &mut ctx)?;
                    self.themes.set_plugin_css(self.plugin_css.clone());
                    if res.is_some() {
                        return Ok(res);
                    }
                }
            }
        }
        Ok(None)
    }

    pub fn resolve_ui_style(&self, node: &NodeQuery<'_>) -> Result<ComputedStyle, CoreError> {
        Ok(self.themes.resolve_node_style(node)?)
    }

    pub fn drain_notifications(&mut self) -> Vec<String> {
        std::mem::take(&mut self.notifications)
    }

    pub fn current_presence(&self) -> Option<&PresenceActivity> {
        self.current_presence.as_ref()
    }

    pub fn export_config(&self) -> PyraConfig {
        let mut plugins = HashMap::new();
        for (id, entry) in &self.plugins {
            plugins.insert(
                id.clone(),
                PluginConfig {
                    enabled: entry.enabled,
                    settings: entry.settings.clone(),
                },
            );
        }
        let active_themes = self
            .themes
            .list_themes()
            .into_iter()
            .filter(|t| t.enabled)
            .map(|t| t.id.clone())
            .collect();
        PyraConfig {
            general: self.general.clone(),
            active_themes,
            quick_css: self.themes.quick_css().to_string(),
            plugins,
        }
    }

    pub fn apply_config(&mut self, cfg: &PyraConfig) {
        self.general = cfg.general.clone();
        self.themes.set_quick_css(&cfg.quick_css);
        for id in &cfg.active_themes {
            let _ = self.themes.enable_theme(id);
        }
        for (id, pcfg) in &cfg.plugins {
            if let Some(entry) = self.plugins.get_mut(id) {
                entry.enabled = pcfg.enabled;
                for (k, v) in &pcfg.settings {
                    entry.settings.insert(k.clone(), v.clone());
                }
            }
        }
    }

    pub fn save_config(&self) -> Result<(), CoreError> {
        if let Some(path) = &self.config_path {
            self.export_config().save_to_file(path)?;
        }
        Ok(())
    }
}
