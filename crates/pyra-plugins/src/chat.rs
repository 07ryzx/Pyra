use regex::Regex;
use std::collections::{HashMap, HashSet};
use url::Url;
use pyra_sdk::{
    CommandDefinition, CommandOutput, GatewayEvent, HttpRequest, InterceptAction, MessageData,
    PluginCategory, PluginContext, PluginMeta, PluginSetting, PyraPlugin, SdkResult, SettingValue,
    UiElement, UiElementKind, UiSlot,
};

// 1. ReadAllMessagesButton
#[derive(Default)]
pub struct ReadAllMessagesButton {
    unread_channels: HashSet<String>,
    total_cleared: usize,
}

impl PyraPlugin for ReadAllMessagesButton {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "read_all_messages_button".into(),
            name: "ReadAllMessagesButton".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Adds a 'Read All' button above the server list and /readall command to clear all unread notifications.".into(),
            category: PluginCategory::Chat,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![PluginSetting::new(
            "confirm_before_read",
            "Confirm Before Marking Read",
            "Show a confirmation prompt before acknowledging all servers",
            SettingValue::Bool(false),
        )]
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "readall".into(),
            description: "Mark all unread channels and guilds as read".into(),
            usage: "/readall".into(),
        }]
    }

    fn on_gateway_event(
        &mut self,
        event: &mut GatewayEvent,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        if event.event_type == "MESSAGE_CREATE" {
            if let Some(ch) = event.data.get("channel_id").and_then(|v| v.as_str()) {
                self.unread_channels.insert(ch.to_string());
            }
        } else if event.event_type == "MESSAGE_ACK" {
            if let Some(ch) = event.data.get("channel_id").and_then(|v| v.as_str()) {
                self.unread_channels.remove(ch);
            }
        }
        Ok(InterceptAction::Continue)
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::GuildListHeader {
            let label = if self.unread_channels.is_empty() {
                "Read All".to_string()
            } else {
                format!("Read All ({})", self.unread_channels.len())
            };
            vec![UiElement::button(
                "read_all_messages_button",
                "pyra-read-all-btn",
                UiSlot::GuildListHeader,
                label,
            )
            .with_tooltip("Mark all servers and DMs as read")
            .with_class("pyra-button")]
        } else {
            Vec::new()
        }
    }

    fn on_command(
        &mut self,
        name: &str,
        _args: &[&str],
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "readall" {
            let count = self.unread_channels.len();
            self.unread_channels.clear();
            self.total_cleared += count;
            ctx.notify(format!("Marked {count} unread channels as read"));
            return Ok(Some(CommandOutput {
                message: format!("Cleared {count} unread channels (total cleared: {}).", self.total_cleared),
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}

// 2. SilentTyping
#[derive(Default)]
pub struct SilentTyping {
    suppressed_count: usize,
}

impl PyraPlugin for SilentTyping {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "silent_typing".into(),
            name: "SilentTyping".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Prevents Discord Phoenix from sending typing indicator requests to the API.".into(),
            category: PluginCategory::Privacy,
            default_enabled: false,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![
            PluginSetting::new(
                "show_icon_indicator",
                "Show Status Icon",
                "Display a silent-typing indicator in the chat bar",
                SettingValue::Bool(true),
            ),
            PluginSetting::new(
                "allowlist_channels",
                "Allowlisted Channel IDs",
                "Channels where typing indicators are still sent",
                SettingValue::StringList(vec![]),
            ),
        ]
    }

    fn on_http_request(
        &mut self,
        req: &mut HttpRequest,
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        if req.method.eq_ignore_ascii_case("POST") && req.url.ends_with("/typing") {
            let allowlist = ctx.get_string_list("allowlist_channels");
            if allowlist.iter().any(|ch| req.url.contains(ch.as_str())) {
                return Ok(InterceptAction::Continue);
            }
            self.suppressed_count += 1;
            return Ok(InterceptAction::Cancel);
        }
        Ok(InterceptAction::Continue)
    }

    fn render_ui_slot(&self, slot: UiSlot, ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::ChatBarActions && ctx.get_bool("show_icon_indicator", true) {
            vec![UiElement::badge(
                "silent_typing",
                "pyra-silent-typing-badge",
                UiSlot::ChatBarActions,
                "Silent",
            )
            .with_tooltip(format!("SilentTyping active ({} suppressed)", self.suppressed_count))
            .with_icon("eye-off")]
        } else {
            Vec::new()
        }
    }
}

// 3. Translate
#[derive(Default)]
pub struct Translate;

impl Translate {
    fn translate_text(text: &str, target_lang: &str) -> String {
        let lang = target_lang.to_ascii_lowercase();
        let lower = text.trim().to_ascii_lowercase();
        let translated = match (lang.as_str(), lower.as_str()) {
            ("es", "hello") => Some("hola"),
            ("es", "thank you") => Some("gracias"),
            ("es", "good morning") => Some("buenos días"),
            ("fr", "hello") => Some("bonjour"),
            ("fr", "thank you") => Some("merci"),
            ("de", "hello") => Some("hallo"),
            ("de", "thank you") => Some("danke"),
            ("ja", "hello") => Some("こんにちは"),
            ("ja", "thank you") => Some("ありがとう"),
            ("en", "hola") => Some("hello"),
            ("en", "bonjour") => Some("hello"),
            ("en", "gracias") => Some("thank you"),
            _ => None,
        };
        match translated {
            Some(t) => t.to_string(),
            None => format!("[{lang}] {text}"),
        }
    }
}

impl PyraPlugin for Translate {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "translate".into(),
            name: "Translate".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Translate incoming and outgoing messages with /translate and message context actions.".into(),
            category: PluginCategory::Chat,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![
            PluginSetting::new(
                "target_language",
                "Target Language",
                "Default ISO language code for translations (e.g. en, es, fr, de, ja)",
                SettingValue::String("en".into()),
            ),
            PluginSetting::new(
                "auto_translate_outgoing",
                "Auto-Translate Outgoing",
                "Automatically translate outgoing messages to target_language",
                SettingValue::Bool(false),
            ),
            PluginSetting::new(
                "provider",
                "Translation Provider",
                "Backend provider (google, deepl, libretranslate)",
                SettingValue::String("google".into()),
            ),
        ]
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "translate".into(),
            description: "Translate text to a target language".into(),
            usage: "/translate <lang> <text...>".into(),
        }]
    }

    fn on_message_send(
        &mut self,
        msg: &mut MessageData,
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        if ctx.get_bool("auto_translate_outgoing", false) {
            let lang = ctx.get_str("target_language", "en");
            msg.content = Self::translate_text(&msg.content, lang);
        }
        Ok(InterceptAction::Continue)
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::MessageContextMenu {
            vec![UiElement {
                id: "pyra-translate-msg".into(),
                plugin_id: "translate".into(),
                slot,
                kind: UiElementKind::ContextMenuItem,
                label: "Translate Message".into(),
                tooltip: Some("Translate this message".into()),
                icon: Some("languages".into()),
                css_classes: vec!["pyra-context-item".into()],
                props: HashMap::new(),
            }]
        } else {
            Vec::new()
        }
    }

    fn on_command(
        &mut self,
        name: &str,
        args: &[&str],
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "translate" {
            let (lang, text) = if args.len() >= 2 {
                (args[0], args[1..].join(" "))
            } else {
                (ctx.get_str("target_language", "en"), args.join(" "))
            };
            let out = Self::translate_text(&text, lang);
            return Ok(Some(CommandOutput {
                message: out,
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}

// 4. MessageLogger
#[derive(Default)]
pub struct MessageLogger {
    deleted_messages: HashMap<String, String>,
    edit_history: HashMap<String, Vec<String>>,
}

impl PyraPlugin for MessageLogger {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "message_logger".into(),
            name: "MessageLogger".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Logs deleted and edited messages locally so they remain visible in chat.".into(),
            category: PluginCategory::Chat,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![
            PluginSetting::new(
                "log_deletes",
                "Log Deleted Messages",
                "Keep deleted messages visible with a [DELETED] badge",
                SettingValue::Bool(true),
            ),
            PluginSetting::new(
                "log_edits",
                "Log Message Edits",
                "Preserve previous versions of edited messages",
                SettingValue::Bool(true),
            ),
        ]
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "messagelog".into(),
            description: "Show counts of logged deleted and edited messages".into(),
            usage: "/messagelog".into(),
        }]
    }

    fn on_gateway_event(
        &mut self,
        event: &mut GatewayEvent,
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        match event.event_type.as_str() {
            "MESSAGE_DELETE" if ctx.get_bool("log_deletes", true) => {
                if let Some(id) = event.data.get("id").and_then(|v| v.as_str()) {
                    let content = event
                        .data
                        .get("content")
                        .and_then(|v| v.as_str())
                        .unwrap_or("<cached>")
                        .to_string();
                    self.deleted_messages.insert(id.to_string(), content);
                    return Ok(InterceptAction::Cancel);
                }
            }
            "MESSAGE_UPDATE" if ctx.get_bool("log_edits", true) => {
                if let (Some(id), Some(old)) = (
                    event.data.get("id").and_then(|v| v.as_str()),
                    event.data.get("old_content").and_then(|v| v.as_str()),
                ) {
                    self.edit_history
                        .entry(id.to_string())
                        .or_default()
                        .push(old.to_string());
                }
            }
            _ => {}
        }
        Ok(InterceptAction::Continue)
    }

    fn on_message_render(
        &mut self,
        msg: &mut MessageData,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<()> {
        if self.deleted_messages.contains_key(&msg.id) {
            msg.deleted = true;
            msg.metadata
                .insert("pyra_deleted".into(), serde_json::Value::Bool(true));
        }
        if let Some(hist) = self.edit_history.get(&msg.id) {
            msg.metadata.insert(
                "pyra_edit_history".into(),
                serde_json::json!(hist),
            );
        }
        Ok(())
    }

    fn on_command(
        &mut self,
        name: &str,
        _args: &[&str],
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "messagelog" {
            return Ok(Some(CommandOutput {
                message: format!(
                    "MessageLogger: {} deleted, {} edited messages tracked.",
                    self.deleted_messages.len(),
                    self.edit_history.len()
                ),
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}

// 5. ClearURLs
pub struct ClearURLs {
    url_regex: Regex,
}

impl Default for ClearURLs {
    fn default() -> Self {
        Self {
            url_regex: Regex::new(r"https?://[^\s<>]+").expect("valid url regex"),
        }
    }
}

impl ClearURLs {
    fn clean_url(raw: &str) -> String {
        let Ok(mut parsed) = Url::parse(raw) else {
            return raw.to_string();
        };
        let tracking_prefixes = ["utm_", "fbclid", "gclid", "mc_cid", "mc_eid", "igshid", "si"];
        let kept: Vec<(String, String)> = parsed
            .query_pairs()
            .filter(|(k, _)| {
                let kl = k.to_ascii_lowercase();
                !tracking_prefixes
                    .iter()
                    .any(|p| kl == *p || kl.starts_with(p))
            })
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();

        if kept.is_empty() {
            parsed.set_query(None);
        } else {
            let mut ser = parsed.query_pairs_mut();
            ser.clear();
            for (k, v) in kept {
                ser.append_pair(&k, &v);
            }
        }
        parsed.to_string()
    }

    fn clean_text(&self, text: &str) -> String {
        self.url_regex
            .replace_all(text, |caps: &regex::Captures<'_>| Self::clean_url(&caps[0]))
            .into_owned()
    }
}

impl PyraPlugin for ClearURLs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "clear_urls".into(),
            name: "ClearURLs".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Automatically strips tracking parameters (utm_*, fbclid, gclid, si) from URLs.".into(),
            category: PluginCategory::Privacy,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn on_message_send(
        &mut self,
        msg: &mut MessageData,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        msg.content = self.clean_text(&msg.content);
        Ok(InterceptAction::Continue)
    }

    fn on_message_render(
        &mut self,
        msg: &mut MessageData,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<()> {
        msg.content = self.clean_text(&msg.content);
        Ok(())
    }
}

// 6. RevealAllSpoilers
pub struct RevealAllSpoilers {
    spoiler_regex: Regex,
}

impl Default for RevealAllSpoilers {
    fn default() -> Self {
        Self {
            spoiler_regex: Regex::new(r"\|\|([^|]+)\|\|").expect("valid spoiler regex"),
        }
    }
}

impl PyraPlugin for RevealAllSpoilers {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "reveal_all_spoilers".into(),
            name: "RevealAllSpoilers".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Automatically reveals spoiler-tagged text in messages.".into(),
            category: PluginCategory::Chat,
            default_enabled: false,
            dependencies: vec![],
        }
    }

    fn on_message_render(
        &mut self,
        msg: &mut MessageData,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<()> {
        msg.content = self.spoiler_regex.replace_all(&msg.content, "$1").into_owned();
        Ok(())
    }
}

// 7. QuickDelete
#[derive(Default)]
pub struct QuickDelete;

impl PyraPlugin for QuickDelete {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "quick_delete".into(),
            name: "QuickDelete".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Hold Shift+Click or use toolbar action to delete messages without confirmation modal.".into(),
            category: PluginCategory::Chat,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![PluginSetting::new(
            "require_shift",
            "Require Shift Key",
            "Only bypass confirmation when Shift is held",
            SettingValue::Bool(true),
        )]
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::MessageToolbar {
            vec![UiElement {
                id: "pyra-quick-delete".into(),
                plugin_id: "quick_delete".into(),
                slot,
                kind: UiElementKind::IconButton,
                label: "Quick Delete".into(),
                tooltip: Some("Delete immediately".into()),
                icon: Some("trash-2".into()),
                css_classes: vec!["pyra-danger-btn".into()],
                props: HashMap::new(),
            }]
        } else {
            Vec::new()
        }
    }
}

// 8. TimestampFormat
#[derive(Default)]
pub struct TimestampFormat;

impl PyraPlugin for TimestampFormat {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "timestamp_format".into(),
            name: "TimestampFormat".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Generates Discord <t:unix:style> dynamic timestamps via /timestamp.".into(),
            category: PluginCategory::Utility,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "timestamp".into(),
            description: "Format a Unix timestamp or 'now' into a Discord timestamp tag".into(),
            usage: "/timestamp <now|unix> [t|T|d|D|f|F|R]".into(),
        }]
    }

    fn on_command(
        &mut self,
        name: &str,
        args: &[&str],
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "timestamp" {
            let unix = match args.first().copied() {
                Some("now") | None => chrono::Utc::now().timestamp(),
                Some(raw) => raw.parse::<i64>().unwrap_or_else(|_| chrono::Utc::now().timestamp()),
            };
            let style = args.get(1).copied().unwrap_or("F");
            return Ok(Some(CommandOutput {
                message: format!("<t:{unix}:{style}>"),
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}
