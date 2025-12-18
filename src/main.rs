#![windows_subsystem = "windows"]
use eframe::egui;

mod app;
mod jar_processor;
mod image_processor;
mod config;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 600.0])
            .with_title("minecraft assets draw tool"),
        ..Default::default()
    };

    eframe::run_native(
        "minecraft assets draw tool",
        options,
        Box::new(|_cc| Ok(Box::new(app::ResourceExtractorApp::default()))),
    )
}
