#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use eframe::egui;
use std::path::PathBuf;
use pyra_core::PyraRuntime;
use pyra_injector::{
    default_pyra_data_dir, discover_phoenix_installs, install_pyra, is_pyra_installed, repair_pyra,
    uninstall_pyra, PhoenixInstall,
};
use pyra_plugins::register_all_builtin_plugins;

// Discord Dark + Blurple Palette
const BG_TITLEBAR: egui::Color32 = egui::Color32::from_rgb(30, 31, 34); // #1e1f22
const BG_WINDOW: egui::Color32 = egui::Color32::from_rgb(49, 51, 56); // #313338
const BG_SURFACE: egui::Color32 = egui::Color32::from_rgb(43, 45, 49); // #2b2d31
const BG_INPUT: egui::Color32 = egui::Color32::from_rgb(30, 31, 34); // #1e1f22
const BORDER_SUBTLE: egui::Color32 = egui::Color32::from_rgb(63, 65, 71); // #3f4147

const BLURPLE: egui::Color32 = egui::Color32::from_rgb(88, 101, 242); // #5865f2
const BLURPLE_SOFT: egui::Color32 = egui::Color32::from_rgba_premultiplied(88, 101, 242, 32);
const BTN_SECONDARY: egui::Color32 = egui::Color32::from_rgb(78, 80, 88); // #4e5058
const BTN_DANGER: egui::Color32 = egui::Color32::from_rgb(218, 55, 60); // #da373c
const STATUS_GREEN: egui::Color32 = egui::Color32::from_rgb(35, 165, 90); // #23a55a

const TEXT_PRIMARY: egui::Color32 = egui::Color32::from_rgb(242, 243, 245); // #f2f3f5
const TEXT_SECONDARY: egui::Color32 = egui::Color32::from_rgb(181, 186, 193); // #b5bac1
const TEXT_MUTED: egui::Color32 = egui::Color32::from_rgb(148, 155, 164); // #949ba4

struct PyraManagerApp {
    installs: Vec<PhoenixInstall>,
    selected_idx: usize,
    custom_path: String,
    status_message: String,
    status_is_error: bool,
    runtime: PyraRuntime,
}

impl PyraManagerApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::dark();
        visuals.panel_fill = BG_WINDOW;
        visuals.window_fill = BG_WINDOW;
        visuals.extreme_bg_color = BG_INPUT;
        visuals.widgets.noninteractive.bg_fill = BG_SURFACE;
        visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.inactive.bg_fill = BTN_SECONDARY;
        visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, TEXT_PRIMARY);
        visuals.widgets.hovered.bg_fill = egui::Color32::from_rgb(101, 108, 245);
        visuals.widgets.active.bg_fill = BLURPLE;
        visuals.selection.bg_fill = BLURPLE;
        visuals.selection.stroke = egui::Stroke::new(1.0_f32, TEXT_PRIMARY);
        cc.egui_ctx.set_visuals(visuals);

        let mut rt = PyraRuntime::new();
        let _ = register_all_builtin_plugins(&mut rt);

        let installs = discover_phoenix_installs();
        let default_custom = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("DiscordPhoenix")
            .display()
            .to_string();

        let status_message = if installs.is_empty() {
            "Ready — select or enter your Discord Phoenix folder.".to_string()
        } else {
            format!("Detected {} Discord Phoenix installation(s).", installs.len())
        };

        Self {
            installs,
            selected_idx: 0,
            custom_path: default_custom,
            status_message,
            status_is_error: false,
            runtime: rt,
        }
    }

    fn current_target_dir(&self) -> PathBuf {
        if let Some(inst) = self.installs.get(self.selected_idx) {
            inst.root_dir.clone()
        } else {
            PathBuf::from(self.custom_path.trim())
        }
    }
}

