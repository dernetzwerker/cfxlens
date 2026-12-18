//! Filter sidebar.

use eframe::egui::{self, RichText, vec2};

use super::App;
use crate::cfx::filter::{Filters, GameFilter, SortKey};
use crate::i18n::{Strings, fmt};
use crate::sanitize::csv_field;
use crate::ui::flags::emoji;
use crate::ui::theme::{ACCENT, BAD, MUTED};
use crate::ui::widgets::{chip, section_label};

pub(super) fn search_id() -> egui::Id {
    egui::Id::unique("cfxlens-search")
}

fn sort_label(s: &Strings, k: SortKey) -> &'static str {
    match k {
        SortKey::Players => s.sort_players,
        SortKey::Boost => s.sort_boost,
        SortKey::Name => s.sort_name,
        SortKey::Slots => s.sort_slots,
        SortKey::Resources => s.sort_resources,
    }
}

impl App {
    pub(super) fn sidebar(&mut self, ui: &mut egui::Ui) {
        let s = self.s();
        let before = self.filters.clone();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(s.filters).strong().size(17.0));
                let n = self.filters.active_count();
                if n > 0 {
                    chip(ui, fmt(s.active, &[&n]), ACCENT);
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button(s.reset).clicked() {
                            self.filters = Filters::default();
                        }
                    });
                }
            });

            section_label(ui, s.search);
            ui.add(
                egui::TextEdit::singleline(&mut self.filters.query)
                    .id(search_id())
                    .hint_text(format!("🔍  {}", s.search_hint))
                    .desired_width(f32::INFINITY),
            );
            if let Some(re) = &self.query.invalid_regex {
                ui.label(RichText::new(fmt(s.invalid_regex, &[re])).color(BAD).size(12.0));
            }
            egui::CollapsingHeader::new(RichText::new(s.syntax).size(12.0).color(MUTED)).id_salt("syntax").show(ui, |ui| {
                for (k, v) in [
                    ("rp esx", s.syn_and),
                    ("\"…\"", s.syn_phrase),
                    ("-esx", s.syn_exclude),
                    ("~regex", s.syn_regex),
                    ("res:qb-core", s.syn_resource),
                    ("tag:rp", s.syn_tag),
                    ("land:de", s.syn_country),
                    ("lang:de", s.syn_lang),
                    ("ip:51.75", s.syn_ip),
                ] {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(k).monospace().color(ACCENT));
                        ui.label(RichText::new(v).size(12.0).color(MUTED));
                    });
                }
            });

            section_label(ui, s.game);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.filters.game, GameFilter::FiveM, "FiveM");
                ui.selectable_value(&mut self.filters.game, GameFilter::RedM, "RedM");
                ui.selectable_value(&mut self.filters.game, GameFilter::All, s.all);
            });

            section_label(ui, s.country);
            self.country_picker(ui);

            section_label(ui, s.language_filter);
            let cur = if self.filters.lang.is_empty() { s.all_languages } else { self.lang.language_name(&self.filters.lang) };
            egui::ComboBox::from_id_salt("lang").selected_text(cur).width(ui.available_width()).height(420.0).show_ui(ui, |ui| {
                ui.selectable_value(&mut self.filters.lang, String::new(), s.all_languages);
                for (code, n) in &self.options.langs {
                    let label = format!("{} ({code})  ·  {n}", self.lang.language_name(code));
                    ui.selectable_value(&mut self.filters.lang, code.clone(), label);
                }
            });

            section_label(ui, s.tags);
            ui.add(
                egui::TextEdit::singleline(&mut self.filters.tags_include).hint_text(s.tags_include).desired_width(f32::INFINITY),
            );
            ui.add(
                egui::TextEdit::singleline(&mut self.filters.tags_exclude).hint_text(s.tags_exclude).desired_width(f32::INFINITY),
            );
            egui::ComboBox::from_id_salt("tagpick")
                .selected_text(s.popular_tags)
                .width(ui.available_width())
                .height(420.0)
                .show_ui(ui, |ui| {
                    for (tag, n) in &self.options.tags {
                        if ui.selectable_label(false, format!("{tag}  ·  {n}")).clicked() {
                            if !self.filters.tags_include.trim().is_empty() {
                                self.filters.tags_include.push_str(", ");
                            }
                            self.filters.tags_include.push_str(tag);
                        }
                    }
                });

            section_label(ui, s.server);
            ui.checkbox(&mut self.filters.hide_empty, s.hide_empty);
            ui.checkbox(&mut self.filters.hide_full, s.hide_full);
            ui.checkbox(&mut self.filters.only_onesync, s.only_onesync);
            ui.checkbox(&mut self.filters.only_pure, s.only_pure);
            ui.checkbox(&mut self.filters.hide_scripthook, s.hide_scripthook);
            egui::Grid::new("minvals").num_columns(2).spacing(vec2(8.0, 4.0)).show(ui, |ui| {
                ui.label(s.min_players);
                ui.add(egui::DragValue::new(&mut self.filters.min_players).range(0..=5000));
                ui.end_row();
                ui.label(s.min_slots);
                ui.add(egui::DragValue::new(&mut self.filters.min_slots).range(0..=5000));
                ui.end_row();
                ui.label(s.gamebuild);
                let cur = if self.filters.gamebuild.is_empty() { s.all.to_string() } else { self.filters.gamebuild.clone() };
                egui::ComboBox::from_id_salt("build").selected_text(cur).show_ui(ui, |ui| {
                    ui.selectable_value(&mut self.filters.gamebuild, String::new(), s.all);
                    for (b, n) in &self.options.builds {
                        ui.selectable_value(&mut self.filters.gamebuild, b.clone(), format!("{b}  ·  {n}"));
                    }
                });
                ui.end_row();
            });

            section_label(ui, s.sorting);
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("sort").selected_text(sort_label(s, self.filters.sort)).show_ui(ui, |ui| {
                    for k in SortKey::ALL {
                        if ui.selectable_value(&mut self.filters.sort, k, sort_label(s, k)).clicked() {
                            self.filters.sort_desc = k.default_desc();
                        }
                    }
                });
                let arrow = if self.filters.sort_desc { "⬇" } else { "⬆" };
                if ui.button(arrow).on_hover_text(s.reverse).clicked() {
                    self.filters.sort_desc = !self.filters.sort_desc;
                }
            });

            ui.add_space(12.0);
            if ui.add_sized([ui.available_width(), 28.0], egui::Button::new(format!("📋  {}", s.copy_csv))).clicked() {
                let csv = self.filtered_csv();
                self.copy(ui.ctx(), csv, s.what_list);
            }
            ui.add_space(8.0);
        });
        if self.filters != before {
            let query_changed = self.filters.query != before.query;
            self.refilter(query_changed);
        }
    }

    fn country_picker(&mut self, ui: &mut egui::Ui) {
        let s = self.s();
        let lang = self.lang;
        ui.horizontal(|ui| {
            if let Some(f) = &self.flags {
                f.show(ui, &self.filters.country, 16.0, "");
            }
            let cur = if self.filters.country.is_empty() { s.all_countries } else { lang.country_name(&self.filters.country) };
            egui::ComboBox::from_id_salt("country").selected_text(cur).width(ui.available_width()).height(420.0).show_ui(
                ui,
                |ui| {
                    ui.selectable_value(&mut self.filters.country, String::new(), s.all_countries);
                    for (code, n) in &self.options.countries {
                        ui.horizontal(|ui| {
                            if let Some(f) = &self.flags {
                                f.show(ui, code, 14.0, "");
                            }
                            ui.selectable_value(
                                &mut self.filters.country,
                                code.clone(),
                                format!("{}  ·  {n}", lang.country_name(code)),
                            );
                        });
                    }
                },
            );
        });
    }

    fn filtered_csv(&self) -> String {
        let mut out = String::from("join_code;name;players;slots;country;locale;tags;endpoints;link\n");
        for &i in &self.filtered {
            let e = &self.servers[i];
            let country = if e.country.is_empty() { String::new() } else { format!("{} {}", emoji(&e.country), e.country) };
            let row = [
                csv_field(&e.id),
                csv_field(&e.name),
                e.clients.to_string(),
                e.max_clients.to_string(),
                csv_field(&country),
                csv_field(&e.locale),
                csv_field(&e.tags.join(",")),
                csv_field(&e.connect_end_points.join(" ")),
                csv_field(&crate::cfx::http::join_url(&e.id)),
            ];
            out.push_str(&row.join(";"));
            out.push('\n');
        }
        out
    }
}
