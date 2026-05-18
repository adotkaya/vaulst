use eframe::egui;
use rand::Rng;
use std::path::PathBuf;

use crate::session::Session;
use crate::vault::Vault;

#[derive(Debug, Clone, PartialEq)]
pub enum AppScreen {
    Setup,
    Unlock,
    Vault,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SortField {
    Name,
    Url,
    UpdatedAt,
}

#[derive(Debug, Clone)]
pub enum PendingAction {
    Copy(String),
    Show(String),
    Export,
    None,
}

pub struct VaulstApp {
    pub screen: AppScreen,
    pub session: Option<Session>,
    pub vault_path: PathBuf,
    pub master_password: String,
    pub master_password_confirm: String,
    pub password_error: String,
    pub search_query: String,
    pub show_add_dialog: bool,
    pub add_name: String,
    pub add_password: String,
    pub add_error: String,
    pub revealed_passwords: std::collections::HashMap<String, std::time::Instant>,
    pub show_edit_dialog: bool,
    pub edit_entry_id: Option<String>,
    pub edit_name: String,
    pub edit_password: String,
    pub edit_error: String,
    pub delete_confirm_id: Option<String>,
    pub show_detail_dialog: bool,
    pub detail_entry_id: Option<String>,
    pub show_verify: bool,
    pub verify_password: String,
    pub verify_error: String,
    pub pending_action: PendingAction,
    pub clipboard_copied_at: Option<std::time::Instant>,
    pub active_tab: crate::ui::insights::Tab,
    pub sort_field: SortField,
    pub sort_asc: bool,
    pub add_show_password: bool,
    pub add_show_gen_config: bool,
    pub add_gen_length: String,
    pub add_gen_uppercase: bool,
    pub add_gen_lowercase: bool,
    pub add_gen_digits: bool,
    pub add_gen_symbols: bool,
    pub add_url: String,
    pub add_notes: String,
    pub add_tags: String,
    pub edit_show_password: bool,
    pub edit_show_gen_config: bool,
    pub edit_gen_length: String,
    pub edit_gen_uppercase: bool,
    pub edit_gen_lowercase: bool,
    pub edit_gen_digits: bool,
    pub edit_gen_symbols: bool,
    pub edit_url: String,
    pub edit_notes: String,
    pub edit_tags: String,
    pub csv_message_at: Option<std::time::Instant>,
    pub csv_message: String,
}

impl VaulstApp {
    pub fn new() -> Self {
        let vault_path = PathBuf::from("vaulst.dat");
        let screen = if vault_path.exists() {
            AppScreen::Unlock
        } else {
            AppScreen::Setup
        };

        VaulstApp {
            screen,
            session: None,
            vault_path,
            master_password: String::new(),
            master_password_confirm: String::new(),
            password_error: String::new(),
            search_query: String::new(),
            show_add_dialog: false,
            add_name: String::new(),
            add_password: String::new(),
            add_error: String::new(),
            revealed_passwords: std::collections::HashMap::new(),
            show_edit_dialog: false,
            edit_entry_id: None,
            edit_name: String::new(),
            edit_password: String::new(),
            edit_error: String::new(),
            delete_confirm_id: None,
            show_detail_dialog: false,
            detail_entry_id: None,
            show_verify: false,
            verify_password: String::new(),
            verify_error: String::new(),
            pending_action: PendingAction::None,
            clipboard_copied_at: None,
            active_tab: crate::ui::insights::Tab::Entries,
            sort_field: SortField::Name,
            sort_asc: true,
            add_show_password: false,
            add_show_gen_config: false,
            add_gen_length: "20".into(),
            add_gen_uppercase: true,
            add_gen_lowercase: true,
            add_gen_digits: true,
            add_gen_symbols: true,
            add_url: String::new(),
            add_notes: String::new(),
            add_tags: String::new(),
            edit_show_password: false,
            edit_show_gen_config: false,
            edit_gen_length: "20".into(),
            edit_gen_uppercase: true,
            edit_gen_lowercase: true,
            edit_gen_digits: true,
            edit_gen_symbols: true,
            edit_url: String::new(),
            edit_notes: String::new(),
            edit_tags: String::new(),
            csv_message_at: None,
            csv_message: String::new(),
        }
    }

    pub fn lock(&mut self) {
        self.session = None;
        self.screen = AppScreen::Unlock;
        self.master_password.clear();
        self.password_error.clear();
        self.search_query.clear();
        self.revealed_passwords.clear();
        self.show_edit_dialog = false;
        self.edit_entry_id = None;
        self.edit_name.clear();
        self.edit_password.clear();
        self.edit_error.clear();
        self.delete_confirm_id = None;
        self.show_detail_dialog = false;
        self.detail_entry_id = None;
        self.show_verify = false;
        self.verify_password.clear();
        self.pending_action = PendingAction::None;
        self.clear_clipboard();
        self.clipboard_copied_at = None;
        self.add_show_password = false;
        self.add_show_gen_config = false;
        self.add_gen_length = "20".into();
        self.add_gen_uppercase = true;
        self.add_gen_lowercase = true;
        self.add_gen_digits = true;
        self.add_gen_symbols = true;
        self.add_url.clear();
        self.add_notes.clear();
        self.add_tags.clear();
        self.edit_show_password = false;
        self.edit_show_gen_config = false;
        self.edit_gen_length = "20".into();
        self.edit_gen_uppercase = true;
        self.edit_gen_lowercase = true;
        self.edit_gen_digits = true;
        self.edit_gen_symbols = true;
        self.edit_url.clear();
        self.edit_notes.clear();
        self.edit_tags.clear();
    }

