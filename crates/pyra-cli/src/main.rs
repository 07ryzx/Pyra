use clap::{Parser, Subcommand};
use std::collections::HashMap;
use std::path::PathBuf;
use pyra_core::PyraRuntime;
use pyra_injector::{
    default_pyra_data_dir, discover_phoenix_installs, install_pyra, repair_pyra, uninstall_pyra,
};
use pyra_plugins::register_all_builtin_plugins;
use pyra_sdk::{GatewayEvent, HttpRequest, InterceptAction, MessageData, UiSlot};
use pyra_theming::{NodeQuery, Stylesheet};

#[derive(Parser)]
#[command(name = "pyra", version, about = "Pyra: Rust Plugins, Themes & CSS Styling for Discord Phoenix")]
struct Cli {
    #[arg(long, global = true)]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Plugins {
        #[command(subcommand)]
        action: PluginAction,
    },
    Themes {
        #[command(subcommand)]
        action: ThemeAction,
    },
    Css {
        css: String,
    },
    Install {
        #[arg(long)]
        target: PathBuf,
    },
    Uninstall {
        #[arg(long)]
        target: PathBuf,
    },
    Repair {
        #[arg(long)]
        target: PathBuf,
    },
    Status,
    Demo,
}

#[derive(Subcommand)]
enum PluginAction {
    List,
    Catalog { query: Option<String> },
    Enable { id: String },
    Disable { id: String },
}

#[derive(Subcommand)]
enum ThemeAction {
    List,
    Catalog { query: Option<String> },
    Apply { id: String },
    Validate { path: PathBuf },
}

fn build_runtime(config_path: Option<PathBuf>) -> Result<PyraRuntime, Box<dyn std::error::Error>> {
    let mut rt = PyraRuntime::new();
    register_all_builtin_plugins(&mut rt)?;
    if let Some(path) = config_path {
        rt = rt.with_config_path(path)?;
    }
    Ok(rt)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    let cfg_path = cli
        .config
        .unwrap_or_else(|| default_pyra_data_dir().join("pyra-config.json"));

    match cli.command {
        Commands::Plugins { action } => match action {
            PluginAction::List => {
                let rt = build_runtime(Some(cfg_path))?;
                println!(
                    "Pyra Built-in Rust Plugins ({} total, {} enabled):",
                    rt.plugin_count(),
                    rt.enabled_count()
                );
                for (meta, enabled) in rt.list_plugins() {
                    let state = if enabled { "ON " } else { "OFF" };
                    println!(
                        "  [{state}] {:<26} ({:<10}) - {}",
                        meta.name, meta.category, meta.description
                    );
                }
            }
            PluginAction::Catalog { query } => {
                let rt = build_runtime(Some(cfg_path))?;
                for entry in rt.plugin_catalog(query.as_deref()) {
                    println!("  [{}] {} v{} - {}", entry.id, entry.name, entry.version, entry.description);
                }
            }
            PluginAction::Enable { id } => {
                let mut rt = build_runtime(Some(cfg_path.clone()))?;
                rt.enable_plugin(&id)?;
                rt.export_config().save_to_file(&cfg_path)?;
                println!("Enabled plugin '{id}'.");
            }
            PluginAction::Disable { id } => {
                let mut rt = build_runtime(Some(cfg_path.clone()))?;
                rt.disable_plugin(&id)?;
                rt.export_config().save_to_file(&cfg_path)?;
                println!("Disabled plugin '{id}'.");
            }
        },
        Commands::Themes { action } => match action {
            ThemeAction::List => {
                let rt = build_runtime(Some(cfg_path))?;
                println!("Pyra Themes:");
                for t in rt.themes.list_themes() {
                    let state = if t.enabled { "ACTIVE" } else { "      " };
                    println!("  [{state}] {} ({}) by {} - {}", t.id, t.name, t.author, t.description);
                }
            }
            ThemeAction::Catalog { query } => {
                let rt = build_runtime(Some(cfg_path))?;
                for t in rt.theme_catalog(query.as_deref()) {
                    let badge = if t.installed { "INSTALLED" } else { "AVAILABLE" };
                    println!("  [{badge}] {} ({}) - {}", t.id, t.name, t.description);
                }
            }
            ThemeAction::Apply { id } => {
                let mut rt = build_runtime(Some(cfg_path.clone()))?;
                rt.themes.apply_exclusive(&id)?;
                rt.export_config().save_to_file(&cfg_path)?;
                println!("Applied theme '{id}'.");
            }
            ThemeAction::Validate { path } => {
                let raw = std::fs::read_to_string(&path)?;
                let sheet = Stylesheet::parse(&raw)?;
                println!(
                    "Valid CSS stylesheet: {} variables, {} rules, {} @imports.",
                    sheet.variables.len(),
                    sheet.rules.len(),
                    sheet.imports.len()
                );
            }
        },
        Commands::Css { css } => {
            let mut rt = build_runtime(None)?;
            rt.themes.set_quick_css(css);
            let style = rt.resolve_ui_style(&NodeQuery {
                tag: "div",
                id: None,
                classes: &["phoenix-app"],
            })?;
            println!("Computed .phoenix-app style: {:?}", style.properties);
        }
        Commands::Install { target } => {
            let rt = build_runtime(None)?;
            let data_dir = default_pyra_data_dir();
            let manifest = install_pyra(&target, &data_dir, &rt.export_config())?;
            println!(
                "Installed Pyra v{} into {} (config: {})",
                manifest.pyra_version,
                manifest.target_dir.display(),
                manifest.config_file.display()
            );
        }
        Commands::Uninstall { target } => {
            if uninstall_pyra(&target)? {
                println!("Uninstalled Pyra from {}", target.display());
            } else {
                println!("No Pyra installation found in {}", target.display());
            }
        }
        Commands::Repair { target } => {
            let rt = build_runtime(None)?;
            let data_dir = default_pyra_data_dir();
            let manifest = repair_pyra(&target, &data_dir, &rt.export_config())?;
            println!("Repaired Pyra v{} in {}", manifest.pyra_version, manifest.target_dir.display());
        }
        Commands::Status => {
            let installs = discover_phoenix_installs();
            let rt = build_runtime(Some(cfg_path.clone()))?;
            println!("Pyra Data Dir:    {}", default_pyra_data_dir().display());
            println!("Config File:      {}", cfg_path.display());
            println!(
                "Plugins:          {} registered ({} enabled)",
                rt.plugin_count(),
                rt.enabled_count()
            );
            if installs.is_empty() {
                println!("Phoenix Installs: None auto-detected");
            } else {
                for inst in installs {
                    println!("Phoenix Install:  {} -> {}", inst.channel, inst.root_dir.display());
                }
            }
        }
        Commands::Demo => run_demo()?,
    }
    Ok(())
}

