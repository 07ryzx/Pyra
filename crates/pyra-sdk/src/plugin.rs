use crate::error::SdkResult;
use crate::events::{
    CommandDefinition, CommandOutput, GatewayEvent, HttpRequest, InterceptAction, MessageData,
    PresenceActivity,
};
use crate::ui::{UiElement, UiSlot};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Category for organizing plugins in Pyra Settings UI & CLI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PluginCategory {
    Chat,
    Appearance,
    Privacy,
    Presence,
    Utility,
    Developer,
    Social,
    Media,
    Moderation,
}

impl std::fmt::Display for PluginCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Chat => write!(f, "Chat"),
            Self::Appearance => write!(f, "Appearance"),
            Self::Privacy => write!(f, "Privacy"),
            Self::Presence => write!(f, "Presence"),
            Self::Utility => write!(f, "Utility"),
            Self::Developer => write!(f, "Developer"),
            Self::Social => write!(f, "Social"),
            Self::Media => write!(f, "Media"),
            Self::Moderation => write!(f, "Moderation"),
        }
    }
}

/// Typed setting value stored per plugin.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum SettingValue {
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    StringList(Vec<String>),
}

impl SettingValue {
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(s) => Some(s.as_str()),
            _ => None,
        }
    }
    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(v) => Some(*v),
            _ => None,
        }
    }
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Float(v) => Some(*v),
            Self::Int(v) => Some(*v as f64),
            _ => None,
        }
    }
    pub fn as_string_list(&self) -> Option<&[String]> {
        match self {
            Self::StringList(v) => Some(v.as_slice()),
            _ => None,
        }
    }
}

/// Schema definition for a single plugin setting.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginSetting {
    pub key: String,
    pub label: String,
    pub description: String,
    pub default: SettingValue,
}

impl PluginSetting {
    pub fn new(
        key: impl Into<String>,
        label: impl Into<String>,
        description: impl Into<String>,
        default: SettingValue,
    ) -> Self {
        Self {
            key: key.into(),
            label: label.into(),
            description: description.into(),
            default,
        }
    }
}

/// Static metadata describing a Pyra plugin.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginMeta {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub description: String,
    pub category: PluginCategory,
    pub default_enabled: bool,
    pub dependencies: Vec<String>,
}

/// Runtime context passed into plugin lifecycle and hook callbacks.
pub struct PluginContext<'a> {
    pub settings: &'a HashMap<String, SettingValue>,
    pub notifications: &'a mut Vec<String>,
    pub outgoing_presence: &'a mut Option<PresenceActivity>,
    pub extra_css: &'a mut Vec<String>,
}

impl<'a> PluginContext<'a> {
    pub fn get_bool(&self, key: &str, default: bool) -> bool {
        self.settings
            .get(key)
            .and_then(|v| v.as_bool())
            .unwrap_or(default)
    }

    pub fn get_str<'b>(&'a self, key: &str, default: &'b str) -> &'b str
    where
        'a: 'b,
    {
        self.settings
            .get(key)
            .and_then(|v| v.as_str())
            .unwrap_or(default)
    }

    pub fn get_i64(&self, key: &str, default: i64) -> i64 {
        self.settings
            .get(key)
            .and_then(|v| v.as_i64())
            .unwrap_or(default)
    }

    pub fn get_f64(&self, key: &str, default: f64) -> f64 {
        self.settings
            .get(key)
            .and_then(|v| v.as_f64())
            .unwrap_or(default)
    }

    pub fn get_string_list(&self, key: &str) -> &[String] {
        self.settings
            .get(key)
            .and_then(|v| v.as_string_list())
            .unwrap_or(&[])
    }

    pub fn notify(&mut self, msg: impl Into<String>) {
        self.notifications.push(msg.into());
    }

    pub fn set_presence(&mut self, activity: PresenceActivity) {
        *self.outgoing_presence = Some(activity);
    }

    pub fn inject_css(&mut self, css: impl Into<String>) {
        self.extra_css.push(css.into());
    }
}

/// Core trait implemented by every Pyra Rust plugin.
pub trait PyraPlugin: Send + Sync {
    fn meta(&self) -> PluginMeta;

    fn settings_schema(&self) -> Vec<PluginSetting> {
        Vec::new()
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        Vec::new()
    }

    fn on_start(&mut self, _ctx: &mut PluginContext<'_>) -> SdkResult<()> {
        Ok(())
    }

    fn on_stop(&mut self) -> SdkResult<()> {
        Ok(())
    }

    fn on_http_request(
        &mut self,
        _req: &mut HttpRequest,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        Ok(InterceptAction::Continue)
    }

    fn on_gateway_event(
        &mut self,
        _event: &mut GatewayEvent,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        Ok(InterceptAction::Continue)
    }

    fn on_message_send(
        &mut self,
        _msg: &mut MessageData,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        Ok(InterceptAction::Continue)
    }

    fn on_message_render(
        &mut self,
        _msg: &mut MessageData,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<()> {
        Ok(())
    }

    fn render_ui_slot(
        &self,
        _slot: UiSlot,
        _ctx: &PluginContext<'_>,
    ) -> Vec<UiElement> {
        Vec::new()
    }

    fn on_command(
        &mut self,
        _name: &str,
        _args: &[&str],
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        Ok(None)
    }
}