    fn do_export_csv(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter("CSV", &["csv"])
            .set_file_name("vaulst_export.csv")
            .save_file();
        if let Some(path) = path {
            if let Some(ref s) = self.session {
                let vault = crate::vault::Vault { entries: s.entries.clone() };
                match vault.export_csv(&path) {
                    Ok(()) => self.set_csv_message(format!("Exported to {}", path.display())),
                    Err(e) => self.set_csv_message(format!("Export failed: {}", e)),
                }
            }
        }
    }

    fn set_csv_message(&mut self, msg: String) {
        self.csv_message = msg;
        self.csv_message_at = Some(std::time::Instant::now());
    }

    fn clear_clipboard(&self) {
        if let Ok(mut cb) = arboard::Clipboard::new() {
            let _ = cb.set_text("");
        }
    }
}

fn apply_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.window_fill = egui::Color32::from_rgb(16, 16, 16);
    visuals.panel_fill = egui::Color32::from_rgb(12, 12, 12);
    visuals.faint_bg_color = egui::Color32::from_rgb(20, 20, 20);
    visuals.extreme_bg_color = egui::Color32::from_rgb(8, 8, 8);
    visuals.code_bg_color = egui::Color32::from_rgb(18, 18, 18);
    visuals.selection.bg_fill = egui::Color32::from_rgba_premultiplied(74, 158, 255, 60);

    let w = &mut visuals.widgets;
    w.noninteractive.fg_stroke.color = egui::Color32::from_rgb(170, 170, 170);
    w.noninteractive.bg_fill = egui::Color32::from_rgb(20, 20, 20);
    w.inactive.fg_stroke.color = egui::Color32::from_rgb(210, 210, 210);
    w.inactive.bg_fill = egui::Color32::from_rgb(28, 28, 28);
    w.hovered.bg_fill = egui::Color32::from_rgb(42, 42, 42);
    w.active.bg_fill = egui::Color32::from_rgb(50, 50, 50);
    w.noninteractive.rounding = 4.0.into();
    w.inactive.rounding = 4.0.into();
    w.hovered.rounding = 4.0.into();
    w.active.rounding = 4.0.into();

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(10.0, 8.0);
    style.spacing.button_padding = egui::vec2(18.0, 10.0);
    ctx.set_style(style);
}

fn render_strength_bar(ui: &mut egui::Ui, password: &str) {
    let result = crate::strength::evaluate(password);
    let score = result.level.as_score();
    let label = result.level.as_label();
    let color = result.level.color_mult();

    let height = 8.0;
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width(), height),
        egui::Sense::hover(),
    );

    // background track
    ui.painter().rect(
        rect,
        egui::Rounding::same(4.0),
        egui::Color32::from_rgb(30, 30, 30),
        egui::Stroke::new(0.0, egui::Color32::TRANSPARENT),
    );

    // filled portion
    let fill_frac = (score as f32 + 1.0) / 5.0;
    if fill_frac > 0.0 {
        let mut fill_rect = rect;
        fill_rect.max.x = rect.min.x + rect.width() * fill_frac;
        ui.painter().rect(
            fill_rect,
            egui::Rounding::same(4.0),
            egui::Color32::from_rgb(
                (color[0] * 255.0) as u8,
                (color[1] * 255.0) as u8,
                (color[2] * 255.0) as u8,
            ),
            egui::Stroke::new(0.0, egui::Color32::TRANSPARENT),
        );
    }

    // label + first feedback hint
    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.label(
            egui::RichText::new(label)
                .size(11.0)
                .color(egui::Color32::from_rgb(
                    (color[0] * 255.0) as u8,
                    (color[1] * 255.0) as u8,
                    (color[2] * 255.0) as u8,
                )),
        );
        if !result.feedback.is_empty() {
            ui.label(
                egui::RichText::new(&result.feedback[0])
                    .size(11.0)
                    .color(egui::Color32::from_rgb(140, 140, 140)),
            );
        }
    });
}

impl eframe::App for VaulstApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        apply_theme(ctx);
        if self.screen == AppScreen::Vault {
            if let Some(ref s) = self.session {
                if s.is_locked() {
                    self.lock();
                    ctx.request_repaint();
                }
            }
        }

        if let Some(t) = self.clipboard_copied_at {
            if t.elapsed() >= std::time::Duration::from_secs(30) {
                self.clear_clipboard();
                self.clipboard_copied_at = None;
            }
        }

        // auto-lock on window focus loss
        if self.screen == AppScreen::Vault && self.session.as_ref().map_or(false, |s| !s.is_locked()) {
            let focused = ctx.input(|i| i.raw.focused);
            if !focused {
                self.lock();
                ctx.request_repaint();
            }
        }

        ctx.request_repaint_after(std::time::Duration::from_secs(1));

        match self.screen {
            AppScreen::Setup => self.render_setup(ctx),
            AppScreen::Unlock => self.render_unlock(ctx),
            AppScreen::Vault => self.render_vault(ctx),
        }
    }
}

impl VaulstApp {
    fn render_setup(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(100.0);
                ui.heading(egui::RichText::new("Vaulst").size(24.0));
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Create your master password")
                        .color(egui::Color32::from_rgb(160, 160, 160)),
                );
                ui.add_space(28.0);

                egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::symmetric(32.0, 28.0))
                    .show(ui, |ui| {
                        ui.set_min_width(360.0);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label("Master Password:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.master_password)
                                    .password(true)
                                    .hint_text("at least 4 characters"),
                            );
                        });
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            ui.label("Confirm:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.master_password_confirm)
                                    .password(true)
                                    .hint_text("re-enter password"),
                            );
                        });
                        if !self.password_error.is_empty() {
                            ui.add_space(8.0);
                            ui.colored_label(egui::Color32::RED, &self.password_error);
                        }
                        ui.add_space(16.0);
                        let create =
                            ui.add_sized([ui.available_width(), 36.0], egui::Button::new("Create Vault"))
                                .clicked()
                                || ctx.input_mut(|i| {
                                    i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                                });
                        if create {
                            if self.master_password.len() < 4 {
                                self.password_error =
                                    "Master password must be at least 4 characters.".into();
                            } else if self.master_password != self.master_password_confirm {
                                self.password_error = "Passwords do not match.".into();
                            } else {
                                let vault = Vault::new();
                                match vault.save_to_file(
                                    &self.vault_path,
                                    &self.master_password,
                                ) {
                                    Ok((key, salt)) => {
                                        let session = Session::new(vault.entries, key, salt);
                                        self.session = Some(session);
                                        self.master_password.clear();
                                        self.master_password_confirm.clear();
                                        self.password_error.clear();
                                        self.screen = AppScreen::Vault;
                                    }
                                    Err(e) => {
                                        self.password_error = e;
                                    }
                                }
                            }
                        }
                    });
            });
        });
    }

    fn render_unlock(&mut self, ctx: &egui::Context) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(100.0);
                ui.heading(egui::RichText::new("Vaulst").size(24.0));
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("Enter your master password to unlock")
                        .color(egui::Color32::from_rgb(160, 160, 160)),
                );
                ui.add_space(28.0);

                egui::Frame::group(ui.style())
                    .inner_margin(egui::Margin::symmetric(32.0, 28.0))
                    .show(ui, |ui| {
                        ui.set_min_width(360.0);
                        ui.add_space(8.0);
                        ui.horizontal(|ui| {
                            ui.label("Master Password:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.master_password)
                                    .password(true)
                                    .hint_text("enter master password"),
                            );
                        });
                        if !self.password_error.is_empty() {
                            ui.add_space(8.0);
                            ui.colored_label(egui::Color32::RED, &self.password_error);
                        }
                        ui.add_space(16.0);
                        let unlock = ui
                            .add_sized([ui.available_width(), 36.0], egui::Button::new("Unlock"))
                            .clicked()
                            || ctx.input_mut(|i| {
                                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                            });
                        if unlock {
                            if self.master_password.is_empty() {
                                self.password_error = "Password cannot be empty.".into();
                            } else {
                                self.password_error.clear();
                                match Vault::load_from_file(
                                    &self.vault_path,
                                    &self.master_password,
                                ) {
                                    Ok((vault, key, salt)) => {
                                        let session = Session::new(vault.entries, key, salt);
                                        self.session = Some(session);
                                        self.master_password.clear();
                                        self.screen = AppScreen::Vault;
                                    }
                                    Err(e) => {
                                        self.password_error =
                                            format!("Failed to unlock: {}", e);
                                    }
                                }
                            }
                        }
                    });
            });
        });
    }

    fn render_vault(&mut self, ctx: &egui::Context) {
        let locked = self.session.as_ref().map_or(true, |s| s.is_locked());

        // keyboard shortcuts (only when vault is unlocked)
        if !locked {
            ctx.input_mut(|i| {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::Escape) {
                    if self.show_detail_dialog {
                        self.show_detail_dialog = false;
                        self.detail_entry_id = None;
                    } else if self.show_add_dialog {
                        self.show_add_dialog = false;
                        self.add_name.clear();
                        self.add_password.clear();
                        self.add_url.clear();
                        self.add_notes.clear();
                        self.add_tags.clear();
                        self.add_error.clear();
                        self.add_show_password = false;
                        self.add_show_gen_config = false;
                    } else if self.show_edit_dialog {
                        self.show_edit_dialog = false;
                        self.edit_entry_id = None;
                        self.edit_name.clear();
                        self.edit_password.clear();
                        self.edit_url.clear();
                        self.edit_notes.clear();
                        self.edit_tags.clear();
                        self.edit_error.clear();
                        self.edit_show_password = false;
                        self.edit_show_gen_config = false;
                    } else if self.show_verify {
                        self.show_verify = false;
                        self.verify_password.clear();
                        self.verify_error.clear();
                        self.pending_action = PendingAction::None;
                    } else if self.delete_confirm_id.is_some() {
                        self.delete_confirm_id = None;
                    }
                }
                if i.consume_key(egui::Modifiers::CTRL, egui::Key::N) {
                    if !self.show_add_dialog && !self.show_edit_dialog && !self.show_detail_dialog && !self.show_verify {
                        self.show_add_dialog = true;
                    }
                }
                if i.consume_key(egui::Modifiers::CTRL, egui::Key::L) {
                    self.lock();
                }
            });
        }

        egui::TopBottomPanel::top("vault_topbar")
            .frame(egui::Frame {
                inner_margin: egui::Margin::symmetric(28.0, 16.0),
                ..Default::default()
            })
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading(
                        egui::RichText::new("Vault").size(20.0),
                    );
                    ui.add_space(8.0);
                    ui.selectable_value(
                        &mut self.active_tab,
                        crate::ui::insights::Tab::Entries,
                        "Entries",
                    );
                    ui.selectable_value(
                        &mut self.active_tab,
                        crate::ui::insights::Tab::Insights,
                        "Insights",
                    );
                    if self.active_tab == crate::ui::insights::Tab::Entries {
                        ui.add_space(8.0);
                        ui.add(
                            egui::TextEdit::singleline(&mut self.search_query)
                                .hint_text("Search entries...")
                                .desired_width(260.0),
                        );
                    }
                    ui.with_layout(
                        egui::Layout::right_to_left(egui::Align::Center),
                        |ui| {
                            if ui.button("Lock").clicked() {
                                self.lock();
                            }
                            if self.active_tab == crate::ui::insights::Tab::Entries {
                                if ui.button("+ Add").clicked() {
                                    self.session.as_mut().map(|s| s.touch());
                                    self.show_add_dialog = true;
                                }
                                if ui.button("Export CSV").clicked() {
                                    self.session.as_mut().map(|s| s.touch());
                                    if self.session.as_ref().map_or(false, |s| s.is_master_verified()) {
                                        self.do_export_csv();
                                    } else {
                                        self.pending_action = PendingAction::Export;
                                        self.show_verify = true;
                                        self.verify_password.clear();
                                        self.verify_error.clear();
                                    }
                                }
                                if ui.button("Import CSV").clicked() {
                                    if let Some(path) = rfd::FileDialog::new()
                                        .add_filter("CSV", &["csv"])
                                        .pick_file()
                                    {
                                        if let Some(ref mut s) = self.session {
                                            let mut vault = crate::vault::Vault { entries: s.entries.clone() };
                                            match vault.import_csv(&path) {
                                                Ok(count) => {
                                                    s.entries = vault.entries;
                                                    self.set_csv_message(format!("Imported {} entries", count));
                                                }
                                                Err(e) => self.set_csv_message(format!("Import failed: {}", e)),
                                            }
                                        }
                                    }
                                }
                            }
                            let total =
                                self.session.as_ref().map_or(0, |s| s.entries.len());
                            let shown = if self.search_query.is_empty() {
                                total
                            } else {
                                let q = self.search_query.to_lowercase();
                                self.session.as_ref().map_or(0, |s| {
                                    s.entries
                                        .iter()
                                        .filter(|e| e.name.to_lowercase().contains(&q) || e.url.to_lowercase().contains(&q) || e.notes.to_lowercase().contains(&q) || e.tags.to_lowercase().contains(&q))
                                        .count()
                                })
                            };
                            ui.add_space(4.0);
                            let label = if self.search_query.is_empty() {
                                format!("{} entries", total)
                            } else {
                                format!("{}/{} entries", shown, total)
                            };
                            ui.label(
                                egui::RichText::new(label)
                                    .color(egui::Color32::from_rgb(140, 140, 140)),
                            );
                        },
                    );
                });
            });

        egui::CentralPanel::default()
            .frame(egui::Frame {
                inner_margin: egui::Margin {
                    left: 44.0,
                    right: 44.0,
                    top: 16.0,
                    bottom: 12.0,
                },
                ..Default::default()
            })
            .show(ctx, |ui| {
                if locked {
                    ui.vertical_centered(|ui| {
                        ui.add_space(80.0);
                        ui.label(
                            egui::RichText::new("Session locked due to inactivity.")
                                .size(15.0),
                        );
                        ui.add_space(16.0);
                        if ui.button("Return to Lock Screen").clicked() {
                            self.lock();
                        }
                    });
                    return;
                }

                let all_entries = match self.session {
                    Some(ref s) => &s.entries,
                    None => {
                        ui.label("No vault loaded.");
                        return;
                    }
                };

                if self.active_tab == crate::ui::insights::Tab::Insights {
                    if let Some(ref s) = self.session {
                        crate::ui::insights::render_insights(ui, s);
                    }
                    return;
                }

                let mut filtered_entries: Vec<&crate::vault::Entry> =
                    if self.search_query.is_empty() {
                        all_entries.iter().collect()
                    } else {
                        let q = self.search_query.to_lowercase();
                        all_entries
                            .iter()
                            .filter(|e| e.name.to_lowercase().contains(&q) || e.url.to_lowercase().contains(&q) || e.notes.to_lowercase().contains(&q) || e.tags.to_lowercase().contains(&q))
                            .collect()
                    };

                // apply sort: favorites first, then field sort
                filtered_entries.sort_by(|a, b| {
                    b.favorite.cmp(&a.favorite).then_with(|| {
                        let cmp = match self.sort_field {
                            SortField::Name => {
                                a.name.to_lowercase().cmp(&b.name.to_lowercase())
                            }
                            SortField::Url => {
                                a.url.to_lowercase().cmp(&b.url.to_lowercase())
                            }
                            SortField::UpdatedAt => a.updated_at.cmp(&b.updated_at),
                        };
                        if self.sort_asc { cmp } else { cmp.reverse() }
                    })
                });

                if filtered_entries.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(100.0);
                        if self.search_query.is_empty() {
                            ui.label(
                                egui::RichText::new("No passwords yet.")
                                    .size(15.0),
                            );
                            ui.add_space(6.0);
                            ui.label(
                                egui::RichText::new(
                                    "Click '+ Add' above to create your first entry.",
                                )
                                .color(egui::Color32::from_rgb(140, 140, 140)),
                            );
                        } else {
                            ui.label("No entries match your search.");
                        }
                    });
                    return;
                }

                ui.add_space(4.0);

                let mut touched = false;
                let mut fav_toggles: Vec<String> = Vec::new();
                egui::ScrollArea::vertical()
                    .auto_shrink([false; 2])
                    .show(ui, |ui| {
                        egui::Grid::new("vault_entries")
                            .striped(true)
                            .spacing([24.0, 16.0])
                            .min_col_width(100.0)
                            .show(ui, |ui| {
                                // Star column
                                ui.add_sized(
                                    [32.0, 20.0],
                                    egui::Label::new(
                                        egui::RichText::new("★")
                                            .size(13.0)
                                            .color(egui::Color32::from_rgb(150, 150, 150)),
                                    ),
                                );

                                // Name header (sortable)
                                let name_label = if self.sort_field == SortField::Name {
                                    if self.sort_asc { "Name ▲" } else { "Name ▼" }
                                } else { "Name" };
                                if ui.add_sized([120.0, 20.0], egui::Button::new(egui::RichText::new(name_label).size(13.0).color(egui::Color32::from_rgb(150, 150, 150)))).clicked() {
                                    if self.sort_field == SortField::Name {
                                        self.sort_asc = !self.sort_asc;
                                    } else {
                                        self.sort_field = SortField::Name;
                                        self.sort_asc = true;
                                    }
                                }

                                // URL header (sortable)
                                let url_label = if self.sort_field == SortField::Url {
                                    if self.sort_asc { "URL ▲" } else { "URL ▼" }
                                } else { "URL" };
                                if ui.add_sized([120.0, 20.0], egui::Button::new(egui::RichText::new(url_label).size(13.0).color(egui::Color32::from_rgb(150, 150, 150)))).clicked() {
                                    if self.sort_field == SortField::Url {
                                        self.sort_asc = !self.sort_asc;
                                    } else {
                                        self.sort_field = SortField::Url;
                                        self.sort_asc = true;
                                    }
                                }

                                ui.strong(
                                    egui::RichText::new("Password")
                                        .size(13.0)
                                        .color(egui::Color32::from_rgb(150, 150, 150)),
                                );
                                ui.strong("");
                                ui.strong("");
                                ui.strong("");
                                ui.strong("");
                                ui.end_row();

                                for entry in &filtered_entries {
                                    let star = if entry.favorite { "★" } else { "☆" };
                                    if ui.add_sized(
                                        [32.0, 40.0],
                                        egui::Button::new(
                                            egui::RichText::new(star)
                                                .size(15.0)
                                                .color(egui::Color32::from_rgb(220, 180, 40)),
                                        ).frame(false),
                                    ).clicked() {
                                        touched = true;
                                        fav_toggles.push(entry.id.clone());
                                    }

                                    if ui.add_sized(
                                        [180.0, 40.0],
                                        egui::Button::new(
                                            egui::RichText::new(&entry.name).size(15.0),
                                        ).frame(false),
                                    ).clicked() {
                                        touched = true;
                                        self.detail_entry_id = Some(entry.id.clone());
                                        self.show_detail_dialog = true;
                                    }

                                    if entry.url.is_empty() {
                                        ui.add_sized(
                                            [180.0, 40.0],
                                            egui::Label::new(
                                                egui::RichText::new("—")
                                                    .size(13.0)
                                                    .color(egui::Color32::from_rgb(80, 80, 80)),
                                            ),
                                        );
                                    } else {
                                        ui.add_sized(
                                            [180.0, 40.0],
                                            egui::Label::new(
                                                egui::RichText::new(&entry.url)
                                                    .size(13.0)
                                                    .color(egui::Color32::from_rgb(140, 180, 220)),
                                            ),
                                        );
                                    }

                                    let show_plain = self
                                        .revealed_passwords
                                        .get(&entry.id)
                                        .map_or(false, |t| {
                                            t.elapsed()
                                                < std::time::Duration::from_secs(10)
                                        });
                                    if show_plain {
                                        ui.colored_label(
                                            egui::Color32::LIGHT_GRAY,
                                            &entry.password,
                                        );
                                    } else {
                                        self.revealed_passwords.remove(&entry.id);
                                        ui.add_sized(
                                            [100.0, 40.0],
                                            egui::Label::new("··········"),
                                        );
                                    }

                                    if ui
                                        .add_sized(
                                            [64.0, 40.0],
                                            egui::Button::new("Copy"),
                                        )
                                        .clicked()
                                    {
                                    touched = true;
                                    if self
                                        .session
                                        .as_ref()
                                        .map_or(false, |s| s.is_master_verified())
                                    {
                                        if let Ok(mut cb) = arboard::Clipboard::new() {
                                            let _ = cb.set_text(&entry.password);
                                        }
                                        self.clipboard_copied_at =
                                            Some(std::time::Instant::now());
                                    } else {
                                        self.pending_action =
                                            PendingAction::Copy(entry.id.clone());
                                        self.show_verify = true;
                                        self.verify_password.clear();
                                        self.verify_error.clear();
                                    }
                                }

                                if ui.add_sized([64.0, 40.0], egui::Button::new("Show")).clicked() {
                                    touched = true;
                                    if self
                                        .session
                                        .as_ref()
                                        .map_or(false, |s| s.is_master_verified())
                                    {
                                        self.revealed_passwords
                                            .insert(entry.id.clone(), std::time::Instant::now());
                                    } else {
                                        self.pending_action =
                                            PendingAction::Show(entry.id.clone());
                                        self.show_verify = true;
                                        self.verify_password.clear();
                                        self.verify_error.clear();
                                    }
                                }

                                if ui.add_sized([52.0, 40.0], egui::Button::new("Edit")).clicked() {
                                    touched = true;
                                    self.edit_entry_id = Some(entry.id.clone());
                                    self.edit_name = entry.name.clone();
                                    self.edit_password.clone_from(&entry.password);
                                    self.edit_url.clone_from(&entry.url);
                                    self.edit_notes.clone_from(&entry.notes);
                                    self.edit_tags.clone_from(&entry.tags);
                                    self.edit_error.clear();
                                    self.show_edit_dialog = true;
                                }

                                if ui.add_sized([48.0, 40.0], egui::Button::new("Del")).clicked() {
                                    touched = true;
                                    self.delete_confirm_id = Some(entry.id.clone());
                                }

                                ui.end_row();
                            }
                        });
                });
                for id in fav_toggles {
                    if let Some(ref mut s) = self.session {
                        if let Some(e) = s.entries.iter_mut().find(|e| e.id == id) {
                            e.favorite = !e.favorite;
                        }
                    }
                }
                if touched {
                self.session.as_mut().unwrap().touch();
            }
        });

        self.revealed_passwords
            .retain(|_, t| t.elapsed() < std::time::Duration::from_secs(10));

        if self.show_verify {
            let mut confirmed = false;
            let mut cancelled = false;

            egui::Window::new("Verify Master Password")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label("Enter your master password to proceed:");
                    ui.add_space(4.0);
                    ui.add(
                        egui::TextEdit::singleline(&mut self.verify_password)
                            .password(true)
                            .hint_text("master password"),
                    );
                    if !self.verify_error.is_empty() {
                        ui.colored_label(egui::Color32::RED, &self.verify_error);
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            cancelled = true;
                        }
                        let submit = ui.button("Confirm").clicked()
                            || ctx.input_mut(|i| {
                                i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                            });
                        if submit {
                            if self.verify_password.is_empty() {
                                self.verify_error = "Password cannot be empty.".into();
                            } else {
                                match Vault::load_from_file(
                                    &self.vault_path,
                                    &self.verify_password,
                                ) {
                                    Ok(_) => {
                                        self.session.as_mut().unwrap().verify_master();
                                        confirmed = true;
                                    }
                                    Err(_) => {
                                        self.verify_error = "Incorrect password.".into();
                                    }
                                }
                            }
                        }
                    });
                });

            if cancelled {
                self.show_verify = false;
                self.verify_password.clear();
                self.verify_error.clear();
                self.pending_action = PendingAction::None;
            }

            if confirmed {
                let action = std::mem::replace(&mut self.pending_action, PendingAction::None);
                match action {
                    PendingAction::Copy(id) => {
                        if let Some(entry) = self
                            .session
                            .as_ref()
                            .unwrap()
                            .entries
                            .iter()
                            .find(|e| e.id == id)
                        {
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                let _ = cb.set_text(&entry.password);
                            }
                            self.clipboard_copied_at = Some(std::time::Instant::now());
                        }
                    }
                    PendingAction::Show(id) => {
                        self.revealed_passwords
                            .insert(id, std::time::Instant::now());
                    }
                    PendingAction::Export => {
                        self.do_export_csv();
                    }
                    PendingAction::None => {}
                }
                self.show_verify = false;
                self.verify_password.clear();
                self.verify_error.clear();
            }
        }

        if self.show_edit_dialog {
            let mut should_save = false;
            let mut should_cancel = false;

            egui::Window::new("Edit Entry")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        ui.text_edit_singleline(&mut self.edit_name);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Password:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.edit_password)
                                .password(!self.edit_show_password),
                        );
                        let show_label = if self.edit_show_password { "Hide" } else { "Show" };
                        if ui.button(show_label).clicked() {
                            self.edit_show_password = !self.edit_show_password;
                        }
                        if ui.button("Generate").clicked() {
                            let length: usize = self.edit_gen_length.parse().unwrap_or(20).max(4);
                            let config = crate::generator::GeneratorConfig {
                                length,
                                use_uppercase: self.edit_gen_uppercase,
                                use_lowercase: self.edit_gen_lowercase,
                                use_digits: self.edit_gen_digits,
                                use_symbols: self.edit_gen_symbols,
                            };
                            self.edit_password = crate::generator::generate(&config);
                            self.edit_show_password = true;
                        }
                        let gear = if self.edit_show_gen_config { "▲" } else { "⚙" };
                        if ui.button(gear).clicked() {
                            self.edit_show_gen_config = !self.edit_show_gen_config;
                        }
                    });
                    // generator config panel
                    if self.edit_show_gen_config {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label("Length:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.edit_gen_length)
                                    .desired_width(40.0),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.edit_gen_uppercase, "A-Z");
                            ui.checkbox(&mut self.edit_gen_lowercase, "a-z");
                            ui.checkbox(&mut self.edit_gen_digits, "0-9");
                            ui.checkbox(&mut self.edit_gen_symbols, "!@#");
                        });
                    }
                    if !self.edit_password.is_empty() {
                        ui.add_space(4.0);
                        render_strength_bar(ui, &self.edit_password);
                        // reuse check (exclude current entry)
                        if let Some(ref s) = self.session {
                            let reused: Vec<&str> = s.entries
                                .iter()
                                .filter(|e| {
                                    Some(&e.id) != self.edit_entry_id.as_ref()
                                        && e.password == self.edit_password
                                })
                                .map(|e| e.name.as_str())
                                .collect();
                            if !reused.is_empty() {
                                ui.add_space(2.0);
                                ui.colored_label(
                                    egui::Color32::from_rgb(200, 180, 60),
                                    format!("Also used in: {}", reused.join(", ")),
                                );
                            }
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label("URL:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.edit_url)
                                .hint_text("https://example.com"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Notes:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.edit_notes)
                                .hint_text("optional notes"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Tags:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.edit_tags)
                                .hint_text("comma-separated"),
                        );
                    });
                    if !self.edit_error.is_empty() {
                        ui.colored_label(egui::Color32::RED, &self.edit_error);
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            should_cancel = true;
                        }
                        if ui.button("Save").clicked() {
                            if self.edit_name.is_empty() {
                                self.edit_error = "Name cannot be empty.".into();
                            } else if self.edit_password.is_empty() {
                                self.edit_error = "Password cannot be empty.".into();
                            } else {
                                should_save = true;
                            }
                        }
                    });
                });

            if should_cancel {
                self.show_edit_dialog = false;
                self.edit_entry_id = None;
                self.edit_name.clear();
                self.edit_password.clear();
                self.edit_url.clear();
                self.edit_notes.clear();
                self.edit_tags.clear();
                self.edit_error.clear();
                self.edit_show_password = false;
                self.edit_show_gen_config = false;
            }

            if should_save {
                let session = self.session.as_mut().unwrap();
                session.touch();
                if let Some(entry) = session
                    .entries
                    .iter_mut()
                    .find(|e| Some(&e.id) == self.edit_entry_id.as_ref())
                {
                    entry.name = self.edit_name.clone();
                    entry.password = self.edit_password.clone();
                    entry.url = self.edit_url.clone();
                    entry.notes = self.edit_notes.clone();
                    entry.tags = self.edit_tags.clone();
                    entry.updated_at = chrono::Utc::now().to_rfc3339();
                }

                let vault = crate::vault::Vault {
                    entries: session.entries.clone(),
                };
                match vault.save_with_key(&self.vault_path, &session.vault_key, &session.salt) {
                    Ok(()) => {
                        self.show_edit_dialog = false;
                        self.edit_entry_id = None;
                        self.edit_name.clear();
                        self.edit_password.clear();
                        self.edit_url.clear();
                        self.edit_notes.clear();
                        self.edit_tags.clear();
                        self.edit_error.clear();
                        self.edit_show_password = false;
                        self.edit_show_gen_config = false;
                    }
                    Err(e) => {
                        self.edit_error = format!("Save failed: {}", e);
                    }
                }
            }
        }

        if let Some(ref delete_id) = self.delete_confirm_id.clone() {
            let entry_name = self
                .session
                .as_ref()
                .and_then(|s| s.entries.iter().find(|e| e.id == *delete_id))
                .map(|e| e.name.clone())
                .unwrap_or_default();

            let mut confirmed = false;
            let mut cancelled = false;

            egui::Window::new("Delete Entry")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.label(format!("Delete '{}'?", entry_name));
                    ui.label("This action cannot be undone.");
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            cancelled = true;
                        }
                        if ui.button("Delete").clicked() {
                            confirmed = true;
                        }
                    });
                });

            if cancelled {
                self.delete_confirm_id = None;
            }

            if confirmed {
                let session = self.session.as_mut().unwrap();
                session.touch();
                session.entries.retain(|e| Some(&e.id) != self.delete_confirm_id.as_ref());

                let vault = crate::vault::Vault {
                    entries: session.entries.clone(),
                };
                if let Err(e) =
                    vault.save_with_key(&self.vault_path, &session.vault_key, &session.salt)
                {
                    eprintln!("Failed to save after delete: {}", e);
                }
                self.delete_confirm_id = None;
            }
        }

        if self.show_detail_dialog {
            let mut should_close = false;
            if let Some(ref id) = self.detail_entry_id.clone() {
                if let Some(ref s) = self.session {
                    if let Some(entry) = s.entries.iter().find(|e| e.id == *id) {
                        egui::Window::new("Entry Details")
                            .collapsible(false)
                            .resizable(false)
                            .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                            .show(ctx, |ui| {
                                ui.strong(egui::RichText::new(&entry.name).size(17.0));
                                ui.separator();
                                ui.horizontal(|ui| {
                                    ui.label("URL:");
                                    ui.add(egui::Label::new(if entry.url.is_empty() { "—" } else { &entry.url }));
                                    if !entry.url.is_empty() && ui.button("Copy").clicked() {
                                        if let Ok(mut cb) = arboard::Clipboard::new() {
                                            let _ = cb.set_text(&entry.url);
                                        }
                                        self.clipboard_copied_at = Some(std::time::Instant::now());
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Password:");
                                    ui.colored_label(egui::Color32::LIGHT_GRAY, "··········");
                                    if ui.button("Copy").clicked() {
                                        if let Ok(mut cb) = arboard::Clipboard::new() {
                                            let _ = cb.set_text(&entry.password);
                                        }
                                        self.clipboard_copied_at = Some(std::time::Instant::now());
                                    }
                                    if ui.button("Show").clicked() {
                                        self.revealed_passwords.insert(entry.id.clone(), std::time::Instant::now());
                                    }
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Tags:");
                                    ui.add(egui::Label::new(if entry.tags.is_empty() { "—" } else { &entry.tags }));
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Notes:");
                                    ui.add(egui::Label::new(if entry.notes.is_empty() { "—" } else { &entry.notes }));
                                });
                                ui.separator();
                                ui.horizontal(|ui| {
                                    ui.label("Created:");
                                    ui.add(egui::Label::new(&entry.created_at).wrap(true));
                                });
                                ui.horizontal(|ui| {
                                    ui.label("Updated:");
                                    ui.add(egui::Label::new(&entry.updated_at).wrap(true));
                                });
                                if !entry.password_history.is_empty() {
                                    ui.separator();
                                    ui.strong("Password History");
                                    for (i, old) in entry.password_history.iter().rev().enumerate() {
                                        ui.horizontal(|ui| {
                                            ui.label(format!("#{}", entry.password_history.len() - i));
                                            ui.colored_label(
                                                egui::Color32::from_rgb(140, 140, 140),
                                                "··········",
                                            );
                                            if ui.button("Copy").clicked() {
                                                if let Ok(mut cb) = arboard::Clipboard::new() {
                                                    let _ = cb.set_text(old);
                                                }
                                                self.clipboard_copied_at = Some(std::time::Instant::now());
                                            }
                                        });
                                    }
                                }
                                ui.add_space(8.0);
                                if ui.button("Close").clicked() {
                                    should_close = true;
                                }
                            });
                    }
                }
            }
            if should_close {
                self.show_detail_dialog = false;
                self.detail_entry_id = None;
            }
        }

        if self.show_add_dialog {
            let mut should_save = false;
            let mut should_cancel = false;

            egui::Window::new("Add Entry")
                .collapsible(false)
                .resizable(false)
                .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.label("Name:");
                        ui.text_edit_singleline(&mut self.add_name);
                    });
                    ui.horizontal(|ui| {
                        ui.label("Password:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.add_password)
                                .password(!self.add_show_password),
                        );
                        let show_label = if self.add_show_password { "Hide" } else { "Show" };
                        if ui.button(show_label).clicked() {
                            self.add_show_password = !self.add_show_password;
                        }
                        if ui.button("Generate").clicked() {
                            let length: usize = self.add_gen_length.parse().unwrap_or(20).max(4);
                            let config = crate::generator::GeneratorConfig {
                                length,
                                use_uppercase: self.add_gen_uppercase,
                                use_lowercase: self.add_gen_lowercase,
                                use_digits: self.add_gen_digits,
                                use_symbols: self.add_gen_symbols,
                            };
                            self.add_password = crate::generator::generate(&config);
                            self.add_show_password = true;
                        }
                        let gear = if self.add_show_gen_config { "▲" } else { "⚙" };
                        if ui.button(gear).clicked() {
                            self.add_show_gen_config = !self.add_show_gen_config;
                        }
                    });
                    // generator config panel
                    if self.add_show_gen_config {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label("Length:");
                            ui.add(
                                egui::TextEdit::singleline(&mut self.add_gen_length)
                                    .desired_width(40.0),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut self.add_gen_uppercase, "A-Z");
                            ui.checkbox(&mut self.add_gen_lowercase, "a-z");
                            ui.checkbox(&mut self.add_gen_digits, "0-9");
                            ui.checkbox(&mut self.add_gen_symbols, "!@#");
                        });
                    }
                    if !self.add_password.is_empty() {
                        ui.add_space(4.0);
                        render_strength_bar(ui, &self.add_password);
                        // reuse check
                        if let Some(ref s) = self.session {
                            let reused: Vec<&str> = s.entries
                                .iter()
                                .filter(|e| e.password == self.add_password)
                                .map(|e| e.name.as_str())
                                .collect();
                            if !reused.is_empty() {
                                ui.add_space(2.0);
                                ui.colored_label(
                                    egui::Color32::from_rgb(200, 180, 60),
                                    format!("Also used in: {}", reused.join(", ")),
                                );
                            }
                        }
                    }
                    ui.horizontal(|ui| {
                        ui.label("URL:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.add_url)
                                .hint_text("https://example.com"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Notes:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.add_notes)
                                .hint_text("optional notes"),
                        );
                    });
                    ui.horizontal(|ui| {
                        ui.label("Tags:");
                        ui.add(
                            egui::TextEdit::singleline(&mut self.add_tags)
                                .hint_text("comma-separated"),
                        );
                    });
                    if !self.add_error.is_empty() {
                        ui.colored_label(egui::Color32::RED, &self.add_error);
                    }
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            should_cancel = true;
                        }
                        if ui.button("Save").clicked() {
                            if self.add_name.is_empty() {
                                self.add_error = "Name cannot be empty.".into();
                            } else if self.add_password.is_empty() {
                                self.add_error = "Password cannot be empty.".into();
                            } else {
                                should_save = true;
                            }
                        }
                    });
                });

            if should_cancel {
                self.show_add_dialog = false;
                self.add_name.clear();
                self.add_password.clear();
                self.add_url.clear();
                self.add_notes.clear();
                self.add_tags.clear();
                self.add_error.clear();
                self.add_show_password = false;
                self.add_show_gen_config = false;
            }

            if should_save {
                let session = self.session.as_mut().unwrap();
                session.touch();

                let now = chrono::Utc::now().to_rfc3339();
                let id: String = rand::thread_rng()
                    .sample_iter(&rand::distributions::Alphanumeric)
                    .take(16)
                    .map(char::from)
                    .collect();

                let entry = crate::vault::Entry {
                    id,
                    name: self.add_name.clone(),
                    password: self.add_password.clone(),
                    url: self.add_url.clone(),
                    notes: self.add_notes.clone(),
                    tags: self.add_tags.clone(),
                    password_history: Vec::new(),
                    favorite: false,
                    created_at: now.clone(),
                    updated_at: now,
                };
                session.entries.push(entry);

                let vault = crate::vault::Vault {
                    entries: session.entries.clone(),
                };
                match vault.save_with_key(
                    &self.vault_path,
                    &session.vault_key,
                    &session.salt,
                ) {
                    Ok(()) => {
                        self.show_add_dialog = false;
                        self.add_name.clear();
                        self.add_password.clear();
                        self.add_url.clear();
                        self.add_notes.clear();
                        self.add_tags.clear();
                        self.add_error.clear();
                        self.add_show_password = false;
                        self.add_show_gen_config = false;
                    }
                    Err(e) => {
                        self.add_error = format!("Save failed: {}", e);
                    }
                }
            }
        }

        // toast overlay for transient messages
        if let Some(at) = self.csv_message_at {
            if at.elapsed() > std::time::Duration::from_secs(5) {
                self.csv_message.clear();
                self.csv_message_at = None;
            }
        }
        if !self.csv_message.is_empty() {
            egui::Area::new(egui::Id::new("csv_toast"))
                .anchor(egui::Align2::CENTER_BOTTOM, [0.0, -40.0])
                .show(ctx, |ui| {
                    egui::Frame::none()
                        .fill(egui::Color32::from_rgba_premultiplied(20, 20, 20, 220))
                        .rounding(4.0)
                        .inner_margin(egui::Margin::symmetric(16.0, 8.0))
                        .show(ui, |ui| {
                            ui.label(
                                egui::RichText::new(&self.csv_message)
                                    .color(egui::Color32::from_rgb(180, 220, 180)),
                            );
                        });
                });
        }
    }
}
