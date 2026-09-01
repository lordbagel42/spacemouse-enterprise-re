//! `smconf`: a native GUI for binding Onshape commands to the SpaceMouse Enterprise's
//! twelve function keys, with a live preview of the physical 640x150 LCD.
//!
//! Never touches USB and never requires `smnld` to be running: it edits `bindings.toml`
//! directly, and the daemon (if running) picks up the change within about a second via its
//! own mtime poll.

mod app;
mod state;
mod status;

use eframe::egui;
use nlserver::bindings::BindingsFile;
use nlserver::catalogue::CatalogueStore;
use std::process::ExitCode;

/// What to do based on argv, decided *before* anything from `eframe` is touched — a
/// headless `--help` or `--version` must return instantly, never open a window or block
/// waiting for a display that may not exist.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Action {
    /// No recognised argument: launch the GUI.
    Run,
    /// `--help`/`-h`: print usage and exit 0.
    Help,
    /// `--version`/`-V`: print the crate version and exit 0.
    Version,
    /// Anything else: the offending argument, to name in the error and exit non-zero.
    Error(String),
}

/// The pure decision behind [`main`]'s argv handling, with no I/O and no `eframe`, so it
/// is testable directly. Deliberately not `clap`: three flags and zero subcommands don't
/// need an argument-parser dependency, unlike `nlserver`'s real subcommands.
fn parse_args(args: &[String]) -> Action {
    match args.first() {
        None => Action::Run,
        Some(flag) if flag == "--help" || flag == "-h" => Action::Help,
        Some(flag) if flag == "--version" || flag == "-V" => Action::Version,
        Some(other) => Action::Error(other.clone()),
    }
}

const USAGE: &str = "\
smconf - bind Onshape commands to a SpaceMouse Enterprise's twelve function keys, with a
live preview of the device's physical 640x150 LCD.

Needs neither the daemon (smnld) nor the device itself. It reads Onshape's command
catalogue from $XDG_DATA_HOME/smnld/catalogue (~/.local/share/smnld/catalogue if unset)
and writes key bindings to $XDG_CONFIG_HOME/smnld/bindings.toml
(~/.config/smnld/bindings.toml if unset). A running smnld picks up an edited bindings
file within about a second, with no restart.

USAGE:
    smconf              launch the configurator window
    smconf --help       show this text
    smconf --version    show the version
";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match parse_args(&args) {
        Action::Help => {
            print!("{USAGE}");
            ExitCode::SUCCESS
        }
        Action::Version => {
            println!("smconf {}", env!("CARGO_PKG_VERSION"));
            ExitCode::SUCCESS
        }
        Action::Error(bad) => {
            eprintln!("smconf: unrecognised argument: {bad}\n");
            eprint!("{USAGE}");
            ExitCode::from(2)
        }
        Action::Run => run_gui(),
    }
}

/// Opens the window. Split out from [`main`] so argv handling never has to touch `eframe`,
/// `egui`, or any GPU/windowing code to answer `--help`/`--version`/an unrecognised flag.
fn run_gui() -> ExitCode {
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

    let result = eframe::run_native(
        "SpaceMouse Configurator",
        options,
        Box::new(move |_cc| Ok(Box::new(app::ConfiguratorApp::new(bindings_path, catalogue_root)))),
    );

    // eframe::Error implements Display with a real sentence per variant (no GPU, no
    // display server, app creation failed, ...) — surface that, not a raw Debug dump, so
    // someone launching this from a desktop icon on a machine with no GPU gets a message
    // instead of a backtrace.
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("smconf: failed to start: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn no_arguments_launches_the_gui() {
        assert_eq!(parse_args(&args(&[])), Action::Run);
    }

    #[test]
    fn help_flags_are_recognised() {
        assert_eq!(parse_args(&args(&["--help"])), Action::Help);
        assert_eq!(parse_args(&args(&["-h"])), Action::Help);
    }

    #[test]
    fn version_flags_are_recognised() {
        assert_eq!(parse_args(&args(&["--version"])), Action::Version);
        assert_eq!(parse_args(&args(&["-V"])), Action::Version);
    }

    #[test]
    fn an_unrecognised_argument_is_an_error_naming_it() {
        assert_eq!(parse_args(&args(&["--bogus"])), Action::Error("--bogus".to_string()));
        assert_eq!(parse_args(&args(&["frobnicate"])), Action::Error("frobnicate".to_string()));
    }
}
