//! `smconf`: a native GUI for binding Onshape commands to the SpaceMouse Enterprise's
//! twelve function keys, with a live preview of the physical 640x150 LCD.
//!
//! Never touches USB and never requires `smnld` to be running: it edits `bindings.toml`
//! directly, and the daemon (if running) picks up the change within about a second via its
//! own mtime poll.

mod app;
mod state;

use eframe::egui;
use nlserver::bindings::BindingsFile;
use nlserver::catalogue::CatalogueStore;

fn main() -> eframe::Result {
    // Sized to comfortably fit the 640x150 preview at 2x (1280x300) plus the ActionSet/
    // theme header, the slot grid and the command browser without scrolling on a 1080p
    // screen; `with_min_inner_size` stops a user shrinking it below the point the preview
    // and slot grid still fit side by side.
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1400.0, 900.0])
            .with_min_inner_size([1100.0, 760.0])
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
