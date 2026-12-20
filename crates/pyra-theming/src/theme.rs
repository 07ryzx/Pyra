use crate::css::{ComputedStyle, CssError, NodeQuery, Stylesheet};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum ThemeError {
    #[error("theme '{0}' not found")]
    NotFound(String),
    #[error("css error in theme '{theme}': {source}")]
    Css {
        theme: String,
        #[source]
        source: CssError,
    },
    #[error("serialization error: {0}")]
    Json(#[from] serde_json::Error),
}

/// Theme manifest describing a Pyra / Discord Phoenix theme.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeManifest {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
    #[serde(default)]
    pub tokens: HashMap<String, String>,
    pub css: String,
    #[serde(default)]
    pub enabled: bool,
}

/// Browseable theme catalog entry shown in Settings -> Pyra -> Themes -> Catalog.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeCatalogEntry {
    pub id: String,
    pub name: String,
    pub author: String,
    pub version: String,
    pub description: String,
    pub tags: Vec<String>,
    pub installed: bool,
}

#[derive(Debug, Clone)]
pub struct ThemeManager {
    themes: HashMap<String, ThemeManifest>,
    theme_order: Vec<String>,
    quick_css: String,
    plugin_css: Vec<String>,
}

impl Default for ThemeManager {
    fn default() -> Self {
        Self::with_builtin_themes()
    }
}

impl ThemeManager {
    pub fn new() -> Self {
        Self {
            themes: HashMap::new(),
            theme_order: Vec::new(),
            quick_css: String::new(),
            plugin_css: Vec::new(),
        }
    }

    pub fn with_builtin_themes() -> Self {
        let mut mgr = Self::new();
        for theme in builtin_themes() {
            mgr.register_theme(theme);
        }
        mgr
    }

    pub fn register_theme(&mut self, theme: ThemeManifest) {
        if !self.themes.contains_key(&theme.id) {
            self.theme_order.push(theme.id.clone());
        }
        self.themes.insert(theme.id.clone(), theme);
    }

    pub fn list_themes(&self) -> Vec<&ThemeManifest> {
        self.theme_order
            .iter()
            .filter_map(|id| self.themes.get(id))
            .collect()
    }

    pub fn catalog(&self) -> Vec<ThemeCatalogEntry> {
        let mut entries: Vec<ThemeCatalogEntry> = self
            .list_themes()
            .into_iter()
            .map(|t| ThemeCatalogEntry {
                id: t.id.clone(),
                name: t.name.clone(),
                author: t.author.clone(),
                version: t.version.clone(),
                description: t.description.clone(),
                tags: vec!["dark".into(), "phoenix".into()],
                installed: true,
            })
            .collect();

        // Curated remote catalog themes available to install
        let remote = [
            ("rose-pine", "Rosé Pine", "Pyra Community", "All natural pine, faux fur and a bit of soho vibes."),
            ("gruvbox-dark", "Gruvbox Dark", "Pyra Community", "Retro groove dark color scheme for Discord Phoenix."),
            ("nord-frost", "Nord Frost", "Pyra Community", "Arctic, north-bluish clean theme."),
        ];
        for (id, name, author, desc) in remote {
            if !self.themes.contains_key(id) {
                entries.push(ThemeCatalogEntry {
                    id: id.into(),
                    name: name.into(),
                    author: author.into(),
                    version: "1.0.0".into(),
                    description: desc.into(),
                    tags: vec!["catalog".into(), "community".into()],
                    installed: false,
                });
            }
        }
        entries
    }

    pub fn get_theme(&self, id: &str) -> Option<&ThemeManifest> {
        self.themes.get(id)
    }

    pub fn enable_theme(&mut self, id: &str) -> Result<(), ThemeError> {
        let theme = self
            .themes
            .get_mut(id)
            .ok_or_else(|| ThemeError::NotFound(id.to_string()))?;
        theme.enabled = true;
        Ok(())
    }

    pub fn disable_theme(&mut self, id: &str) -> Result<(), ThemeError> {
        let theme = self
            .themes
            .get_mut(id)
            .ok_or_else(|| ThemeError::NotFound(id.to_string()))?;
        theme.enabled = false;
        Ok(())
    }

    pub fn apply_exclusive(&mut self, id: &str) -> Result<(), ThemeError> {
        if !self.themes.contains_key(id) {
            return Err(ThemeError::NotFound(id.to_string()));
        }
        for (tid, theme) in &mut self.themes {
            theme.enabled = tid == id;
        }
        Ok(())
    }

    pub fn set_quick_css(&mut self, css: impl Into<String>) {
        self.quick_css = css.into();
    }

    pub fn quick_css(&self) -> &str {
        &self.quick_css
    }

    pub fn validate_css(css: &str) -> Result<Stylesheet, CssError> {
        Stylesheet::parse(css)
    }

    pub fn set_plugin_css(&mut self, css_blocks: Vec<String>) {
        self.plugin_css = css_blocks;
    }

