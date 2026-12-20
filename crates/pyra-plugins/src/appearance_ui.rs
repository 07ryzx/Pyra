use std::collections::{HashMap, HashSet};
use pyra_sdk::{
    CommandDefinition, CommandOutput, GatewayEvent, InterceptAction, PluginCategory, PluginContext,
    PluginMeta, PluginSetting, PyraPlugin, SdkResult, SettingValue, UiElement, UiSlot,
};

// 14. ShowHiddenChannels
#[derive(Default)]
pub struct ShowHiddenChannels {
    hidden_channels: HashMap<String, String>,
}

impl PyraPlugin for ShowHiddenChannels {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "show_hidden_channels".into(),
            name: "ShowHiddenChannels".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Displays locked/hidden channels in the channel tree with a lock badge.".into(),
            category: PluginCategory::Appearance,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn on_gateway_event(
        &mut self,
        event: &mut GatewayEvent,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        if event.event_type == "CHANNEL_CREATE" || event.event_type == "GUILD_CREATE" {
            if let (Some(id), Some(name), Some(true)) = (
                event.data.get("channel_id").and_then(|v| v.as_str()),
                event.data.get("channel_name").and_then(|v| v.as_str()),
                event.data.get("hidden").and_then(|v| v.as_bool()),
            ) {
                self.hidden_channels.insert(id.to_string(), name.to_string());
            }
        }
        Ok(InterceptAction::Continue)
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::ChannelItemBadge && !self.hidden_channels.is_empty() {
            vec![UiElement::badge(
                "show_hidden_channels",
                "pyra-hidden-channel-badge",
                slot,
                format!("{} hidden", self.hidden_channels.len()),
            )
            .with_icon("lock")]
        } else {
            Vec::new()
        }
    }
}

// 15. AlwaysAnimate
#[derive(Default)]
pub struct AlwaysAnimate;

impl PyraPlugin for AlwaysAnimate {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "always_animate".into(),
            name: "AlwaysAnimate".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Keeps animated avatars, server icons, banners, and emojis animating even when unfocused.".into(),
            category: PluginCategory::Appearance,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn on_start(&mut self, ctx: &mut PluginContext<'_>) -> SdkResult<()> {
        ctx.inject_css(".phoenix-avatar-animated, .phoenix-emoji-animated { animation-play-state: running !important; }");
        Ok(())
    }
}

// 16. BetterFolders
#[derive(Default)]
pub struct BetterFolders;

impl PyraPlugin for BetterFolders {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "better_folders".into(),
            name: "BetterFolders".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Improves server folders with auto-collapse, custom icons, and close-on-select.".into(),
            category: PluginCategory::Appearance,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![
            PluginSetting::new("close_all_on_select", "Close Other Folders", "Auto-collapse other folders when opening one", SettingValue::Bool(true)),
            PluginSetting::new("show_folder_icons", "Show Custom Icons", "Render custom SVG/emoji folder icons", SettingValue::Bool(true)),
        ]
    }

    fn render_ui_slot(&self, slot: UiSlot, ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::GuildFolderBadge && ctx.get_bool("show_folder_icons", true) {
            vec![UiElement::badge(
                "better_folders",
                "pyra-better-folder",
                slot,
                "Folder+",
            )
            .with_icon("folder")]
        } else {
            Vec::new()
        }
    }
}

// 17. TypingIndicators
#[derive(Default)]
pub struct TypingIndicators {
    active_typers: HashMap<String, HashSet<String>>,
}

