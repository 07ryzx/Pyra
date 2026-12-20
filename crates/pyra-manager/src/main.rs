#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::path::PathBuf;
use pyra_core::PyraRuntime;
use pyra_injector::{
    default_pyra_data_dir, discover_phoenix_installs, install_pyra, is_pyra_installed, repair_pyra,
    uninstall_pyra, PhoenixInstall,
};
use pyra_plugins::register_all_builtin_plugins;
use pyra_theming::Stylesheet;

// Discord Dark Palette
const BG_TERTIARY: egui::Color32 = egui::Color32::from_rgb(30, 31, 34); // #1e1f22
const BG_SECONDARY: egui::Color32 = egui::Color32::from_rgb(43, 45, 49); // #2b2d31
const BG_PRIMARY: egui::Color32 = egui::Color32::from_rgb(49, 51, 56); // #313338
const BG_CARD: egui::Color32 = egui::Color32::from_rgb(35, 36, 40); // #232428
const BLURPLE: egui::Color32 = egui::Color32::from_rgb(88, 101, 242); // #5865f2
const GREEN: egui::Color32 = egui::Color32::from_rgb(35, 165, 90); // #23a55a
const RED: egui::Color32 = egui::Color32::from_rgb(218, 55, 60); // #da373c
const TEXT_NORMAL: egui::Color32 = egui::Color32::from_rgb(242, 243, 245);
const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(148, 155, 164);

#[derive(PartialEq, Eq, Clone, Copy)]
enum NavTab {
    Installer,
    PyraSettings,
    PluginsCatalog,
    ThemesAndCss,
}

struct PyraManagerApp {
    installs: Vec<PhoenixInstall>,
    selected_idx: usize,
    custom_path: String,
    active_tab: NavTab,
    logs: Vec<String>,
    runtime: PyraRuntime,
    plugin_search: String,
    quick_css_buf: String,
    css_status: String,
}

impl PyraManagerApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_PRIMARY;
        visuals.window_fill = BG_PRIMARY;
        visuals.widgets.noninteractive.bg_fill = BG_SECONDARY;
        visuals.widgets.inactive.bg_fill = BG_CARD;
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(64, 66, 73);
        visuals.widgets.active.bg_fill = BLURPLE;
        visuals.selection.bg_fill = BLURPLE;
        cc.egui_ctx.set_visuals(visuals);

        let mut rt = PyraRuntime::new();
        let _ = register_all_builtin_plugins(&mut rt);

        let installs = discover_phoenix_installs();
        let default_custom = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("DiscordPhoenix")
            .display()
            .to_string();

        let mut logs = vec![format!(
            "PyraManager v1.0.0 ready. {} built-in Rust plugins loaded.",
            rt.plugin_count()
        )];
        if installs.is_empty() {
            logs.push("No Discord Phoenix install auto-detected. Enter or select a target path.".into());
        } else {
            logs.push(format!("Detected {} Discord Phoenix installation(s).", installs.len()));
        }

        Self {
            installs,
            selected_idx: 0,
            custom_path: default_custom,
            active_tab: NavTab::Installer,
            logs,
            runtime: rt,
            plugin_search: String::new(),
            quick_css_buf: "/* Pyra QuickCSS */\n.phoenix-app {\n  --brand-experiment: #5865f2;\n}\n".into(),
            css_status: "CSS valid".into(),
        }
    }

    fn current_target_dir(&self) -> PathBuf {
        if let Some(inst) = self.installs.get(self.selected_idx) {
            inst.root_dir.clone()
        } else {
            PathBuf::from(self.custom_path.trim())
        }
    }

    fn log(&mut self, msg: impl Into<String>) {
        self.logs.push(msg.into());
        if self.logs.len() > 8 {
            self.logs.remove(0);
        }
    }
}

