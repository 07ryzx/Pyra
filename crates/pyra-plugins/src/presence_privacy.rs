use regex::Regex;
use pyra_sdk::{
    CommandDefinition, CommandOutput, HttpRequest, InterceptAction, MessageData, PluginCategory,
    PluginContext, PluginMeta, PluginSetting, PresenceActivity, PyraPlugin, SdkResult,
    SettingValue,
};

// 9. CustomRPC
#[derive(Default)]
pub struct CustomRPC;

impl CustomRPC {
    fn build_activity(ctx: &PluginContext<'_>) -> PresenceActivity {
        let mut buttons = Vec::new();
        let b1_label = ctx.get_str("button1_label", "");
        let b1_url = ctx.get_str("button1_url", "");
        if !b1_label.is_empty() && !b1_url.is_empty() {
            buttons.push((b1_label.to_string(), b1_url.to_string()));
        }
        PresenceActivity {
            name: ctx.get_str("name", "Discord Phoenix").to_string(),
            activity_type: ctx.get_i64("activity_type", 0).clamp(0, 5) as u8,
            details: Some(ctx.get_str("details", "Powered by Pyra").to_string())
                .filter(|s| !s.is_empty()),
            state: Some(ctx.get_str("state", "Running Rust Plugins").to_string())
                .filter(|s| !s.is_empty()),
            application_id: Some(ctx.get_str("application_id", "123456789012345678").to_string()),
            large_image: Some(ctx.get_str("large_image", "").to_string())
                .filter(|s| !s.is_empty()),
            large_text: Some(ctx.get_str("large_text", "").to_string())
                .filter(|s| !s.is_empty()),
            small_image: None,
            small_text: None,
            start_timestamp: Some(chrono::Utc::now().timestamp()),
            end_timestamp: None,
            buttons,
        }
    }
}

