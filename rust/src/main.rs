#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod ui;

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Token 额度面板 · Rust")
            .with_inner_size([420.0, 760.0])
            .with_min_inner_size([360.0, 520.0]),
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