impl eframe::App for PyraManagerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Custom Borderless Discord Titlebar
        egui::TopBottomPanel::top("pyra_titlebar")
            .exact_height(36.0)
            .frame(egui::Frame::none().fill(BG_TERTIARY).inner_margin(egui::Margin::symmetric(12.0, 6.0)))
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let title_resp = ui.interact(
                        ui.max_rect(),
                        ui.id().with("title_drag"),
                        egui::Sense::click_and_drag(),
                    );
                    if title_resp.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }

                    ui.colored_label(BLURPLE, egui::RichText::new("◆").size(16.0).strong());
                    ui.colored_label(
                        TEXT_NORMAL,
                        egui::RichText::new("PyraManager  v1.0.0").size(13.0).strong(),
                    );
                    ui.colored_label(
                        TEXT_MUTED,
                        egui::RichText::new("— Discord Phoenix Mod").size(12.0),
                    );

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let close_btn = egui::Button::new(
                            egui::RichText::new("✕").color(TEXT_NORMAL).size(13.0),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .frame(false);
                        if ui.add(close_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        ui.add_space(6.0);

                        let min_btn = egui::Button::new(
                            egui::RichText::new("—").color(TEXT_MUTED).size(13.0),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .frame(false);
                        if ui.add(min_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                    });
                });
            });

        // Discord-style Left Sidebar
        egui::SidePanel::left("pyra_sidebar")
            .exact_width(210.0)
            .frame(egui::Frame::none().fill(BG_SECONDARY).inner_margin(egui::Margin::same(12.0)))
            .show(ctx, |ui| {
                ui.colored_label(
                    TEXT_MUTED,
                    egui::RichText::new("PYRA MANAGER").size(11.0).strong(),
                );
                ui.add_space(6.0);

                self.nav_button(ui, NavTab::Installer, "  #  Install & Repair");

                ui.add_space(16.0);
                ui.colored_label(
                    TEXT_MUTED,
                    egui::RichText::new("PYRA SETTINGS").size(11.0).strong(),
                );
                ui.add_space(6.0);

                self.nav_button(ui, NavTab::PyraSettings, "  ⚙  Pyra");
                self.nav_button(ui, NavTab::PluginsCatalog, "  🧩  Plugins & Catalog");
                self.nav_button(ui, NavTab::ThemesAndCss, "  🎨  Themes & CSS");

                ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
                    ui.colored_label(
                        TEXT_MUTED,
                        egui::RichText::new(format!(
                            "Plugins: {} | Themes: {}",
                            self.runtime.plugin_count(),
                            self.runtime.themes.list_themes().len()
                        ))
                        .size(11.0),
                    );
                    ui.colored_label(
                        TEXT_MUTED,
                        egui::RichText::new("MIT Open Source • GitHub").size(10.5),
                    );
                });
            });

        // Main Discord Content Area
        egui::CentralPanel::default()
            .frame(egui::Frame::none().fill(BG_PRIMARY).inner_margin(egui::Margin::same(20.0)))
            .show(ctx, |ui| match self.active_tab {
                NavTab::Installer => self.render_installer(ui),
                NavTab::PyraSettings => self.render_pyra_settings(ui),
                NavTab::PluginsCatalog => self.render_plugins_catalog(ui),
                NavTab::ThemesAndCss => self.render_themes_css(ui),
            });
    }
}

impl PyraManagerApp {
    fn nav_button(&mut self, ui: &mut egui::Ui, tab: NavTab, label: &str) {
        let active = self.active_tab == tab;
        let fill = if active {
            egui::Color32::from_rgb(64, 66, 73)
        } else {
            egui::Color32::TRANSPARENT
        };
        let text_color = if active { TEXT_NORMAL } else { TEXT_MUTED };
        let btn = egui::Button::new(egui::RichText::new(label).color(text_color).size(13.5))
            .fill(fill)
            .rounding(egui::Rounding::same(6.0))
            .min_size(egui::vec2(ui.available_width(), 32.0));
        if ui.add(btn).clicked() {
            self.active_tab = tab;
        }
        ui.add_space(2.0);
    }

