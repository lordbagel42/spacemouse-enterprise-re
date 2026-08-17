//! Command-line access to the SpaceMouse Enterprise.

use std::io::{Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;
use std::time::Duration;

use clap::{Parser, Subcommand};
use spacemouse::config::Config;
use spacemouse::display::{Display, Framebuffer, Transport, UsbTransport, PANEL_H, PANEL_W};
use spacemouse::hid::HidRawDevice;
use spacemouse::input::{Event, EventStream};

#[derive(Parser)]
#[command(name = "smctl", about = "Drive the 3Dconnexion SpaceMouse Enterprise")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Fill the panel with a solid colour, as r,g,b
    Fill { rgb: String },
    /// Stream raw 640x150 RGB24 frames from stdin until EOF
    Stream {
        #[arg(long, default_value_t = 48)]
        kbps: u32,
    },
    /// USB-reset the device, recovering a desynced panel
    Reset,
    /// LCD brightness, 0..=100
    Brightness { level: u8 },
    /// Status LED mask, 0..=3
    Led { mask: u8 },
    /// Apply the vendor base configuration sequence
    Init,
    /// Identity and live sensor reports
    Info,
    /// Decode motion, buttons and scan codes until interrupted
    Monitor,
}

fn parse_rgb(s: &str) -> Result<(u8, u8, u8), String> {
    let p: Vec<&str> = s.split(',').collect();
    if p.len() != 3 {
        return Err("expected r,g,b".into());
    }
    let v: Result<Vec<u8>, _> = p.iter().map(|c| c.trim().parse::<u8>()).collect();
    let v = v.map_err(|e| e.to_string())?;
    Ok((v[0], v[1], v[2]))
}

/// Flipped by the `SIGINT`/`SIGTERM` handler installed for `stream`. Checked only
/// between whole frames — never inside `Display::send` — so the handler itself
/// never aborts a transfer in flight: it just asks the run loop to stop once the
/// frame currently in progress has gone out whole.
static SHUTDOWN: AtomicBool = AtomicBool::new(false);

extern "C" fn request_shutdown(_signum: libc::c_int) {
    SHUTDOWN.store(true, Ordering::SeqCst);
}

/// Replace the default disposition — immediate termination, possibly mid-write —
/// with one that only raises a flag. `stream` polls [`shutting_down`] between
/// frames instead of being torn down by the signal itself.
fn install_shutdown_handler() {
    unsafe {
        libc::signal(libc::SIGINT, request_shutdown as libc::sighandler_t);
        libc::signal(libc::SIGTERM, request_shutdown as libc::sighandler_t);
    }
}

fn shutting_down() -> bool {
    SHUTDOWN.load(Ordering::SeqCst)
}

const RECONNECT_INTERVAL: Duration = Duration::from_millis(300);

/// Outcome of trying to recover a `Display` after a failed `send()`.
enum Recovery {
    /// `Display::reset()` succeeded: same handle, poison cleared, `d` is ready
    /// to keep sending unchanged.
    Recovered,
    /// `reset()` itself failed. This is the genuinely-vanished-device case —
    /// `libusb`'s port reset has nothing to act on — and the caller must fall
    /// back to a full reopen.
    NeedsReopen,
}

/// Try the cheap, in-place recovery first. A failed `send()` most often means a
/// bulk stall or timeout with the device still physically present and the
/// interface still claimed by this same handle — exactly the case
/// `Display::reset()` exists for: it re-enumerates through the SAME handle and
/// clears the poison flag, so attempt that before ever considering a teardown.
fn attempt_recovery<T: Transport>(d: &mut Display<T>) -> Recovery {
    match d.reset() {
        Ok(()) => Recovery::Recovered,
        Err(_) => Recovery::NeedsReopen,
    }
}

