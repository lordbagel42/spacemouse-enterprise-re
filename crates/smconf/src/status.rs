//! "Is the driver actually working right now" — the piece the old configurator was missing.
//!
//! The window edits `bindings.toml` whether or not `smnld` is running, which is convenient
//! but hid the single most useful fact from anyone opening it: whether the daemon is up and
//! Onshape can talk to it. This module answers that, and the answer drives the header chips
//! and the "Start driver" button.
//!
//! Everything here that reads the machine ([`probe`], [`start_driver`]) is deliberately thin
//! and side-effect-honest; the wording and severity of each chip ([`DriverStatus`]'s chip
//! methods) is pure, so the exact text a user reads is pinned by tests with no egui, no USB,
//! and no sockets.

use std::net::TcpListener;
use std::path::Path;

use nlserver::{cert::CaBundle, device, DEFAULT_WS_PORT, DISCOVERY_PORT, NL_ADDR_STR};

/// How the SpaceMouse itself looks from here, framed so the configurator never fights the
/// daemon for the USB handle. While `smnld serve` runs it already holds the device, so a
/// second `open()` from this process would fail and read as "absent" — a lie. We only probe
/// the device when the daemon is *not* running; otherwise the daemon's own presence is the
/// evidence the device is being driven.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceState {
    /// The daemon is stopped and we opened the device ourselves: definitely present.
    Connected,
    /// The daemon is running, so it holds the device; we take that as "present and driven"
    /// rather than probing and getting a spurious failure.
    Driven,
    /// The daemon is stopped and the device would not open: nothing plugged in.
    Absent,
}

/// A snapshot of whether the driver is up and Onshape can reach it. Cheap to compute, taken
/// on a timer by the app so the header stays live.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DriverStatus {
    /// Both service ports are bound — the daemon is serving.
    pub daemon_running: bool,
    /// The local CA the daemon presents to the browser exists on disk. Necessary for Onshape
    /// to connect; whether the browser *trusts* it is a separate thing this cannot see.
    pub certs_present: bool,
    /// What we can honestly say about the device — see [`DeviceState`].
    pub device: DeviceState,
}

/// How urgent a chip is, mapped to a colour by the app. Kept out of `app.rs` so the
/// severity of each state is decided (and tested) here, not tangled into rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// Working as it should.
    Good,
    /// Not broken, but not fully ready — worth noticing.
    Warn,
    /// Actively wrong: the thing the chip describes will not work.
    Bad,
}

/// One header chip: a short label and how alarming it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Chip {
    pub label: String,
    pub tone: Tone,
}

impl Chip {
    fn new(label: impl Into<String>, tone: Tone) -> Chip {
        Chip { label: label.into(), tone }
    }
}

impl DriverStatus {
    /// Onshape connects only when the daemon is serving *and* presents a CA the browser
    /// trusts. We can verify the daemon is up and the CA exists; browser trust is out of
    /// reach from here, so this is "the parts we can see are ready", not a guarantee.
    pub fn onshape_ready(&self) -> bool {
        self.daemon_running && self.certs_present
    }

    /// The driver chip: the headline "is it on at all".
    pub fn driver_chip(&self) -> Chip {
        if self.daemon_running {
            Chip::new("Driver running", Tone::Good)
        } else {
            Chip::new("Driver stopped", Tone::Bad)
        }
    }

    /// The device chip. "Absent" is only a warning, not an error: you can bind keys and set
    /// up everything else with nothing plugged in, which is a legitimate thing to do.
    pub fn device_chip(&self) -> Chip {
        match self.device {
            DeviceState::Connected => Chip::new("Device connected", Tone::Good),
            DeviceState::Driven => Chip::new("Device active", Tone::Good),
            DeviceState::Absent => Chip::new("No device", Tone::Warn),
        }
    }

    /// The Onshape chip: the thing the user actually cares about — will the puck drive
    /// Onshape right now. Distinguishes the two ways it can be not-ready so the fix is clear.
    pub fn onshape_chip(&self) -> Chip {
        if self.onshape_ready() {
            Chip::new("Onshape ready", Tone::Good)
        } else if !self.daemon_running {
            Chip::new("Onshape: driver down", Tone::Warn)
        } else {
            // Running but no local CA — Onshape's browser will refuse the connection.
            Chip::new("Onshape: run smnld setup", Tone::Bad)
        }
    }

    /// The three chips, in the order the header shows them.
    pub fn chips(&self) -> [Chip; 3] {
        [self.driver_chip(), self.device_chip(), self.onshape_chip()]
    }
}