    pub fn compile_stylesheet(&self) -> Result<Stylesheet, ThemeError> {
        let mut combined = default_phoenix_base_stylesheet();

        for id in &self.theme_order {
            if let Some(theme) = self.themes.get(id) {
                if !theme.enabled {
                    continue;
                }
                for (k, v) in &theme.tokens {
                    let var_name = if k.starts_with("--") {
                        k.clone()
                    } else {
                        format!("--{k}")
                    };
                    combined.variables.insert(var_name, v.clone());
                }
                let parsed = Stylesheet::parse(&theme.css).map_err(|source| ThemeError::Css {
                    theme: theme.id.clone(),
                    source,
                })?;
                combined.merge(parsed);
            }
        }

        for (idx, block) in self.plugin_css.iter().enumerate() {
            let parsed = Stylesheet::parse(block).map_err(|source| ThemeError::Css {
                theme: format!("plugin-css-{idx}"),
                source,
            })?;
            combined.merge(parsed);
        }

        if !self.quick_css.trim().is_empty() {
            let parsed = Stylesheet::parse(&self.quick_css).map_err(|source| ThemeError::Css {
                theme: "quick-css".to_string(),
                source,
            })?;
            combined.merge(parsed);
        }

        Ok(combined)
    }

    pub fn resolve_node_style(&self, node: &NodeQuery<'_>) -> Result<ComputedStyle, ThemeError> {
        let sheet = self.compile_stylesheet()?;
        Ok(sheet.compute_style(node))
    }

    pub fn export_theme_json(&self, id: &str) -> Result<String, ThemeError> {
        let theme = self
            .themes
            .get(id)
            .ok_or_else(|| ThemeError::NotFound(id.to_string()))?;
        Ok(serde_json::to_string_pretty(theme)?)
    }

    pub fn import_theme_json(&mut self, json: &str) -> Result<String, ThemeError> {
        let theme: ThemeManifest = serde_json::from_str(json)?;
        Stylesheet::parse(&theme.css).map_err(|source| ThemeError::Css {
            theme: theme.id.clone(),
            source,
        })?;
        let id = theme.id.clone();
        self.register_theme(theme);
        Ok(id)
    }
}

fn default_phoenix_base_stylesheet() -> Stylesheet {
    Stylesheet::parse(
        r#"
        :root {
            --background-primary: #313338;
            --background-secondary: #2b2d31;
            --background-tertiary: #1e1f22;
            --brand-experiment: #5865f2;
            --text-normal: #dbdee1;
            --text-muted: #949ba4;
            --header-primary: #f2f3f5;
            --pyra-radius: 8px;
        }
        .phoenix-app {
            background-color: var(--background-primary);
            color: var(--text-normal);
        }
        .phoenix-sidebar {
            background-color: var(--background-secondary);
        }
        .phoenix-guild-rail {
            background-color: var(--background-tertiary);
        }
        "#,
    )
    .expect("base stylesheet is valid")
}

fn builtin_themes() -> Vec<ThemeManifest> {
    vec![
        ThemeManifest {
            id: "catppuccin-mocha".to_string(),
            name: "Catppuccin Mocha".to_string(),
            author: "Pyra".to_string(),
            version: "1.0.0".to_string(),
            description: "Soothing pastel dark theme for Discord Phoenix".to_string(),
            tokens: HashMap::from([
                ("--background-primary".into(), "#1e1e2e".into()),
                ("--background-secondary".into(), "#181825".into()),
                ("--background-tertiary".into(), "#11111b".into()),
                ("--brand-experiment".into(), "#cba6f7".into()),
                ("--text-normal".into(), "#cdd6f4".into()),
                ("--header-primary".into(), "#f5e0dc".into()),
            ]),
            css: r#"
                .phoenix-chat-input {
                    background-color: #313244;
                    border-radius: 12px;
                }
                .pyra-button {
                    background-color: var(--brand-experiment);
                    color: #11111b;
                    border-radius: 8px;
                }
            "#
            .to_string(),
            enabled: false,
        },
        ThemeManifest {
            id: "midnight-amoled".to_string(),
            name: "Midnight AMOLED".to_string(),
            author: "Pyra".to_string(),
            version: "1.0.0".to_string(),
            description: "Pure black OLED-friendly dark theme for Discord Phoenix".to_string(),
            tokens: HashMap::from([
                ("--background-primary".into(), "#000000".into()),
                ("--background-secondary".into(), "#0a0a0c".into()),
                ("--background-tertiary".into(), "#000000".into()),
                ("--brand-experiment".into(), "#7289da".into()),
                ("--text-normal".into(), "#e4e6eb".into()),
            ]),
            css: r#"
                .phoenix-message:hover {
                    background-color: #111114;
                }
                .phoenix-member-list {
                    background-color: #050507;
                }
            "#
            .to_string(),
            enabled: false,
        },
        ThemeManifest {
            id: "tokyo-night".to_string(),
            name: "Tokyo Night".to_string(),
            author: "Pyra".to_string(),
            version: "1.0.0".to_string(),
            description: "Clean Tokyo Night neon-indigo theme for Discord Phoenix".to_string(),
            tokens: HashMap::from([
                ("--background-primary".into(), "#1a1b26".into()),
                ("--background-secondary".into(), "#16161e".into()),
                ("--background-tertiary".into(), "#101014".into()),
                ("--brand-experiment".into(), "#7aa2f7".into()),
                ("--text-normal".into(), "#c0caf5".into()),
            ]),
            css: r#"
                .phoenix-channel-active {
                    background-color: #292e42;
                    color: #7aa2f7;
                    border-radius: 6px;
                }
            "#
            .to_string(),
            enabled: false,
        },
    ]
}
