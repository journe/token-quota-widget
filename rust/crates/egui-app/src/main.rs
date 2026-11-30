#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod ui;

const ICON_PNG: &[u8] = include_bytes!("../../../assets/icon-256.png");

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Token 额度面板 · Rust")
            .with_inner_size([420.0, 760.0])
            .with_min_inner_size([360.0, 520.0])
            .with_icon(window_icon()),
        ..Default::default()
    };

    eframe::run_native(
        "Token 额度面板 · Rust",
        options,
        Box::new(|creation_context| {
            ui::install_fonts(&creation_context.egui_ctx);
            Ok(Box::new(app::QuotaApp::new(&creation_context.egui_ctx)))
        }),
    )
}

fn window_icon() -> egui::IconData {
    eframe::icon_data::from_png_bytes(ICON_PNG).unwrap_or_else(|_| egui::IconData {
        width: 1,
        height: 1,
        rgba: vec![0, 0, 0, 0],
    })
}