    fn render_installer(&mut self, ui: &mut egui::Ui) {
        ui.colored_label(
            TEXT_NORMAL,
            egui::RichText::new("Pyra for Discord Phoenix").size(20.0).strong(),
        );
        ui.colored_label(
            TEXT_MUTED,
            "Manage your Pyra installation (Rust Plugins, Themes, and CSS Styling).",
        );
        ui.add_space(16.0);

        // Target Card
        egui::Frame::none()
            .fill(BG_CARD)
            .rounding(egui::Rounding::same(8.0))
            .inner_margin(egui::Margin::same(14.0))
            .show(ui, |ui| {
                ui.colored_label(TEXT_NORMAL, egui::RichText::new("Target Phoenix Installation").strong());
                ui.add_space(6.0);

                if !self.installs.is_empty() {
                    for (idx, inst) in self.installs.iter().enumerate() {
                        let selected = self.selected_idx == idx;
                        ui.radio_value(
                            &mut self.selected_idx,
                            idx,
                            format!("{} ({})", inst.channel, inst.root_dir.display()),
                        );
                        let _ = selected;
                    }
                    ui.add_space(6.0);
                }

                ui.horizontal(|ui| {
                    ui.colored_label(TEXT_MUTED, "Path:");
                    ui.add(
                        egui::TextEdit::singleline(&mut self.custom_path)
                            .desired_width(ui.available_width() - 10.0),
                    );
                });

                ui.add_space(8.0);
                let target = self.current_target_dir();
                let installed = is_pyra_installed(&target);
                let (badge_text, badge_col) = if installed {
                    ("● Pyra Installed", GREEN)
                } else {
                    ("○ Not Installed", TEXT_MUTED)
                };
                ui.colored_label(badge_col, egui::RichText::new(badge_text).strong());
            });

        ui.add_space(16.0);

        // Action Buttons: Install, Uninstall, Repair
        ui.horizontal(|ui| {
            let install_btn = egui::Button::new(
                egui::RichText::new("Install Pyra").color(TEXT_NORMAL).strong(),
            )
            .fill(BLURPLE)
            .rounding(egui::Rounding::same(6.0))
            .min_size(egui::vec2(130.0, 38.0));

            if ui.add(install_btn).clicked() {
                let target = self.current_target_dir();
                let data_dir = default_pyra_data_dir();
                let _ = std::fs::create_dir_all(&target);
                match install_pyra(&target, &data_dir, &self.runtime.export_config()) {
                    Ok(m) => self.log(format!("Installed Pyra v{} into {}", m.pyra_version, m.target_dir.display())),
                    Err(e) => self.log(format!("Install failed: {e}")),
                }
            }

            ui.add_space(8.0);

            let repair_btn = egui::Button::new(
                egui::RichText::new("Repair").color(TEXT_NORMAL).strong(),
            )
            .fill(GREEN)
            .rounding(egui::Rounding::same(6.0))
            .min_size(egui::vec2(110.0, 38.0));

            if ui.add(repair_btn).clicked() {
                let target = self.current_target_dir();
                let data_dir = default_pyra_data_dir();
                let _ = std::fs::create_dir_all(&target);
                match repair_pyra(&target, &data_dir, &self.runtime.export_config()) {
                    Ok(m) => self.log(format!("Repaired Pyra v{} in {}", m.pyra_version, m.target_dir.display())),
                    Err(e) => self.log(format!("Repair failed: {e}")),
                }
            }

            ui.add_space(8.0);

            let uninstall_btn = egui::Button::new(
                egui::RichText::new("Uninstall").color(TEXT_NORMAL).strong(),
            )
            .fill(RED)
            .rounding(egui::Rounding::same(6.0))
            .min_size(egui::vec2(110.0, 38.0));

            if ui.add(uninstall_btn).clicked() {
                let target = self.current_target_dir();
                match uninstall_pyra(&target) {
                    Ok(true) => self.log(format!("Uninstalled Pyra from {}", target.display())),
                    Ok(false) => self.log(format!("Pyra was not installed in {}", target.display())),
                    Err(e) => self.log(format!("Uninstall failed: {e}")),
                }
            }
        });

        ui.add_space(16.0);

        // Activity Log
        egui::Frame::none()
            .fill(BG_CARD)
            .rounding(egui::Rounding::same(8.0))
            .inner_margin(egui::Margin::same(12.0))
            .show(ui, |ui| {
                ui.colored_label(TEXT_MUTED, egui::RichText::new("ACTIVITY LOG").size(11.0).strong());
                ui.add_space(4.0);
                for line in &self.logs {
                    ui.colored_label(TEXT_NORMAL, egui::RichText::new(line).size(12.0).monospace());
                }
            });
    }

