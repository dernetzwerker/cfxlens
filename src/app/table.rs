//! Server list table.

use eframe::egui::{self, RichText, Sense, vec2};
use egui_extras::{Column, TableBuilder};

use super::App;
use crate::cfx::filter::SortKey;
use crate::cfx::server::Game;
use crate::ui::theme::{ACCENT, MUTED, WARN};
use crate::ui::widgets::{player_bar, server_logo};

const ROW_HEIGHT: f32 = 32.0;

impl App {
    pub(super) fn server_table(&mut self, ui: &mut egui::Ui) {
        let s = self.s();
        if self.servers.is_empty() || self.filtered.is_empty() {
            let text = match (&self.list_state, self.servers.is_empty()) {
                (super::ListState::Failed(_), true) => s.list_failed,
                (_, true) => s.list_loading,
                _ => s.no_results,
            };
            ui.centered_and_justified(|ui| ui.label(RichText::new(text).size(15.0).color(MUTED)));
            return;
        }

        let mut clicked: Option<String> = None;
        let mut sort_click: Option<SortKey> = None;
        let (cur_sort, desc) = (self.filters.sort, self.filters.sort_desc);
        let selected = self.selected.as_deref();
        let lang = self.lang;
        let (flags, icons, show_logos) = (self.flags.as_ref(), &mut self.icons, self.show_logos);
        let details = &self.details;
        let (servers, filtered) = (&self.servers, &self.filtered);

        TableBuilder::new(ui)
            .striped(true)
            .sense(Sense::click())
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::exact(24.0))
            .column(Column::exact(30.0))
            .column(Column::remainder().at_least(160.0).clip(true))
            .column(Column::exact(118.0))
            .column(Column::initial(150.0).at_least(60.0).clip(true).resizable(true))
            .column(Column::exact(64.0))
            .column(Column::exact(78.0))
            .header(26.0, |mut h| {
                let cols = [
                    ("", None),
                    ("", None),
                    (s.col_name, Some(SortKey::Name)),
                    (s.col_players, Some(SortKey::Players)),
                    (s.col_tags, None),
                    (s.col_boost, Some(SortKey::Boost)),
                    (s.col_code, None),
                ];
                for (title, key) in cols {
                    h.col(|ui| {
                        let active = key == Some(cur_sort);
                        let arrow = if !active {
                            ""
                        } else if desc {
                            " ⬇"
                        } else {
                            " ⬆"
                        };
                        let text = RichText::new(format!("{title}{arrow}")).strong().color(if active { ACCENT } else { MUTED });
                        if let Some(k) = key {
                            if ui.add(egui::Label::new(text).sense(Sense::click())).on_hover_text(s.sort_hint).clicked() {
                                sort_click = Some(k);
                            }
                        } else {
                            ui.label(text);
                        }
                    });
                }
            })
            .body(|body| {
                body.rows(ROW_HEIGHT, filtered.len(), |mut row| {
                    let e = &servers[filtered[row.index()]];
                    row.set_selected(selected == Some(e.id.as_str()));
                    row.col(|ui| {
                        if let Some(f) = flags {
                            f.show(ui, &e.country, 14.0, lang.country_name(&e.country));
                        }
                    });
                    row.col(|ui| {
                        // The list may lack `icon_url`; a loaded detail can provide it.
                        let url = e
                            .logo_url
                            .as_deref()
                            .or_else(|| details.get(&e.id).and_then(super::jobs::Load::done).and_then(|d| d.logo_url.as_deref()));
                        let tex = if show_logos { icons.get(&e.id, url, super::icons::LOGO_PX) } else { None };
                        server_logo(ui, tex, &e.name, 24.0);
                    });
                    row.col(|ui| {
                        if e.game == Game::RedM {
                            ui.label(RichText::new("RedM").size(10.5).color(WARN));
                        }
                        ui.add(egui::Label::new(&e.name).truncate().selectable(false)).on_hover_ui(|ui| {
                            ui.label(RichText::new(&e.hostname).strong());
                            if !e.project_desc.is_empty() {
                                ui.label(&e.project_desc);
                            }
                            ui.label(RichText::new(format!("{} · {}", e.locale, e.id)).color(MUTED));
                        });
                    });
                    row.col(|ui| {
                        player_bar(ui, e.clients.into(), e.max_clients.into(), vec2(108.0, 18.0));
                    });
                    row.col(|ui| {
                        ui.add(
                            egui::Label::new(RichText::new(e.tags.join(", ")).color(MUTED).size(12.5))
                                .truncate()
                                .selectable(false),
                        );
                    });
                    row.col(|ui| {
                        let (text, color) =
                            if e.upvote > 0 { (format!("🚀 {}", e.upvote), ACCENT) } else { ("0".into(), MUTED) };
                        ui.label(RichText::new(text).color(color));
                    });
                    row.col(|ui| {
                        ui.label(RichText::new(&e.id).monospace().color(MUTED));
                    });
                    if row.response().clicked() {
                        clicked = Some(e.id.clone());
                    }
                });
            });

        if let Some(k) = sort_click {
            self.set_sort(k);
        }
        if let Some(id) = clicked {
            self.select(id);
        }
    }
}
