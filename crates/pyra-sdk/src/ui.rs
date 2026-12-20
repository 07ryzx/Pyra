use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Target UI regions inside Discord Phoenix where plugins and Pyra settings inject native elements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum UiSlot {
    GuildListHeader,
    GuildFolderBadge,
    ChannelListHeader,
    ChannelItemBadge,
    ChannelHeaderActions,
    MessageContentOverlay,
    MessageToolbar,
    MessageContextMenu,
    UserContextMenu,
    UserPanelBar,
    MemberListHeader,
    ChatBarActions,
    SettingsSection,
    ToastNotification,
}

/// Declarative UI element rendered by Phoenix's native UI layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiElement {
    pub id: String,
    pub plugin_id: String,
    pub slot: UiSlot,
    pub kind: UiElementKind,
    pub label: String,
    pub tooltip: Option<String>,
    pub icon: Option<String>,
    pub css_classes: Vec<String>,
    pub props: HashMap<String, serde_json::Value>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UiElementKind {
    Button,
    IconButton,
    Badge,
    Banner,
    MediaBar,
    ContextMenuItem,
    Modal,
    Toast,
    TextOverlay,
    SettingsPage,
}

/// Settings category injected into Discord Phoenix's User Settings sidebar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsCategory {
    pub id: String,
    pub title: String,
    pub pages: Vec<SettingsPageSpec>,
}

/// Individual settings page inside the `Pyra` settings category.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SettingsPageSpec {
    pub id: String,
    pub title: String,
    pub subtitle: String,
    pub tabs: Vec<String>,
}

impl UiElement {
    pub fn button(
        plugin_id: impl Into<String>,
        id: impl Into<String>,
        slot: UiSlot,
        label: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            plugin_id: plugin_id.into(),
            slot,
            kind: UiElementKind::Button,
            label: label.into(),
            tooltip: None,
            icon: None,
            css_classes: Vec::new(),
            props: HashMap::new(),
        }
    }

    pub fn badge(
        plugin_id: impl Into<String>,
        id: impl Into<String>,
        slot: UiSlot,
        label: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            plugin_id: plugin_id.into(),
            slot,
            kind: UiElementKind::Badge,
            label: label.into(),
            tooltip: None,
            icon: None,
            css_classes: Vec::new(),
            props: HashMap::new(),
        }
    }

    pub fn with_tooltip(mut self, tooltip: impl Into<String>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }

    pub fn with_icon(mut self, icon: impl Into<String>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn with_class(mut self, class_name: impl Into<String>) -> Self {
        self.css_classes.push(class_name.into());
        self
    }

    pub fn with_prop(mut self, key: impl Into<String>, val: serde_json::Value) -> Self {
        self.props.insert(key.into(), val);
        self
    }
}
