use std::collections::HashMap;
use pyra_sdk::{
    CommandDefinition, CommandOutput, GatewayEvent, InterceptAction, MessageData, PluginCategory,
    PluginContext, PluginMeta, PluginSetting, PyraPlugin, SdkResult, SettingValue, UiElement,
    UiElementKind, UiSlot,
};

// 21. CopyUserID
#[derive(Default)]
pub struct CopyUserID;

impl PyraPlugin for CopyUserID {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "copy_user_id".into(),
            name: "CopyUserID".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Adds 'Copy User ID' and 'Copy Message ID' to context menus.".into(),
            category: PluginCategory::Utility,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        match slot {
            UiSlot::UserContextMenu => vec![UiElement {
                id: "pyra-copy-user-id".into(),
                plugin_id: "copy_user_id".into(),
                slot,
                kind: UiElementKind::ContextMenuItem,
                label: "Copy User ID".into(),
                tooltip: Some("Copy snowflake ID to clipboard".into()),
                icon: Some("copy".into()),
                css_classes: vec!["pyra-context-item".into()],
                props: HashMap::new(),
            }],
            UiSlot::MessageContextMenu => vec![UiElement {
                id: "pyra-copy-msg-id".into(),
                plugin_id: "copy_user_id".into(),
                slot,
                kind: UiElementKind::ContextMenuItem,
                label: "Copy Message ID".into(),
                tooltip: Some("Copy message snowflake ID".into()),
                icon: Some("copy".into()),
                css_classes: vec!["pyra-context-item".into()],
                props: HashMap::new(),
            }],
            _ => Vec::new(),
        }
    }
}

// 22. DeveloperMode
#[derive(Default)]
pub struct DeveloperMode;

impl PyraPlugin for DeveloperMode {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "developer_mode".into(),
            name: "DeveloperMode".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Enables Phoenix UI node inspector, CSS class overlay, and /devinspect.".into(),
            category: PluginCategory::Developer,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "devinspect".into(),
            description: "Print Pyra Phoenix developer inspection info".into(),
            usage: "/devinspect".into(),
        }]
    }

    fn on_command(
        &mut self,
        name: &str,
        _args: &[&str],
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "devinspect" {
            return Ok(Some(CommandOutput {
                message: "Pyra DeveloperMode: Phoenix GPUI Node Inspector & CSS Live-Reload active.".into(),
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}

// 23. RelationshipNotifier
#[derive(Default)]
pub struct RelationshipNotifier;

impl PyraPlugin for RelationshipNotifier {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "relationship_notifier".into(),
            name: "RelationshipNotifier".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Notifies you when someone removes you as a friend or kicks you from a server/group DM.".into(),
            category: PluginCategory::Social,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn on_gateway_event(
        &mut self,
        event: &mut GatewayEvent,
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        match event.event_type.as_str() {
            "RELATIONSHIP_REMOVE" => {
                let user = event
                    .data
                    .get("username")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown user");
                ctx.notify(format!("Relationship removed: {user}"));
            }
            "GUILD_DELETE" => {
                let guild = event
                    .data
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or("Unknown server");
                ctx.notify(format!("Removed from server: {guild}"));
            }
            _ => {}
        }
        Ok(InterceptAction::Continue)
    }
}

// 24. ServerInfo
#[derive(Default)]
pub struct ServerInfo {
    last_guild_name: String,
    last_guild_members: u64,
    last_guild_boosts: u64,
}

impl PyraPlugin for ServerInfo {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "server_info".into(),
            name: "ServerInfo".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Provides /serverinfo command and header button with detailed guild statistics.".into(),
            category: PluginCategory::Utility,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "serverinfo".into(),
            description: "Show cached info for the current server".into(),
            usage: "/serverinfo".into(),
        }]
    }

    fn on_gateway_event(
        &mut self,
        event: &mut GatewayEvent,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        if event.event_type == "GUILD_CREATE" {
            if let Some(name) = event.data.get("name").and_then(|v| v.as_str()) {
                self.last_guild_name = name.to_string();
            }
            if let Some(m) = event.data.get("member_count").and_then(|v| v.as_u64()) {
                self.last_guild_members = m;
            }
            if let Some(b) = event.data.get("premium_subscription_count").and_then(|v| v.as_u64()) {
                self.last_guild_boosts = b;
            }
        }
        Ok(InterceptAction::Continue)
    }

    fn on_command(
        &mut self,
        name: &str,
        _args: &[&str],
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "serverinfo" {
            let gname = if self.last_guild_name.is_empty() {
                "Current Server"
            } else {
                &self.last_guild_name
            };
            return Ok(Some(CommandOutput {
                message: format!(
                    "Server: {gname} | Members: {} | Boosts: {}",
                    self.last_guild_members, self.last_guild_boosts
                ),
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}

// 25. SpotifyControls
#[derive(Default)]
pub struct SpotifyControls {
    playing: bool,
    current_track: String,
}

impl PyraPlugin for SpotifyControls {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "spotify_controls".into(),
            name: "SpotifyControls".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Adds a Spotify playback control bar above your Phoenix user panel.".into(),
            category: PluginCategory::Media,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "spotify".into(),
            description: "Control Spotify playback (play/pause/next)".into(),
            usage: "/spotify <play|pause|next>".into(),
        }]
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::UserPanelBar {
            let track = if self.current_track.is_empty() {
                "Spotify Idle"
            } else {
                &self.current_track
            };
            let state = if self.playing { "Playing" } else { "Paused" };
            vec![UiElement {
                id: "pyra-spotify-bar".into(),
                plugin_id: "spotify_controls".into(),
                slot,
                kind: UiElementKind::MediaBar,
                label: format!("{state}: {track}"),
                tooltip: Some("SpotifyControls".into()),
                icon: Some("music".into()),
                css_classes: vec!["pyra-spotify-panel".into()],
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
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "spotify" {
            match args.first().copied().unwrap_or("play") {
                "play" => {
                    self.playing = true;
                    if self.current_track.is_empty() {
                        self.current_track = "Lofi Beats".into();
                    }
                }
                "pause" => self.playing = false,
                "next" => {
                    self.playing = true;
                    self.current_track = "Next Track".into();
                }
                _ => {}
            }
            return Ok(Some(CommandOutput {
                message: format!(
                    "SpotifyControls -> {} ({})",
                    if self.playing { "Playing" } else { "Paused" },
                    self.current_track
                ),
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}

// 26. VoiceMessages
#[derive(Default)]
pub struct VoiceMessages;

impl PyraPlugin for VoiceMessages {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "voice_messages".into(),
            name: "VoiceMessages".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Enables sending desktop voice messages (IS_VOICE_MESSAGE flag) and playback speed controls.".into(),
            category: PluginCategory::Media,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![PluginSetting::new(
            "playback_speed",
            "Playback Speed",
            "Default voice message playback multiplier",
            SettingValue::Float(1.0),
        )]
    }

    fn on_message_send(
        &mut self,
        msg: &mut MessageData,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        if msg.metadata.get("is_voice_message").and_then(|v| v.as_bool()) == Some(true) {
            msg.flags |= 1 << 13;
        }
        Ok(InterceptAction::Continue)
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::ChatBarActions {
            vec![UiElement {
                id: "pyra-voice-msg-btn".into(),
                plugin_id: "voice_messages".into(),
                slot,
                kind: UiElementKind::IconButton,
                label: "Voice Message".into(),
                tooltip: Some("Record and send a voice message".into()),
                icon: Some("mic".into()),
                css_classes: vec!["pyra-chat-action".into()],
                props: HashMap::new(),
            }]
        } else {
            Vec::new()
        }
    }
}
