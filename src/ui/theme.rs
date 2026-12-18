//! Colour palette and global style.

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Stroke, TextStyle};

pub const ACCENT: Color32 = Color32::from_rgb(242, 101, 34);
pub const BG: Color32 = Color32::from_rgb(18, 19, 24);
pub const PANEL: Color32 = Color32::from_rgb(24, 26, 32);
pub const CARD: Color32 = Color32::from_rgb(32, 35, 43);
pub const CARD_HI: Color32 = Color32::from_rgb(42, 46, 56);
pub const BORDER: Color32 = Color32::from_rgb(52, 56, 68);
pub const TEXT: Color32 = Color32::from_rgb(222, 225, 232);
pub const MUTED: Color32 = Color32::from_rgb(140, 146, 160);
pub const GOOD: Color32 = Color32::from_rgb(76, 201, 120);
pub const WARN: Color32 = Color32::from_rgb(240, 190, 60);
pub const BAD: Color32 = Color32::from_rgb(240, 90, 90);
pub const INFO: Color32 = Color32::from_rgb(96, 165, 250);

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.style_mut_of(egui::Theme::Dark, |s| {
        s.text_styles = [
            (TextStyle::Heading, FontId::new(20.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(14.0, FontFamily::Proportional)),
            (TextStyle::Small, FontId::new(11.5, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace)),
        ]
        .into();
        s.spacing.item_spacing = egui::vec2(8.0, 6.0);
        s.spacing.button_padding = egui::vec2(10.0, 5.0);
        s.spacing.interact_size.y = 26.0;
        s.spacing.combo_width = 220.0;

        let v = &mut s.visuals;
        v.override_text_color = Some(TEXT);
        v.panel_fill = PANEL;
        v.window_fill = PANEL;
        v.extreme_bg_color = BG;
        v.faint_bg_color = Color32::from_rgb(28, 30, 37);
        v.hyperlink_color = INFO;
        v.selection.bg_fill = ACCENT.linear_multiply(0.55);
        v.selection.stroke = Stroke::new(1.0, Color32::WHITE);
        v.window_corner_radius = CornerRadius::same(10);
        v.menu_corner_radius = CornerRadius::same(8);
        v.window_stroke = Stroke::new(1.0, BORDER);
        let r = CornerRadius::same(6);
        let w = &mut v.widgets;
        w.noninteractive.bg_stroke = Stroke::new(1.0, BORDER);
        w.noninteractive.corner_radius = r;
        w.inactive.weak_bg_fill = CARD_HI;
        w.inactive.bg_fill = CARD_HI;
        w.inactive.corner_radius = r;
        w.inactive.bg_stroke = Stroke::NONE;
        w.hovered.weak_bg_fill = Color32::from_rgb(56, 61, 74);
        w.hovered.bg_fill = Color32::from_rgb(56, 61, 74);
        w.hovered.bg_stroke = Stroke::new(1.0, ACCENT.linear_multiply(0.7));
        w.hovered.corner_radius = r;
        w.active.weak_bg_fill = ACCENT.linear_multiply(0.8);
        w.active.bg_fill = ACCENT.linear_multiply(0.8);
        w.active.corner_radius = r;
        w.open.weak_bg_fill = CARD_HI;
        w.open.corner_radius = r;
    });
}
