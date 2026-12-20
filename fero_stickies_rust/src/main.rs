#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app_state;
mod constants;
mod data;
mod theme;
mod ui;

use std::sync::Arc;

use app_state::FeroStickiesApp;
use constants::{
    APP_NAME, LIST_WINDOW_HEIGHT, LIST_WINDOW_MIN_HEIGHT, LIST_WINDOW_MIN_WIDTH, LIST_WINDOW_WIDTH,
};
use egui::{IconData, Vec2, ViewportBuilder};

/// Decodes the embedded `assets/logo.png` into a compact 64×64 RGBA `IconData`
/// for the window and taskbar/dock icon on Windows, macOS, and Linux.
pub fn load_app_icon() -> Option<Arc<IconData>> {
    let bytes = include_bytes!("../assets/logo.png");
    let img = image::load_from_memory(bytes).ok()?;
    let resized = img.resize_exact(64, 64, image::imageops::FilterType::Lanczos3);
    let rgba = resized.to_rgba8();
    let (width, height) = rgba.dimensions();
    Some(Arc::new(IconData {
        rgba: rgba.into_raw(),
        width,
        height,
    }))
}

fn main() -> eframe::Result<()> {
    let app_icon = load_app_icon();

    let mut viewport = ViewportBuilder::default()
        .with_title(APP_NAME)
        .with_inner_size(Vec2::new(LIST_WINDOW_WIDTH, LIST_WINDOW_HEIGHT))
        .with_min_inner_size(Vec2::new(LIST_WINDOW_MIN_WIDTH, LIST_WINDOW_MIN_HEIGHT))
        .with_decorations(false)
        .with_transparent(false);

    if let Some(icon) = app_icon.clone() {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        ..Default::default()
    };

    eframe::run_native(
        APP_NAME,
        options,
        Box::new(move |cc| Ok(Box::new(FeroStickiesApp::new(cc, app_icon)))),
    )
}