fn run_demo() -> Result<(), Box<dyn std::error::Error>> {
    let mut rt = build_runtime(None)?;
    rt.enable_plugin("silent_typing")?;
    rt.enable_plugin("custom_rpc")?;
    rt.themes.apply_exclusive("catppuccin-mocha")?;
    rt.themes.set_quick_css(".pyra-button { border-radius: 14px; }");

    println!("=== Pyra (Discord Phoenix) Live Demo ===");
    println!("Settings Category: {}", rt.settings_category().title);
    for page in rt.settings_category().pages {
        println!("  - {} ({:?})", page.title, page.tabs);
    }

    let app_style = rt.resolve_ui_style(&NodeQuery {
        tag: "div",
        id: None,
        classes: &["phoenix-app"],
    })?;
    println!(
        "[Theme: Catppuccin Mocha] .phoenix-app background = {:?}",
        app_style.background_color().map(|c| c.to_hex())
    );

    let mut typing_req = HttpRequest {
        method: "POST".into(),
        url: "https://discord.com/api/v10/channels/12345/typing".into(),
        headers: HashMap::new(),
        body: None,
    };
    let action = rt.dispatch_http_request(&mut typing_req)?;
    println!("[SilentTyping] POST /typing -> {:?}", action);

    let mut msg_event = GatewayEvent {
        event_type: "MESSAGE_CREATE".into(),
        sequence: Some(1),
        data: serde_json::json!({ "channel_id": "999" }),
    };
    rt.dispatch_gateway_event(&mut msg_event)?;
    let guild_header = rt.collect_ui_slot(UiSlot::GuildListHeader);
    println!("[ReadAllMessagesButton] UI Slot: {:?}", guild_header.iter().map(|e| &e.label).collect::<Vec<_>>());
    let readall_out = rt.execute_command("readall", &[])?;
    println!("[ReadAllMessagesButton] /readall -> {:?}", readall_out.map(|o| o.message));

    let tr_out = rt.execute_command("translate", &["es", "hello"])?;
    println!("[Translate] /translate es hello -> {:?}", tr_out.map(|o| o.message));

    println!("[CustomRPC] Active Presence: {:?}", rt.current_presence().map(|p| (&p.name, &p.details)));

    let mut msg = MessageData {
        id: "1".into(),
        channel_id: "999".into(),
        guild_id: None,
        author_id: "42".into(),
        author_name: "Amine".into(),
        content: "Check https://example.com/?utm_source=x&id=7 <:rust:123456>".into(),
        flags: 0,
        attachments: vec![],
        edited: false,
        deleted: false,
        metadata: HashMap::new(),
    };
    rt.dispatch_message_send(&mut msg)?;
    println!("[ClearURLs + FakeNitro] Outgoing message -> {}", msg.content);

    Ok(())
}
