#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
#![cfg_attr(test, allow(clippy::unwrap_used))]
#![cfg_attr(feature = "demo", allow(dead_code))]

mod app;
mod cfx;
mod i18n;
mod sanitize;
mod ui;

use std::sync::Arc;

use eframe::egui;

static WINDOW_ICON: &[u8] = include_bytes!("../assets/logo/logo-256.png");

fn window_icon() -> Option<Arc<egui::IconData>> {
    let img = image::load_from_memory_with_format(WINDOW_ICON, image::ImageFormat::Png).ok()?.to_rgba8();
    Some(Arc::new(egui::IconData { width: img.width(), height: img.height(), rgba: img.into_raw() }))
}

fn main() -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_title("CfxLens")
        .with_app_id("cfxlens")
        .with_inner_size([1680.0, 960.0])
        .with_min_inner_size([1100.0, 640.0]);
    if let Some(icon) = window_icon() {
        viewport = viewport.with_icon(icon);
    }
    // No persistence: nothing is written to disk.
    let options = eframe::NativeOptions { viewport, persist_window: false, ..Default::default() };
    eframe::run_native("CfxLens", options, Box::new(|cc| Ok(Box::new(app::App::new(cc)))))
}
