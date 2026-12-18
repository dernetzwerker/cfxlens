//! Country flags: embedded atlas (lipis/flag-icons, MIT) for the UI, emoji for text exports.
//! Windows does not render flag emoji, hence the images.

use std::collections::HashMap;

use eframe::egui::{self, Rect, Response, TextureHandle, Vec2, pos2, vec2};

use super::flags_index::{CELL_H, CELL_W, CODES, COLS, PAD};

static ATLAS_PNG: &[u8] = include_bytes!("../../assets/flags.png");

pub struct Flags {
    tex: TextureHandle,
    index: HashMap<&'static str, usize>,
    atlas_size: Vec2,
}

impl Flags {
    pub fn load(ctx: &egui::Context) -> Option<Self> {
        let img = image::load_from_memory_with_format(ATLAS_PNG, image::ImageFormat::Png).ok()?.to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let tex = ctx.load_texture(
            "flag-atlas",
            egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw()),
            egui::TextureOptions::LINEAR,
        );
        let index = CODES.iter().enumerate().map(|(i, c)| (*c, i)).collect();
        Some(Self { tex, index, atlas_size: vec2(size[0] as f32, size[1] as f32) })
    }

    fn uv(&self, code: &str) -> Option<Rect> {
        let i = u32::try_from(*self.index.get(code)?).ok()?;
        let (x, y) = ((i % COLS) * (CELL_W + PAD), (i / COLS) * (CELL_H + PAD));
        let (w, h) = (self.atlas_size.x, self.atlas_size.y);
        Some(Rect::from_min_max(pos2(x as f32 / w, y as f32 / h), pos2((x + CELL_W) as f32 / w, (y + CELL_H) as f32 / h)))
    }

    /// Draws a 4:3 flag of height `h`; unknown codes get an outlined placeholder.
    pub fn show(&self, ui: &mut egui::Ui, code: &str, h: f32, tooltip: &str) -> Response {
        let size = vec2(h * 4.0 / 3.0, h);
        let resp = match self.uv(code) {
            Some(uv) => ui.add(egui::Image::new(egui::load::SizedTexture::new(self.tex.id(), size)).uv(uv).corner_radius(2.0)),
            None => {
                let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::hover());
                let stroke = ui.visuals().widgets.noninteractive.bg_stroke;
                ui.painter().rect_stroke(rect.shrink(0.5), 2.0, stroke, egui::StrokeKind::Inside);
                resp
            }
        };
        if tooltip.is_empty() { resp } else { resp.on_hover_text(tooltip) }
    }
}

/// `de-DE` → `DE`; language-only locales map to their main country; `root-AQ` means unset.
pub fn country_from_locale(locale: &str) -> String {
    let mut parts = locale.split(['-', '_']);
    let lang = parts.next().unwrap_or("").to_ascii_lowercase();
    if lang == "root" {
        return String::new();
    }
    if let Some(region) = parts.find(|p| p.len() == 2 && p.chars().all(|c| c.is_ascii_alphabetic())) {
        return region.to_ascii_uppercase();
    }
    let fallback = match lang.as_str() {
        "de" => "DE",
        "en" => "US",
        "fr" => "FR",
        "es" => "ES",
        "pt" => "BR",
        "it" => "IT",
        "nl" => "NL",
        "pl" => "PL",
        "ru" => "RU",
        "tr" => "TR",
        "cs" => "CZ",
        "da" => "DK",
        "sv" => "SE",
        "fi" => "FI",
        "ja" => "JP",
        "ko" => "KR",
        "zh" => "CN",
        "ar" => "SA",
        _ => "",
    };
    fallback.to_string()
}

/// Unicode regional-indicator flag, e.g. `DE` → 🇩🇪.
pub fn emoji(code: &str) -> String {
    if code.len() != 2 || !code.chars().all(|c| c.is_ascii_alphabetic()) {
        return String::new();
    }
    code.to_ascii_uppercase().chars().filter_map(|c| char::from_u32(0x1F1E6 + (c as u32 - 'A' as u32))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_to_country() {
        assert_eq!(country_from_locale("de-DE"), "DE");
        assert_eq!(country_from_locale("en_GB"), "GB");
        assert_eq!(country_from_locale("pt"), "BR");
        assert_eq!(country_from_locale("root-AQ"), "");
        assert_eq!(country_from_locale("sr-Latn-RS"), "RS");
    }

    #[test]
    fn emoji_flags() {
        assert_eq!(emoji("DE"), "🇩🇪");
        assert_eq!(emoji("us"), "🇺🇸");
        assert_eq!(emoji("D1"), "");
    }

    #[test]
    fn atlas_is_consistent() {
        let img = image::load_from_memory(ATLAS_PNG).unwrap();
        assert_eq!(img.width(), COLS * (CELL_W + PAD));
        assert_eq!(img.height(), (CODES.len() as u32).div_ceil(COLS) * (CELL_H + PAD));
    }
}
