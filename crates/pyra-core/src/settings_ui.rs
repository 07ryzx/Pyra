use serde::{Deserialize, Serialize};
use pyra_sdk::{PluginCategory, SettingsCategory, SettingsPageSpec, UiElement, UiElementKind, UiSlot};

/// Entry in the Pyra Plugins Catalog (Settings -> Pyra -> Plugins -> Catalog).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PluginCatalogEntry {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub category: PluginCategory,
    pub installed: bool,
    pub enabled: bool,
}

/// Build the official `Pyra` settings category injected into Discord Phoenix Settings.
///
/// Category: `Pyra`
/// Pages:
/// - `Pyra` (General Pyra settings)
/// - `Plugins` (Manage Plugins, Catalog)
/// - `Themes` (Manage Themes, Catalog, CSS Editor)
pub fn build_pyra_settings_category() -> SettingsCategory {
    SettingsCategory {
        id: "pyra".to_string(),
        title: "Pyra".to_string(),
        pages: vec![
            SettingsPageSpec {
                id: "pyra_general".to_string(),
                title: "Pyra".to_string(),
                subtitle: "Core Pyra loader, Safe Mode, CSS hot-reload, and updates".to_string(),
                tabs: vec!["General".to_string(), "Updates".to_string()],
            },
            SettingsPageSpec {
                id: "pyra_plugins".to_string(),
                title: "Plugins".to_string(),
                subtitle: "Manage Rust plugins and browse the Pyra Plugin Catalog".to_string(),
                tabs: vec!["Manage Plugins".to_string(), "Catalog".to_string()],
            },
            SettingsPageSpec {
                id: "pyra_themes".to_string(),
                title: "Themes".to_string(),
                subtitle: "Manage themes, browse the Theme Catalog, and edit custom CSS".to_string(),
                tabs: vec![
                    "Manage Themes".to_string(),
                    "Catalog".to_string(),
                    "CSS Editor".to_string(),
                ],
            },
        ],
    }
}

/// Convert the Pyra Settings Category into declarative `UiElement`s for `UiSlot::SettingsSection`.
pub fn settings_category_ui_elements() -> Vec<UiElement> {
    let cat = build_pyra_settings_category();
    cat.pages
        .into_iter()
        .map(|page| {
            let mut el = UiElement {
                id: format!("pyra-settings-{}", page.id),
                plugin_id: "pyra_core".to_string(),
                slot: UiSlot::SettingsSection,
                kind: UiElementKind::SettingsPage,
                label: page.title.clone(),
                tooltip: Some(page.subtitle.clone()),
                icon: Some("flame".to_string()),
                css_classes: vec!["pyra-settings-nav-item".to_string()],
                props: Default::default(),
            };
            el.props
                .insert("category".into(), serde_json::json!(cat.title));
            el.props.insert("tabs".into(), serde_json::json!(page.tabs));
            el
        })
        .collect()
}