/// Block until the display reappears after a replug, then hand back a fresh,
/// identically-configured `Display`.
///
/// Only called once [`attempt_recovery`] has already reported `NeedsReopen` —
/// i.e. re-enumeration through the existing handle failed, so the device is
/// most likely actually gone and there is nothing left for `Display::reset()`
/// to act on. Rescans by VID/PID exactly as `EventStream::reconnect` does on
/// the hidraw side.
///
/// Callers MUST drop the old `Display` (and the `UsbTransport`/`DeviceHandle`
/// it owns) before calling this. `rusb` only releases an interface claim when
/// the handle is dropped, so opening a replacement while the old one is still
/// alive would fail every attempt with `EBUSY` — forever, since nothing here
/// would ever free it.
fn reconnect_display(kbps: u32) -> Option<Display<UsbTransport>> {
    let mut attempts: u32 = 0;
    loop {
        if let Ok(t) = UsbTransport::open() {
            let mut d = Display::new(t);
            d.set_rate_limit(if kbps == 0 { None } else { Some(kbps * 1024) });
            return Some(d);
        }
        if shutting_down() {
            return None;
        }
        attempts += 1;
        if attempts % 10 == 0 {
            eprintln!("still waiting for the display to reappear ({attempts} attempts so far)");
        }
        thread::sleep(RECONNECT_INTERVAL);
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Fill { rgb } => {
            let (r, g, b) = parse_rgb(&rgb)?;
            let mut fb = Framebuffer::new();
            for y in 0..PANEL_H as u16 {
                for x in 0..PANEL_W as u16 {
                    fb.put_px(x, y, r, g, b);
                }
            }
            Display::new(UsbTransport::open()?).send(&fb)?;
        }
        Cmd::Stream { kbps } => {
            install_shutdown_handler();
            let mut d = Display::new(UsbTransport::open()?);
            d.set_rate_limit(if kbps == 0 { None } else { Some(kbps * 1024) });
            let mut fb = Framebuffer::new();
            let mut rgb = vec![0u8; PANEL_W * PANEL_H * 3];
            let mut stdin = std::io::stdin().lock();
            // Never abandon a frame part-way: each iteration reads a whole frame and
            // sends it whole, so an EOF between frames is always a clean stop.
            while !shutting_down() && stdin.read_exact(&mut rgb).is_ok() {
                fb.from_rgb24(&rgb)?;
                if let Err(send_err) = d.send(&fb) {
                    eprintln!("send failed ({send_err}); attempting in-place recovery");
                    match attempt_recovery(&mut d) {
                        Recovery::Recovered => eprintln!("recovered in place"),
                        Recovery::NeedsReopen => {
                            eprintln!(
                                "in-place reset failed; device may be unplugged — waiting for it to reappear"
                            );
                            // The old handle still holds the USB interface claim
                            // until dropped. Opening a replacement while it is
                            // still alive would fail every attempt with EBUSY,
                            // forever, so drop it first.
                            drop(d);
                            match reconnect_display(kbps) {
                                Some(reconnected) => {
                                    d = reconnected;
                                    eprintln!("reconnected");
                                }
                                None => break,
                            }
                        }
                    }
                }
            }
        }
        Cmd::Reset => {
            UsbTransport::open()?.reset()?;
            println!("reset");
        }
        Cmd::Brightness { level } => {
            Config::new(HidRawDevice::open()?).set_brightness(level)?;
        }
        Cmd::Led { mask } => {
            Config::new(HidRawDevice::open()?).set_led(mask)?;
        }
        Cmd::Init => {
            Config::new(HidRawDevice::open()?).apply_base_configuration()?;
            println!("base configuration applied");
        }
        Cmd::Info => {
            let dev = HidRawDevice::open()?;
            println!("node     {}", dev.path());
            let mut c = Config::new(dev);
            println!("identity {:02x?}", c.identity()?);
            let (a, b) = c.raw_sensors()?;
            println!("sensor A {a:02x?}\nsensor B {b:02x?}");
        }
        Cmd::Monitor => {
            let mut s = EventStream::<HidRawDevice>::open()?;
            println!("monitoring {}", s.path());
            let mut out = std::io::stdout().lock();
            loop {
                match s.next_events() {
                    Ok(events) => {
                        for e in events {
                            match e {
                                Event::Motion {
                                    x,
                                    y,
                                    z,
                                    rx,
                                    ry,
                                    rz,
                                } => writeln!(
                                    out,
                                    "motion  X{x:+5} Y{y:+5} Z{z:+5}  Rx{rx:+5} Ry{ry:+5} Rz{rz:+5}"
                                )?,
                                Event::Button {
                                    usage,
                                    v3dk,
                                    name,
                                    pressed,
                                } => writeln!(
                                    out,
                                    "button  {:<10} usage {usage:2}  V3DK {v3dk:2}  {}",
                                    name.unwrap_or("?"),
                                    if pressed { "DOWN" } else { "up" }
                                )?,
                                Event::ScanCode { code, extended } => writeln!(
                                    out,
                                    "scan    {code}{}",
                                    if extended { "  EXTENDED" } else { "" }
                                )?,
                                // Event is #[non_exhaustive], and this binary is a
                                // separate crate from the one that defines it, so the
                                // compiler requires this arm even though every variant
                                // that exists today is matched above.
                                other => writeln!(out, "{other:?}")?,
                            }
                        }
                        out.flush()?;
                    }
                    Err(_) => {
                        eprintln!("device gone — waiting");
                        s.reconnect()?;
                        eprintln!("reconnected on {}", s.path());
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use spacemouse::error::{Error, Result as SmResult};

    /// A `Transport` whose `reset()` outcome is fixed at construction, so tests
    /// can exercise `attempt_recovery`'s decision without any real hardware or
    /// USB state. `write_all` is unused by these tests but must exist to
    /// satisfy the trait.
    struct ResetControlled {
        reset_ok: bool,
    }

    impl Transport for ResetControlled {
        fn write_all(&mut self, _buf: &[u8]) -> SmResult<()> {
            Ok(())
        }

        fn reset(&mut self) -> SmResult<()> {
            if self.reset_ok {
                Ok(())
            } else {
                Err(Error::Usb("simulated reset failure".into()))
            }
        }
    }

    // These cover the ordering the Critical fix relies on: `attempt_recovery`
    // must try `Display::reset()` — the cheap, same-handle path — and only
    // report `NeedsReopen` (the caller's cue to drop the old handle and fall
    // back to `reconnect_display`) when that reset itself fails. What this
    // does NOT cover: that `main`'s `Stream` arm actually drops `d` before
    // calling `UsbTransport::open()` again in the fallback branch. That is a
    // property of `main`'s control flow around a real, VID/PID-scanned USB
    // device, which has no trait seam to substitute a fake through — verified
    // instead by reading the code (see the fix report).
    #[test]
    fn recovery_succeeds_in_place_when_reset_succeeds() {
        let mut d = Display::new(ResetControlled { reset_ok: true });
        assert!(matches!(attempt_recovery(&mut d), Recovery::Recovered));
    }

    #[test]
    fn recovery_falls_back_to_reopen_only_when_reset_fails() {
        let mut d = Display::new(ResetControlled { reset_ok: false });
        assert!(matches!(attempt_recovery(&mut d), Recovery::NeedsReopen));
    }
}
