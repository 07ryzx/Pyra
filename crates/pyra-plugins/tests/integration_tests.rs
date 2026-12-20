use std::collections::HashMap;
use pyra_core::PyraRuntime;
use pyra_plugins::register_all_builtin_plugins;
use pyra_sdk::{GatewayEvent, HttpRequest, InterceptAction, MessageData, SettingValue, UiSlot};

fn setup_runtime() -> PyraRuntime {
    let mut rt = PyraRuntime::new();
    register_all_builtin_plugins(&mut rt).expect("register all plugins");
    rt
}

#[test]
fn test_all_26_builtin_plugins_and_settings_category() {
    let mut rt = setup_runtime();
    assert_eq!(rt.plugin_count(), 26);
    assert!(rt.enabled_count() >= 18);

    let cat = rt.settings_category();
    assert_eq!(cat.title, "Pyra");
    assert_eq!(cat.pages.len(), 3);
    assert_eq!(cat.pages[0].title, "Pyra");
    assert_eq!(cat.pages[1].title, "Plugins");
    assert_eq!(cat.pages[1].tabs, vec!["Manage Plugins", "Catalog"]);
    assert_eq!(cat.pages[2].title, "Themes");
    assert_eq!(cat.pages[2].tabs, vec!["Manage Themes", "Catalog", "CSS Editor"]);

    let settings_ui = rt.collect_ui_slot(UiSlot::SettingsSection);
    assert_eq!(settings_ui.len(), 3);

    assert_eq!(rt.plugin_catalog(Some("Silent")).len(), 1);
    assert!(rt.theme_catalog(None).len() >= 6);
}

#[test]
fn test_read_all_messages_button() {
    let mut rt = setup_runtime();
    let mut ev = GatewayEvent {
        event_type: "MESSAGE_CREATE".into(),
        sequence: Some(1),
        data: serde_json::json!({ "channel_id": "1001" }),
    };
    rt.dispatch_gateway_event(&mut ev).unwrap();

    let ui = rt.collect_ui_slot(UiSlot::GuildListHeader);
    assert!(ui.iter().any(|el| el.label.contains("Read All (1)")));

    let out = rt.execute_command("readall", &[]).unwrap().unwrap();
    assert!(out.message.contains("Cleared 1 unread channels"));
}

#[test]
fn test_silent_typing_blocks_and_respects_allowlist() {
    let mut rt = setup_runtime();
    rt.enable_plugin("silent_typing").unwrap();
    rt.set_plugin_setting(
        "silent_typing",
        "allowlist_channels",
        SettingValue::StringList(vec!["555".into()]),
    )
    .unwrap();

    let mut blocked_req = HttpRequest {
        method: "POST".into(),
        url: "https://discord.com/api/v10/channels/999/typing".into(),
        headers: HashMap::new(),
        body: None,
    };
    assert_eq!(
        rt.dispatch_http_request(&mut blocked_req).unwrap(),
        InterceptAction::Cancel
    );

    let mut allowed_req = HttpRequest {
        method: "POST".into(),
        url: "https://discord.com/api/v10/channels/555/typing".into(),
        headers: HashMap::new(),
        body: None,
    };
    assert_eq!(
        rt.dispatch_http_request(&mut allowed_req).unwrap(),
        InterceptAction::Continue
    );
}

#[test]
fn test_translate_command_and_outgoing() {
    let mut rt = setup_runtime();
    let out = rt.execute_command("translate", &["es", "hello"]).unwrap().unwrap();
    assert_eq!(out.message, "hola");

    rt.set_plugin_setting("translate", "target_language", SettingValue::String("fr".into()))
        .unwrap();
    rt.set_plugin_setting("translate", "auto_translate_outgoing", SettingValue::Bool(true))
        .unwrap();

    let mut msg = MessageData {
        id: "1".into(),
        channel_id: "2".into(),
        guild_id: None,
        author_id: "3".into(),
        author_name: "User".into(),
        content: "hello".into(),
        flags: 0,
        attachments: vec![],
        edited: false,
        deleted: false,
        metadata: HashMap::new(),
    };
    rt.dispatch_message_send(&mut msg).unwrap();
    assert_eq!(msg.content, "bonjour");
}

#[test]
fn test_custom_rpc_presence() {
    let mut rt = setup_runtime();
    rt.set_plugin_setting("custom_rpc", "name", SettingValue::String("Pyra IDE".into()))
        .unwrap();
    rt.enable_plugin("custom_rpc").unwrap();
    let presence = rt.current_presence().expect("presence should be set");
    assert_eq!(presence.name, "Pyra IDE");

    let out = rt
        .execute_command("rpc", &["Phoenix", "Testing", "Rust"])
        .unwrap()
        .unwrap();
    assert!(out.message.contains("Phoenix"));
    assert_eq!(rt.current_presence().unwrap().name, "Phoenix");
}

#[test]
fn test_do_not_track_and_clear_urls_and_fake_nitro() {
    let mut rt = setup_runtime();

    let mut telemetry = HttpRequest {
        method: "POST".into(),
        url: "https://discord.com/api/v10/science".into(),
        headers: HashMap::from([("x-super-properties".into(), "abc".into())]),
        body: None,
    };
    assert_eq!(
        rt.dispatch_http_request(&mut telemetry).unwrap(),
        InterceptAction::Cancel
    );

    let mut msg = MessageData {
        id: "10".into(),
        channel_id: "20".into(),
        guild_id: None,
        author_id: "30".into(),
        author_name: "Amine".into(),
        content: "See https://example.com/?utm_source=dc&keep=1 <a:wave:987654>".into(),
        flags: 0,
        attachments: vec![],
        edited: false,
        deleted: false,
        metadata: HashMap::new(),
    };
    rt.dispatch_message_send(&mut msg).unwrap();
    assert!(!msg.content.contains("utm_source"));
    assert!(msg.content.contains("keep=1"));
    assert!(msg.content.contains("https://cdn.discordapp.com/emojis/987654.gif?size=48"));
}