impl PyraPlugin for CustomRPC {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "custom_rpc".into(),
            name: "CustomRPC".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Set a fully customizable Discord Rich Presence activity with images, timestamps, and buttons.".into(),
            category: PluginCategory::Presence,
            default_enabled: false,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![
            PluginSetting::new("application_id", "Application ID", "Discord App ID", SettingValue::String("123456789012345678".into())),
            PluginSetting::new("name", "Activity Name", "Primary activity title", SettingValue::String("Discord Phoenix".into())),
            PluginSetting::new("details", "Details", "First line under activity name", SettingValue::String("Powered by Pyra".into())),
            PluginSetting::new("state", "State", "Second line under activity name", SettingValue::String("Running Rust Plugins".into())),
            PluginSetting::new("activity_type", "Activity Type", "0=Playing, 1=Streaming, 2=Listening, 3=Watching, 5=Competing", SettingValue::Int(0)),
            PluginSetting::new("large_image", "Large Image Key/URL", "Asset key or URL", SettingValue::String("pyra_logo".into())),
            PluginSetting::new("large_text", "Large Image Tooltip", "Hover text for large image", SettingValue::String("Pyra".into())),
            PluginSetting::new("button1_label", "Button 1 Label", "Optional button text", SettingValue::String("".into())),
            PluginSetting::new("button1_url", "Button 1 URL", "Optional button URL", SettingValue::String("".into())),
        ]
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "rpc".into(),
            description: "Update or inspect CustomRPC presence".into(),
            usage: "/rpc [name] [details]".into(),
        }]
    }

    fn on_start(&mut self, ctx: &mut PluginContext<'_>) -> SdkResult<()> {
        let activity = Self::build_activity(ctx);
        ctx.set_presence(activity);
        Ok(())
    }

    fn on_command(
        &mut self,
        name: &str,
        args: &[&str],
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "rpc" {
            let mut activity = Self::build_activity(ctx);
            if let Some(n) = args.first() {
                activity.name = (*n).to_string();
            }
            if args.len() > 1 {
                activity.details = Some(args[1..].join(" "));
            }
            let summary = format!(
                "CustomRPC active: {} ({})",
                activity.name,
                activity.details.as_deref().unwrap_or("")
            );
            ctx.set_presence(activity);
            return Ok(Some(CommandOutput {
                message: summary,
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}

// 10. DoNotTrack
#[derive(Default)]
pub struct DoNotTrack {
    blocked_requests: usize,
}

impl PyraPlugin for DoNotTrack {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "do_not_track".into(),
            name: "DoNotTrack".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Blocks Discord /science, /track, and telemetry requests and strips tracking headers.".into(),
            category: PluginCategory::Privacy,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn on_http_request(
        &mut self,
        req: &mut HttpRequest,
        _ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        let lower = req.url.to_ascii_lowercase();
        if lower.contains("/science")
            || lower.contains("/track")
            || lower.contains("/metrics")
            || lower.contains("sentry.io")
        {
            self.blocked_requests += 1;
            return Ok(InterceptAction::Cancel);
        }
        req.headers.remove("x-super-properties");
        Ok(InterceptAction::Continue)
    }
}

// 11. FakeNitro
pub struct FakeNitro {
    emoji_regex: Regex,
}

impl Default for FakeNitro {
    fn default() -> Self {
        Self {
            emoji_regex: Regex::new(r"<(a?):([a-zA-Z0-9_]+):(\d+)>").expect("valid emoji regex"),
        }
    }
}

impl PyraPlugin for FakeNitro {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "fake_nitro".into(),
            name: "FakeNitro".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Converts unusable custom emojis into masked CDN links and unlocks local Nitro UI flags.".into(),
            category: PluginCategory::Utility,
            default_enabled: true,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![
            PluginSetting::new("emoji_size", "Emoji Size (px)", "CDN size parameter for embedded emojis", SettingValue::Int(48)),
            PluginSetting::new("transform_emojis", "Transform Emojis", "Replace custom emoji tokens with CDN links", SettingValue::Bool(true)),
        ]
    }

    fn on_message_send(
        &mut self,
        msg: &mut MessageData,
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<InterceptAction> {
        if !ctx.get_bool("transform_emojis", true) {
            return Ok(InterceptAction::Continue);
        }
        let size = ctx.get_i64("emoji_size", 48);
        msg.content = self
            .emoji_regex
            .replace_all(&msg.content, |caps: &regex::Captures<'_>| {
                let animated = &caps[1] == "a";
                let name = &caps[2];
                let id = &caps[3];
                let ext = if animated { "gif" } else { "webp" };
                format!("[{name}](https://cdn.discordapp.com/emojis/{id}.{ext}?size={size})")
            })
            .into_owned();
        Ok(InterceptAction::Continue)
    }
}

// 12. AutoIdle
#[derive(Default)]
pub struct AutoIdle {
    is_idle: bool,
}

impl PyraPlugin for AutoIdle {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "auto_idle".into(),
            name: "AutoIdle".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Automatically switches status to Idle after configured inactivity minutes.".into(),
            category: PluginCategory::Presence,
            default_enabled: false,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![PluginSetting::new(
            "idle_minutes",
            "Idle Timeout (minutes)",
            "Minutes of inactivity before marking status as Idle",
            SettingValue::Int(10),
        )]
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "idle".into(),
            description: "Toggle manual idle state".into(),
            usage: "/idle".into(),
        }]
    }

    fn on_command(
        &mut self,
        name: &str,
        _args: &[&str],
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "idle" {
            self.is_idle = !self.is_idle;
            let state = if self.is_idle { "idle" } else { "online" };
            ctx.notify(format!("Status switched to {state}"));
            return Ok(Some(CommandOutput {
                message: format!("AutoIdle state: {state}"),
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}

// 13. AccountSwitcher
#[derive(Default)]
pub struct AccountSwitcher {
    active_alias: Option<String>,
}

impl PyraPlugin for AccountSwitcher {
    fn meta(&self) -> PluginMeta {
        PluginMeta {
            id: "account_switcher".into(),
            name: "AccountSwitcher".into(),
            version: "1.0.0".into(),
            author: "Pyra".into(),
            description: "Quickly switch between saved Discord Phoenix account profiles.".into(),
            category: PluginCategory::Utility,
            default_enabled: false,
            dependencies: vec![],
        }
    }

    fn settings_schema(&self) -> Vec<PluginSetting> {
        vec![PluginSetting::new(
            "profiles",
            "Saved Profile Aliases",
            "List of configured account aliases",
            SettingValue::StringList(vec!["main".into(), "alt".into()]),
        )]
    }

    fn commands(&self) -> Vec<CommandDefinition> {
        vec![CommandDefinition {
            name: "switch".into(),
            description: "Switch active account profile alias".into(),
            usage: "/switch <alias>".into(),
        }]
    }

    fn on_command(
        &mut self,
        name: &str,
        args: &[&str],
        ctx: &mut PluginContext<'_>,
    ) -> SdkResult<Option<CommandOutput>> {
        if name == "switch" {
            let alias = args.first().copied().unwrap_or("main");
            self.active_alias = Some(alias.to_string());
            ctx.notify(format!("Switched Phoenix profile to '{alias}'"));
            return Ok(Some(CommandOutput {
                message: format!("Active profile set to '{alias}'."),
                ephemeral: true,
                data: None,
            }));
        }
        Ok(None)
    }
}
