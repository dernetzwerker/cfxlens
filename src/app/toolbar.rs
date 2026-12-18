//! Top bar and status bar.

use std::time::Duration;

use eframe::egui::{self, Key, RichText};

use super::{App, ListState, Tab};
use crate::cfx::http;
use crate::i18n::{Lang, fmt};
use crate::ui::theme::{BAD, GOOD, MUTED, WARN};
use crate::ui::widgets::primary_button;

impl App {
    pub(super) fn toolbar(&mut self, ui: &mut egui::Ui) {
        let s = self.s();
        ui.horizontal(|ui| {
            if let Some(logo) = &self.header_logo {
                ui.add(egui::Image::new(logo).fit_to_exact_size(egui::vec2(26.0, 26.0)));
            }
            ui.label(RichText::new("CfxLens").strong().size(20.0));
            ui.label(RichText::new(s.app_subtitle).color(MUTED));
            ui.add_space(12.0);

            let loading = matches!(self.list_state, ListState::Loading(_));
            if ui.add_enabled(!loading, egui::Button::new(format!("⟳  {}", s.refresh))).on_hover_text(s.refresh_hint).clicked()
            {
                self.load_list();
            }
            match &self.list_state {
                ListState::Loading(n) => {
                    ui.spinner();
                    ui.label(RichText::new(fmt(s.loading_list, &[&format!("{:.1}", *n as f64 / 1_048_576.0)])).color(MUTED));
                }
                ListState::Failed(e) => {
                    ui.label(RichText::new(format!("⚠ {}", fmt(s.list_error, &[e]))).color(BAD));
                }
                _ => {}
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.settings_menu(ui);
                self.language_menu(ui);
                ui.separator();
                self.privacy_button(ui);

                let (label, color) = if self.allow_direct { (s.direct_on, WARN) } else { (s.direct_off, MUTED) };
                let icon = if self.allow_direct { "🔓" } else { "🔒" };
                let toggle = egui::Button::new(RichText::new(format!("{icon} {label}")).color(color)).selected(self.allow_direct);
                let hint = if self.jobs.http.privacy().is_protected() {
                    format!("{}\n\n🛡 {}", s.direct_hint, s.protected_note)
                } else {
                    s.direct_hint.to_string()
                };
                if ui.add(toggle).on_hover_text(hint).clicked() {
                    self.allow_direct = !self.allow_direct;
                    if let Some(id) = self.selected.clone() {
                        let eps = self.selected_endpoints();
                        self.run_direct(&id, &eps);
                    }
                }
                ui.separator();

                let go = primary_button(ui, s.analyze).clicked();
                let input = ui.add(egui::TextEdit::singleline(&mut self.manual_code).hint_text(s.join_hint).desired_width(210.0));
                if go || (input.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter))) {
                    match http::parse_join_code(&self.manual_code) {
                        Some(code) => {
                            self.load_detail(&code);
                            self.selected = Some(code);
                            self.tab = Tab::Overview;
                        }
                        None => self.error_toast(s.invalid_code),
                    }
                }
            });
        });
    }

    fn language_menu(&mut self, ui: &mut egui::Ui) {
        let current = self.lang;
        egui::ComboBox::from_id_salt("ui-language")
            .selected_text(current.native_name())
            .width(150.0)
            .height(320.0)
            .show_ui(ui, |ui| {
                for lang in Lang::ALL {
                    ui.horizontal(|ui| {
                        if let Some(f) = &self.flags {
                            f.show(ui, lang.flag(), 14.0, "");
                        }
                        ui.selectable_value(&mut self.lang, lang, lang.native_name());
                    });
                }
            })
            .response
            .on_hover_text(current.strings().language);
        if let Some(f) = &self.flags {
            f.show(ui, self.lang.flag(), 16.0, "");
        }
    }

    fn settings_menu(&mut self, ui: &mut egui::Ui) {
        let s = self.s();
        ui.menu_button("⚙", |ui| {
            ui.label(RichText::new(s.settings).strong());
            ui.separator();
            ui.checkbox(&mut self.show_logos, s.show_logos).on_hover_text(s.show_logos_hint);
            ui.separator();
            if ui.button(format!("🩺  {}", s.copy_diagnostics)).clicked() {
                let text = self.diagnostics();
                self.copy(ui.ctx(), text, s.what_diag);
                ui.close();
            }
        })
        .response
        .on_hover_text(s.settings);
    }

    pub(super) fn status_bar(&mut self, ui: &mut egui::Ui) {
        let s = self.s();
        let small = |t: String| RichText::new(t).size(12.0).color(MUTED);
        ui.horizontal(|ui| {
            ui.label(small(fmt(
                s.status_servers,
                &[&self.num(self.filtered.len() as i64), &self.num(self.servers.len() as i64)],
            )));
            ui.separator();
            ui.label(small(fmt(s.status_players, &[&self.num(self.filtered_players), &self.num(self.total_players)])));
            if let ListState::Loaded { at, skipped } = &self.list_state {
                ui.separator();
                let mins = at.elapsed().as_secs() / 60;
                ui.label(small(if mins == 0 { s.updated_now.into() } else { fmt(s.updated_ago, &[&mins]) }));
                if *skipped > 0 {
                    ui.label(small(fmt(s.skipped, &[skipped])));
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match &self.toast {
                Some(t) if t.at.elapsed() < Duration::from_millis(2500) => {
                    ui.label(RichText::new(&t.text).color(if t.ok { GOOD } else { BAD }).strong());
                    ui.ctx().request_repaint_after(Duration::from_millis(250));
                }
                _ => {
                    ui.label(small(s.shortcuts.into()));
                }
            });
        });
    }
}
