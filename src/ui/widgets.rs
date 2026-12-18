//! Reusable widgets.

use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, RichText, Sense, Stroke, TextureHandle, Vec2, vec2};

use super::theme::{ACCENT, BAD, BG, BORDER, CARD, GOOD, MUTED, WARN};

/// Framed card with an optional title.
pub fn card<R>(ui: &mut egui::Ui, title: Option<&str>, body: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(CARD)
        .stroke(Stroke::new(1.0, BORDER))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::same(10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if let Some(t) = title {
                ui.label(RichText::new(t).strong().size(15.0));
                ui.add_space(2.0);
            }
            body(ui)
        })
        .inner
}

pub fn chip(ui: &mut egui::Ui, text: impl Into<String>, color: Color32) -> egui::Response {
    egui::Frame::new()
        .fill(color.linear_multiply(0.18))
        .stroke(Stroke::new(1.0, color.linear_multiply(0.6)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(7, 2))
        .show(ui, |ui| ui.label(RichText::new(text.into()).color(color).size(12.0)))
        .response
}

pub fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.add_space(4.0);
    ui.label(RichText::new(text.to_uppercase()).size(11.0).color(MUTED).strong());
}

pub fn primary_button(ui: &mut egui::Ui, text: &str) -> egui::Response {
    ui.add(egui::Button::new(RichText::new(text).strong().color(Color32::WHITE)).fill(ACCENT))
}

/// Player count with a fill bar (green → yellow → red).
pub fn player_bar(ui: &mut egui::Ui, clients: i64, max: i64, size: Vec2) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let frac = if max > 0 { (clients as f32 / max as f32).clamp(0.0, 1.0) } else { 0.0 };
    let color = match frac {
        _ if clients == 0 => MUTED,
        f if f >= 1.0 => BAD,
        f if f >= 0.85 => WARN,
        _ => GOOD,
    };
    let p = ui.painter();
    let radius = CornerRadius::same((size.y / 2.0).min(6.0) as u8);
    p.rect_filled(rect, radius, BG);
    if frac > 0.0 {
        let mut fill = rect;
        fill.set_width((rect.width() * frac).max(size.y.min(6.0)));
        p.rect_filled(fill, radius, color.linear_multiply(0.75));
    }
    let font = FontId::proportional((size.y * 0.62).clamp(10.0, 14.0));
    p.text(rect.center(), egui::Align2::CENTER_CENTER, format!("{clients} / {max}"), font, Color32::WHITE);
    resp
}

/// Server logo, or a lettered placeholder while it is missing.
pub fn server_logo(ui: &mut egui::Ui, tex: Option<&TextureHandle>, title: &str, size: f32) -> egui::Response {
    let radius = (size * 0.18).round();
    if let Some(t) = tex {
        return ui.add(egui::Image::new(t).fit_to_exact_size(vec2(size, size)).corner_radius(radius));
    }
    let (rect, resp) = ui.allocate_exact_size(vec2(size, size), Sense::hover());
    ui.painter().rect_filled(rect, radius, ACCENT.linear_multiply(0.22));
    let letter = title.chars().find(|c| c.is_alphanumeric()).map_or('?', |c| c.to_uppercase().next().unwrap_or(c));
    ui.painter().text(rect.center(), egui::Align2::CENTER_CENTER, letter, FontId::proportional(size * 0.5), ACCENT);
    resp
}

const LABEL_WIDTH: f32 = 150.0;

/// Copy request emitted by a widget: (text, what was copied).
pub type CopyRequest = Option<(String, String)>;

/// Label/value grid with copy buttons. Widths are derived from the space at
/// creation time so the surrounding panel can never grow itself.
pub struct Fields<'a> {
    value_width: f32,
    copy_tip: &'a str,
    pub copied: &'a mut CopyRequest,
}

impl<'a> Fields<'a> {
    pub fn new(copy_tip: &'a str, copied: &'a mut CopyRequest) -> Self {
        Self { value_width: 280.0, copy_tip, copied }
    }

    pub fn grid(
        &mut self,
        ui: &mut egui::Ui,
        id: impl std::hash::Hash + std::fmt::Debug,
        add: impl FnOnce(&mut Self, &mut egui::Ui),
    ) {
        self.value_width = (ui.available_width() - LABEL_WIDTH - 70.0).max(120.0);
        egui::Grid::new(id)
            .num_columns(3)
            .striped(true)
            .min_col_width(60.0)
            .spacing(vec2(10.0, 5.0))
            .show(ui, |ui| add(self, ui));
    }

    fn label(ui: &mut egui::Ui, label: &str) {
        ui.scope(|ui| {
            ui.set_max_width(LABEL_WIDTH);
            ui.add(egui::Label::new(RichText::new(label).color(MUTED)).wrap());
        });
    }

    fn value(&self, ui: &mut egui::Ui, text: impl Into<egui::WidgetText>) {
        ui.scope(|ui| {
            ui.set_max_width(self.value_width);
            ui.add(egui::Label::new(text).wrap());
        });
    }

    /// Value with copy button; skipped when empty.
    pub fn kv(&mut self, ui: &mut egui::Ui, label: &str, value: &str) {
        if value.is_empty() {
            return;
        }
        Self::label(ui, label);
        self.value(ui, value);
        if ui.small_button("📋").on_hover_text(self.copy_tip).clicked() {
            *self.copied = Some((value.to_string(), label.to_string()));
        }
        ui.end_row();
    }

    /// Informational row without copy button.
    pub fn note(&mut self, ui: &mut egui::Ui, label: &str, value: &str, color: Color32) {
        Self::label(ui, label);
        self.value(ui, RichText::new(value).color(color));
        ui.label("");
        ui.end_row();
    }
}
