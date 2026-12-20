pub mod error;
pub mod events;
pub mod plugin;
pub mod ui;

pub use error::{SdkError, SdkResult};
pub use events::{
    CommandDefinition, CommandOutput, GatewayEvent, HttpRequest, InterceptAction, MessageData,
    PresenceActivity,
};
pub use plugin::{PluginCategory, PluginContext, PluginMeta, PluginSetting, PyraPlugin, SettingValue};
pub use ui::{SettingsCategory, SettingsPageSpec, UiElement, UiElementKind, UiSlot};