    fn render_pyra_settings(&mut self, ui: &mut egui::Ui) {
        ui.colored_label(TEXT_NORMAL, egui::RichText::new("Settings  ›  Pyra").size(18.0).strong());
        ui.colored_label(TEXT_MUTED, "Core Pyra settings injected into Discord Phoenix Settings.");
        ui.add_space(12.0);

        egui::Frame::none()
            .fill(BG_CARD)
            .rounding(egui::Rounding::same(8.0))
            .inner_margin(egui::Margin::same(14.0))
            .show(ui, |ui| {
                ui.checkbox(&mut self.runtime.general.safe_mode, "Safe Mode (disable plugins on startup)");
                ui.checkbox(&mut self.runtime.general.auto_update, "Auto-Update Pyra & Built-in Plugins");
                ui.checkbox(&mut self.runtime.general.hot_reload_css, "Hot-Reload CSS & Themes");
                ui.checkbox(&mut self.runtime.general.developer_mode, "Developer Mode & Node Inspector");
                ui.checkbox(&mut self.runtime.general.show_notifications, "Show Toast Notifications");
            });
    }

    fn render_plugins_catalog(&mut self, ui: &mut egui::Ui) {
        ui.colored_label(TEXT_NORMAL, egui::RichText::new("Settings  ›  Pyra  ›  Plugins").size(18.0).strong());
        ui.horizontal(|ui| {
            ui.colored_label(TEXT_MUTED, "Search Catalog:");
            ui.text_edit_singleline(&mut self.plugin_search);
        });
        ui.add_space(8.0);

        let query = if self.plugin_search.trim().is_empty() {
            None
        } else {
            Some(self.plugin_search.clone())
        };
        let entries = self.runtime.plugin_catalog(query.as_deref());

        egui::ScrollArea::vertical().show(ui, |ui| {
            for entry in entries {
                egui::Frame::none()
                    .fill(BG_CARD)
                    .rounding(egui::Rounding::same(6.0))
                    .inner_margin(egui::Margin::same(10.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.colored_label(
                                    TEXT_NORMAL,
                                    egui::RichText::new(format!("{}  v{}", entry.name, entry.version)).strong(),
                                );
                                ui.colored_label(TEXT_MUTED, egui::RichText::new(&entry.description).size(12.0));
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                let label = if entry.enabled { "Enabled" } else { "Disabled" };
                                let col = if entry.enabled { GREEN } else { BG_SECONDARY };
                                if ui.add(egui::Button::new(label).fill(col)).clicked() {
                                    if entry.enabled {
                                        let _ = self.runtime.disable_plugin(&entry.id);
                                    } else {
                                        let _ = self.runtime.enable_plugin(&entry.id);
                                    }
                                }
                            });
                        });
                    });
                ui.add_space(6.0);
            }
        });
    }

    fn render_themes_css(&mut self, ui: &mut egui::Ui) {
        ui.colored_label(TEXT_NORMAL, egui::RichText::new("Settings  ›  Pyra  ›  Themes & CSS Editor").size(18.0).strong());
        ui.add_space(8.0);

        for theme in self.runtime.theme_catalog(None) {
            egui::Frame::none()
                .fill(BG_CARD)
                .rounding(egui::Rounding::same(6.0))
                .inner_margin(egui::Margin::same(10.0))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.colored_label(TEXT_NORMAL, egui::RichText::new(&theme.name).strong());
                        ui.colored_label(TEXT_MUTED, format!("by {} — {}", theme.author, theme.description));
                    });
                });
            ui.add_space(4.0);
        }

        ui.add_space(10.0);
        ui.colored_label(TEXT_MUTED, egui::RichText::new("CUSTOM CSS EDITOR").size(11.0).strong());
        ui.add(
            egui::TextEdit::multiline(&mut self.quick_css_buf)
                .code_editor()
                .desired_rows(6)
                .desired_width(ui.available_width()),
        );
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            if ui.add(egui::Button::new("Validate & Apply CSS").fill(BLURPLE)).clicked() {
                match Stylesheet::parse(&self.quick_css_buf) {
                    Ok(s) => {
                        self.runtime.themes.set_quick_css(&self.quick_css_buf);
                        self.css_status = format!("Applied ({} rules, {} vars)", s.rules.len(), s.variables.len());
                    }
                    Err(e) => self.css_status = format!("CSS Error: {e}"),
                }
            }
            ui.colored_label(TEXT_MUTED, &self.css_status);
        });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PyraManager")
            .with_inner_size([860.0, 560.0])
            .with_min_inner_size([720.0, 480.0])
            .with_decorations(false)
            .with_transparent(false),
        ..Default::default()
    };

    eframe::run_native(
        "PyraManager",
        options,
        Box::new(|cc| Ok(Box::new(PyraManagerApp::new(cc)))),
    )
}
