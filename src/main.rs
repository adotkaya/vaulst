mod app;
mod crypto;
mod generator;
mod session;
mod strength;
mod ui;
mod vault;

use app::VaulstApp;

fn main() -> Result<(), eframe::Error> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([950.0, 650.0])
            .with_min_inner_size([600.0, 400.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Vaulst",
        options,
        Box::new(|_cc| Box::new(VaulstApp::new())),
    )
}