/// True if `port` on the driver's loopback address cannot be bound — i.e. something (the
/// daemon) already holds it. Mirrors exactly what `smnld status` checks, so the two agree.
fn port_in_use(port: u16) -> bool {
    TcpListener::bind((NL_ADDR_STR, port)).is_err()
}

/// Take a fresh snapshot. `data_dir` is `smnld`'s data directory (where the CA lives); pass
/// [`nlserver::cert::data_dir`]'s result in normal use.
pub fn probe(data_dir: &Path) -> DriverStatus {
    let daemon_running = port_in_use(DISCOVERY_PORT) && port_in_use(DEFAULT_WS_PORT);
    let certs_present = CaBundle::exists_in(data_dir);
    let device = if daemon_running {
        DeviceState::Driven
    } else if device::HidSource::open().is_ok() {
        DeviceState::Connected
    } else {
        DeviceState::Absent
    };
    DriverStatus { daemon_running, certs_present, device }
}

/// Turn the driver on, for the header's button. Prefers the installed per-user systemd
/// service so it keeps the unit's `Restart=always` recovery; falls back to spawning the
/// binary directly where systemd is not managing it. Returns a one-line result for the
/// status area — never blocks on the daemon's lifetime (systemd returns once the service's
/// `ExecStart` has forked, and the direct spawn returns immediately).
pub fn start_driver() -> String {
    let via_systemd = std::process::Command::new("systemctl")
        .args(["--user", "start", "smnld.service"])
        .status();
    if let Ok(status) = via_systemd {
        if status.success() {
            return "Starting the driver…".to_string();
        }
    }
    // No systemd, or the unit isn't installed: run the binary we shipped alongside this one.
    match std::process::Command::new("smnld").arg("serve").spawn() {
        Ok(_) => "Starting the driver (smnld serve)…".to_string(),
        Err(e) => format!("Couldn't start the driver automatically: {e} — run `smnld serve`."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn status(daemon_running: bool, certs_present: bool, device: DeviceState) -> DriverStatus {
        DriverStatus { daemon_running, certs_present, device }
    }

    #[test]
    fn onshape_is_ready_only_when_serving_and_certs_exist() {
        assert!(status(true, true, DeviceState::Driven).onshape_ready());
        assert!(!status(false, true, DeviceState::Connected).onshape_ready());
        assert!(!status(true, false, DeviceState::Driven).onshape_ready());
        assert!(!status(false, false, DeviceState::Absent).onshape_ready());
    }

    #[test]
    fn the_driver_chip_is_bad_when_stopped_good_when_running() {
        assert_eq!(status(true, true, DeviceState::Driven).driver_chip().tone, Tone::Good);
        assert_eq!(status(false, true, DeviceState::Absent).driver_chip().tone, Tone::Bad);
    }

    #[test]
    fn a_missing_device_is_a_warning_not_an_error() {
        // Binding keys with nothing plugged in is legitimate, so "No device" must not read
        // as broken.
        assert_eq!(status(false, true, DeviceState::Absent).device_chip().tone, Tone::Warn);
        assert_eq!(status(true, true, DeviceState::Driven).device_chip().tone, Tone::Good);
        assert_eq!(status(false, true, DeviceState::Connected).device_chip().tone, Tone::Good);
    }

    #[test]
    fn the_onshape_chip_names_the_actual_blocker() {
        // Driver down: a warning that points at the driver, not at Onshape.
        let down = status(false, true, DeviceState::Absent).onshape_chip();
        assert_eq!(down.tone, Tone::Warn);
        assert!(down.label.contains("driver"), "should point at the driver: {}", down.label);

        // Running but no CA: the browser will actively refuse — that's an error, and the fix
        // (smnld setup) is named.
        let no_ca = status(true, false, DeviceState::Driven).onshape_chip();
        assert_eq!(no_ca.tone, Tone::Bad);
        assert!(no_ca.label.contains("setup"), "should name the fix: {}", no_ca.label);

        // All good.
        assert_eq!(status(true, true, DeviceState::Driven).onshape_chip().tone, Tone::Good);
    }

    #[test]
    fn chips_are_ordered_driver_device_onshape() {
        let s = status(true, true, DeviceState::Driven);
        let chips = s.chips();
        assert_eq!(chips[0], s.driver_chip());
        assert_eq!(chips[1], s.device_chip());
        assert_eq!(chips[2], s.onshape_chip());
    }
}