impl eframe::App for PyraManagerApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // 1. Clean Borderless Discord Titlebar
        egui::TopBottomPanel::top("pyra_titlebar")
            .exact_height(38.0)
            .frame(
                egui::Frame::none()
                    .fill(BG_TITLEBAR)
                    .inner_margin(egui::Margin::symmetric(14.0, 0.0)),
            )
            .show(ctx, |ui| {
                ui.horizontal_centered(|ui| {
                    let drag_rect = ui.available_rect_before_wrap();
                    let drag_resp = ui.interact(
                        egui::Rect::from_min_size(
                            drag_rect.min,
                            egui::vec2((drag_rect.width() - 68.0).max(40.0), drag_rect.height()),
                        ),
                        ui.id().with("title_drag"),
                        egui::Sense::click_and_drag(),
                    );
                    if drag_resp.drag_started_by(egui::PointerButton::Primary) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
                    }

                    // Blurple diamond logo mark
                    ui.colored_label(BLURPLE, egui::RichText::new("◆").size(15.0).strong());
                    ui.add_space(4.0);
                    ui.colored_label(
                        TEXT_PRIMARY,
                        egui::RichText::new("PyraManager").size(13.0).strong(),
                    );
                    ui.add_space(4.0);
                    egui::Frame::none()
                        .fill(BLURPLE_SOFT)
                        .rounding(egui::Rounding::same(4.0))
                        .inner_margin(egui::Margin::symmetric(6.0, 2.0))
                        .show(ui, |ui| {
                            ui.colored_label(
                                BLURPLE,
                                egui::RichText::new("v1.0.0").size(10.5).strong(),
                            );
                        });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let close_btn = egui::Button::new(
                            egui::RichText::new("✕").color(TEXT_SECONDARY).size(13.0),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .min_size(egui::vec2(26.0, 26.0))
                        .rounding(egui::Rounding::same(4.0));
                        if ui.add(close_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                        }

                        let min_btn = egui::Button::new(
                            egui::RichText::new("—").color(TEXT_SECONDARY).size(13.0),
                        )
                        .fill(egui::Color32::TRANSPARENT)
                        .min_size(egui::vec2(26.0, 26.0))
                        .rounding(egui::Rounding::same(4.0));
                        if ui.add(min_btn).clicked() {
                            ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                        }
                    });
                });
            });

        // 2. Clean Main Panel (No cluttered sidebar — Settings live in Discord)
        egui::CentralPanel::default()
            .frame(
                egui::Frame::none()
                    .fill(BG_WINDOW)
                    .inner_margin(egui::Margin::same(24.0)),
            )
            .show(ctx, |ui| {
                let target = self.current_target_dir();
                let installed = is_pyra_installed(&target);

                // Header Row
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.colored_label(
                            TEXT_PRIMARY,
                            egui::RichText::new("Pyra for Discord Phoenix").size(20.0).strong(),
                        );
                        ui.add_space(2.0);
                        ui.colored_label(
                            TEXT_SECONDARY,
                            egui::RichText::new("Manage your Pyra installation. Configure plugins & themes inside Discord Settings.")
                                .size(12.5),
                        );
                    });

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (dot, label, bg, fg) = if installed {
                            ("●", "Installed", egui::Color32::from_rgba_premultiplied(35, 165, 90, 28), STATUS_GREEN)
                        } else {
                            ("○", "Not Installed", BG_SURFACE, TEXT_MUTED)
                        };
                        egui::Frame::none()
                            .fill(bg)
                            .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .rounding(egui::Rounding::same(12.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 4.0))
                            .show(ui, |ui| {
                                ui.colored_label(
                                    fg,
                                    egui::RichText::new(format!("{dot} {label}")).size(11.5).strong(),
                                );
                            });
                    });
                });

                ui.add_space(20.0);

                // Target Installation Card
                egui::Frame::none()
                    .fill(BG_SURFACE)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                    .rounding(egui::Rounding::same(10.0))
                    .inner_margin(egui::Margin::same(16.0))
                    .show(ui, |ui| {
                        ui.colored_label(
                            TEXT_MUTED,
                            egui::RichText::new("DISCORD PHOENIX LOCATION").size(11.0).strong(),
                        );
                        ui.add_space(8.0);

                        if !self.installs.is_empty() {
                            for (idx, inst) in self.installs.iter().enumerate() {
                                ui.radio_value(
                                    &mut self.selected_idx,
                                    idx,
                                    egui::RichText::new(format!(
                                        "{}  —  {}",
                                        inst.channel,
                                        inst.root_dir.display()
                                    ))
                                    .color(TEXT_PRIMARY)
                                    .size(13.0),
                                );
                            }
                            ui.add_space(8.0);
                        }

                        egui::Frame::none()
                            .fill(BG_INPUT)
                            .stroke(egui::Stroke::new(1.0_f32, BORDER_SUBTLE))
                            .rounding(egui::Rounding::same(6.0))
                            .inner_margin(egui::Margin::symmetric(10.0, 6.0))
                            .show(ui, |ui| {
                                ui.add(
                                    egui::TextEdit::singleline(&mut self.custom_path)
                                        .frame(false)
                                        .text_color(TEXT_PRIMARY)
                                        .desired_width(ui.available_width()),
                                );
                            });
                    });

                ui.add_space(20.0);

                // Action Buttons Row (Install = Blurple, Repair = Secondary, Uninstall = Danger)
                let btn_width = (ui.available_width() - 20.0) / 3.0;
                ui.horizontal(|ui| {
                    let install_btn = egui::Button::new(
                        egui::RichText::new("Install").color(TEXT_PRIMARY).size(14.0).strong(),
                    )
                    .fill(BLURPLE)
                    .rounding(egui::Rounding::same(8.0))
                    .min_size(egui::vec2(btn_width, 40.0));

                    if ui.add(install_btn).clicked() {
                        let data_dir = default_pyra_data_dir();
                        let _ = std::fs::create_dir_all(&target);
                        match install_pyra(&target, &data_dir, &self.runtime.export_config()) {
                            Ok(m) => {
                                self.status_is_error = false;
                                self.status_message = format!(
                                    "Pyra v{} installed! Open Discord Phoenix → Settings → Pyra.",
                                    m.pyra_version
                                );
                            }
                            Err(e) => {
                                self.status_is_error = true;
                                self.status_message = format!("Install failed: {e}");
                            }
                        }
                    }

                    ui.add_space(10.0);

                    let repair_btn = egui::Button::new(
                        egui::RichText::new("Repair").color(TEXT_PRIMARY).size(14.0).strong(),
                    )
                    .fill(BTN_SECONDARY)
                    .rounding(egui::Rounding::same(8.0))
                    .min_size(egui::vec2(btn_width, 40.0));

                    if ui.add(repair_btn).clicked() {
                        let data_dir = default_pyra_data_dir();
                        let _ = std::fs::create_dir_all(&target);
                        match repair_pyra(&target, &data_dir, &self.runtime.export_config()) {
                            Ok(m) => {
                                self.status_is_error = false;
                                self.status_message = format!(
                                    "Pyra v{} repaired successfully.",
                                    m.pyra_version
                                );
                            }
                            Err(e) => {
                                self.status_is_error = true;
                                self.status_message = format!("Repair failed: {e}");
                            }
                        }
                    }

                    ui.add_space(10.0);

                    let uninstall_btn = egui::Button::new(
                        egui::RichText::new("Uninstall").color(TEXT_PRIMARY).size(14.0).strong(),
                    )
                    .fill(BTN_DANGER)
                    .rounding(egui::Rounding::same(8.0))
                    .min_size(egui::vec2(btn_width, 40.0));

                    if ui.add(uninstall_btn).clicked() {
                        match uninstall_pyra(&target) {
                            Ok(true) => {
                                self.status_is_error = false;
                                self.status_message = "Pyra uninstalled cleanly.".to_string();
                            }
                            Ok(false) => {
                                self.status_is_error = false;
                                self.status_message = "Pyra is not currently installed at this path.".to_string();
                            }
                            Err(e) => {
                                self.status_is_error = true;
                                self.status_message = format!("Uninstall failed: {e}");
                            }
                        }
                    }
                });

                ui.add_space(18.0);

                // Clean Footer Status Pill
                let status_col = if self.status_is_error { BTN_DANGER } else { TEXT_SECONDARY };
                egui::Frame::none()
                    .fill(BG_SURFACE)
                    .rounding(egui::Rounding::same(8.0))
                    .inner_margin(egui::Margin::symmetric(12.0, 10.0))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.colored_label(BLURPLE, egui::RichText::new("ℹ").size(13.0));
                            ui.colored_label(
                                status_col,
                                egui::RichText::new(&self.status_message).size(12.5),
                            );
                        });
                    });
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("PyraManager")
            .with_inner_size([560.0, 360.0])
            .with_resizable(false)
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
