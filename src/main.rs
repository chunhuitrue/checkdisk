mod config;
mod gui;

use eframe::egui;
use gui::app::CheckdiskApp;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1200.0, 800.0]),
        ..Default::default()
    };
    let (config, config_error) = config::Config::load();

    eframe::run_native(
        "checkdisk",
        options,
        Box::new(move |cc| Ok(Box::new(CheckdiskApp::new(cc, config, config_error)))),
    )
}
