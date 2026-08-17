//! `smconf`: a native GUI for binding Onshape commands to the SpaceMouse Enterprise's
//! twelve function keys, with a live preview of the physical 640x150 LCD.
//!
//! Never touches USB and never requires `smnld` to be running: it edits `bindings.toml`
//! directly, and the daemon (if running) picks up the change within about a second via its
//! own mtime poll.

mod app;

use eframe::egui;
use nlserver::bindings::BindingsFile;
use nlserver::catalogue::CatalogueStore;

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1360.0, 860.0])
            .with_title("SpaceMouse Configurator"),
        ..Default::default()
    };

    let bindings_path = BindingsFile::default_path();
    let catalogue_root = CatalogueStore::default_root();

    eframe::run_native(
        "SpaceMouse Configurator",
        options,
        Box::new(move |_cc| Ok(Box::new(app::ConfiguratorApp::new(bindings_path, catalogue_root)))),
    )
}