impl PyraPlugin for TypingIndicators {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "typing_indicators".into(),
            name: "TypingIndicators".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Shows live typing indicator dots in the channel list and server icons.".into(),
            category: PluginCategory::Appearance,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn on_gateway_event(
        &mut self,
        event: &mut GatewayEvent,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        if event.event_type == "TYPING_START" {
            if let (Some(ch), Some(uid)) = (
                event.data.get("channel_id").and_then(|v| v.as_str()),
                event.data.get("user_id").and_then(|v| v.as_str()),
            ) {
                self.active_typers
                    .entry(ch.to_string())
                    .or_default()
                    .insert(uid.to_string());
            }
        } else if event.event_type == "MESSAGE_CREATE" {
            if let (Some(ch), Some(uid)) = (
                event.data.get("channel_id").and_then(|v| v.as_str()),
                event.data.get("author_id").and_then(|v| v.as_str()),
            ) {
                if let Some(set) = self.active_typers.get_mut(ch) {
                    set.remove(uid);
                }
            }
        }
        Ok(InterceptAction::Continue)
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        let total: usize = self.active_typers.values().map(HashSet::len).sum();
        if slot == UiSlot::ChannelItemBadge && total > 0 {
            vec![UiElement::badge(
                "typing_indicators",
                "pyra-typing-dots",
                slot,
                format!("{total} typing..."),
            )
            .with_class("pyra-typing-badge")]
        } else {
            Vec::new()
        }
    }
}

// 18. MemberCount
#[derive(Default)]
pub struct MemberCount {
    total_members: u64,
    online_members: u64,
}

impl PyraPlugin for MemberCount {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "member_count".into(),
            name: "MemberCount".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Displays live online and total member counts in the member list header.".into(),
            category: PluginCategory::Appearance,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn on_gateway_event(
        &mut self,
        event: &mut GatewayEvent,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        if event.event_type == "GUILD_CREATE" {
            if let Some(total) = event.data.get("member_count").and_then(|v| v.as_u64()) {
                self.total_members = total;
            }
            if let Some(online) = event.data.get("online_count").and_then(|v| v.as_u64()) {
                self.online_members = online;
            }
        }
        Ok(InterceptAction::Continue)
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::MemberListHeader {
            vec![UiElement::badge(
                "member_count",
                "pyra-member-count",
                slot,
                format!("Online: {} | Total: {}", self.online_members, self.total_members),
            )]
        } else {
            Vec::new()
        }
    }
}

// 19. PinDMs
#[derive(Default)]
pub struct PinDMs {
    pinned: Vec<String>,
}

impl PyraPlugin for PinDMs {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "pin_dms".into(),
            name: "PinDMs".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Pin favorite DMs and group chats to the top of your DM list.".into(),
            category: PluginCategory::Social,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "pindm".into(),
            description: "Pin or unpin a DM channel ID".into(),
            usage: "/pindm <channel_id>".into(),
        }]
    }

    fn render_ui_slot(&self, slot: UiSlot, _ctx: &PluginContext<'_>) -> Vec<UiElement> {
        if slot == UiSlot::ChannelListHeader && !self.pinned.is_empty() {
            vec![UiElement::badge(
                "pin_dms",
                "pyra-pinned-dms",
                slot,
                format!("Pinned DMs ({})", self.pinned.len()),
            )
            .with_icon("pin")]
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
        if name == "pindm" {
            let Some(cid) = args.first() else {
                return Ok(Some(CommandOutput {
                    message: format!("Pinned DMs: {:?}", self.pinned),
                    ephemeral: true,
                    data: None,
                }));
            };
            let msg = if let Some(pos) = self.pinned.iter().position(|x| x == cid) {
                self.pinned.remove(pos);
                format!("Unpinned DM {cid}")
            } else {
                self.pinned.push((*cid).to_string());
                format!("Pinned DM {cid}")
            };
            return Ok(Some(CommandOutput {
                message: msg,
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}

// 20. ImageZoom
#[derive(Default)]
pub struct ImageZoom;

impl PyraPlugin for ImageZoom {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "image_zoom".into(),
            name: "ImageZoom".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Adds a configurable magnification zoom lens on images and GIFs.".into(),
            category: PluginCategory::Media,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![
            PluginSetting::new("zoom_scale", "Zoom Scale", "Magnification multiplier", SettingValue::Float(2.5)),
            PluginSetting::new("lens_size_px", "Lens Size (px)", "Diameter of zoom lens", SettingValue::Int(220)),
        ]
    }

    fn on_start(&mut self, ctx: &mut PluginContext<'_>) -> SdkResult<()> {
        let scale = ctx.get_f64("zoom_scale", 2.5);
        ctx.inject_css(format!(
            ".phoenix-image-zoom:hover {{ transform: scale({scale}); cursor: zoom-in; }}"
        ));
        Ok(())
    }
}
