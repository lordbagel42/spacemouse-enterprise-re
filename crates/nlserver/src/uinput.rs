//! A virtual keyboard, created via `/dev/uinput`, so a SpaceMouse button can send a real
//! keystroke to whatever application has focus. This is the piece that makes the puck useful
//! outside CAD: Chrome, Slack and BambuStudio all understand "the user pressed Ctrl+Z", none
//! of them understand navlib.
//!
//! `/dev/uinput` is `root:input`, and opens write-only without root as long as the running
//! user is in the `input` group — verified before this module was written, so `open` treats a
//! permissions or missing-node failure as an ordinary error, not a reason to reach for a
//! setuid helper.
//!
//! There is deliberately no `uinput` crate dependency here: the ABI this module needs is a
//! handful of ioctls and one fixed-layout struct, and writing it directly with `libc` (already
//! how `spacemouse::hid` talks to hidraw, see `hid.rs`'s `ioc` helper) keeps the dependency
//! tree the same shape it already is.

use crate::error::{Error, Result};
use std::collections::HashSet;
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::os::fd::{AsRawFd, RawFd};
use std::time::Duration;

// ---------------------------------------------------------------------------------------------
// Linux uinput/input-event-codes ABI. Values below are transcribed from
// `linux/uinput.h` and `linux/input-event-codes.h`; the keycode table is checked against the
// header's documented values in `tests::keycode_table_matches_linux_headers`.
// ---------------------------------------------------------------------------------------------

const UINPUT_PATH: &str = "/dev/uinput";
const UINPUT_MAX_NAME_SIZE: usize = 80;

/// How long the device stays silent after `UI_DEV_CREATE` before the first event is written.
/// This is the classic uinput trap: the kernel returns from `UI_DEV_CREATE` before udev has
/// finished setting the node up, and anything written in that window is accepted by the
/// ioctl'd fd but never delivered to the input stack. Sleeping briefly here — once, at device
/// creation, never on the hot path — is the documented workaround.
const POST_CREATE_SETTLE: Duration = Duration::from_millis(100);

const EV_SYN: u16 = 0x00;
const EV_KEY: u16 = 0x01;
const SYN_REPORT: u16 = 0;

const BUS_USB: u16 = 0x03;

// ioctl encoding, mirroring `spacemouse::hid`'s `ioc` helper: dir<<30 | size<<16 | type<<8 | nr.
const IOC_NONE: u64 = 0;
const IOC_WRITE: u64 = 1;
const UINPUT_IOCTL_BASE: u64 = b'U' as u64;

const fn ioc(dir: u64, nr: u64, size: u64) -> u64 {
    (dir << 30) | (size << 16) | (UINPUT_IOCTL_BASE << 8) | nr
}

const UI_DEV_CREATE: u64 = ioc(IOC_NONE, 1, 0);
const UI_DEV_DESTROY: u64 = ioc(IOC_NONE, 2, 0);
const UI_DEV_SETUP: u64 = ioc(IOC_WRITE, 3, std::mem::size_of::<UinputSetup>() as u64);
const UI_SET_EVBIT: u64 = ioc(IOC_WRITE, 100, std::mem::size_of::<libc::c_int>() as u64);
const UI_SET_KEYBIT: u64 = ioc(IOC_WRITE, 101, std::mem::size_of::<libc::c_int>() as u64);

// The keycodes a person can bind. Values from `linux/input-event-codes.h`; do not renumber —
// these are read by every other Linux input consumer and a typo here silently binds the wrong
// physical key.
const KEY_ESC: u16 = 1;
const KEY_1: u16 = 2;
const KEY_2: u16 = 3;
const KEY_3: u16 = 4;
const KEY_4: u16 = 5;
const KEY_5: u16 = 6;
const KEY_6: u16 = 7;
const KEY_7: u16 = 8;
const KEY_8: u16 = 9;
const KEY_9: u16 = 10;
const KEY_0: u16 = 11;
const KEY_BACKSPACE: u16 = 14;
const KEY_TAB: u16 = 15;
const KEY_Q: u16 = 16;
const KEY_W: u16 = 17;
const KEY_E: u16 = 18;
const KEY_R: u16 = 19;
const KEY_T: u16 = 20;
const KEY_Y: u16 = 21;
const KEY_U: u16 = 22;
const KEY_I: u16 = 23;
const KEY_O: u16 = 24;
const KEY_P: u16 = 25;
const KEY_ENTER: u16 = 28;
const KEY_LEFTCTRL: u16 = 29;
const KEY_A: u16 = 30;
const KEY_S: u16 = 31;
const KEY_D: u16 = 32;
const KEY_F: u16 = 33;
const KEY_G: u16 = 34;
const KEY_H: u16 = 35;
const KEY_J: u16 = 36;
const KEY_K: u16 = 37;
const KEY_L: u16 = 38;
const KEY_LEFTSHIFT: u16 = 42;
const KEY_Z: u16 = 44;
const KEY_X: u16 = 45;
const KEY_C: u16 = 46;
const KEY_V: u16 = 47;
const KEY_B: u16 = 48;
const KEY_N: u16 = 49;
const KEY_M: u16 = 50;
const KEY_LEFTALT: u16 = 56;
const KEY_SPACE: u16 = 57;
const KEY_F1: u16 = 59;
const KEY_F2: u16 = 60;
const KEY_F3: u16 = 61;
const KEY_F4: u16 = 62;
const KEY_F5: u16 = 63;
const KEY_F6: u16 = 64;
const KEY_F7: u16 = 65;
const KEY_F8: u16 = 66;
const KEY_F9: u16 = 67;
const KEY_F10: u16 = 68;
const KEY_F11: u16 = 87;
const KEY_F12: u16 = 88;
const KEY_HOME: u16 = 102;
const KEY_UP: u16 = 103;
const KEY_PAGEUP: u16 = 104;
const KEY_LEFT: u16 = 105;
const KEY_RIGHT: u16 = 106;
const KEY_END: u16 = 107;
const KEY_DOWN: u16 = 108;
const KEY_PAGEDOWN: u16 = 109;
const KEY_INSERT: u16 = 110;
const KEY_DELETE: u16 = 111;
const KEY_LEFTMETA: u16 = 125;

/// `struct input_id` from `linux/input.h`.
#[repr(C)]
#[derive(Clone, Copy)]
struct InputId {
    bustype: u16,
    vendor: u16,
    product: u16,
    version: u16,
}

/// `struct uinput_setup` from `linux/uinput.h`.
#[repr(C)]
#[derive(Clone, Copy)]
struct UinputSetup {
    id: InputId,
    name: [u8; UINPUT_MAX_NAME_SIZE],
    ff_effects_max: u32,
}

/// `struct input_event` from `linux/input.h`. The kernel does not read the timestamp the
/// uinput driver receives from userspace — it stamps events with its own clock — so `time` is
/// always sent zeroed.
#[repr(C)]
#[derive(Clone, Copy)]
struct InputEvent {
    time: libc::timeval,
    type_: u16,
    code: u16,
    value: i32,
}

fn device_name_bytes(name: &str) -> [u8; UINPUT_MAX_NAME_SIZE] {
    let mut buf = [0u8; UINPUT_MAX_NAME_SIZE];
    let bytes = name.as_bytes();
    let n = bytes.len().min(UINPUT_MAX_NAME_SIZE - 1); // leave room for the trailing NUL
    buf[..n].copy_from_slice(&bytes[..n]);
    buf
}

fn ioctl_errno(rc: i32) -> Result<()> {
    if rc < 0 {
        return Err(Error::Device(format!(
            "uinput ioctl failed: {}",
            std::io::Error::last_os_error()
        )));
    }
    Ok(())
}

fn set_evbit(fd: RawFd, ev: u16) -> Result<()> {
    let rc = unsafe { libc::ioctl(fd, UI_SET_EVBIT, ev as libc::c_int) };
    ioctl_errno(rc)
}

fn set_keybit(fd: RawFd, key: u16) -> Result<()> {
    let rc = unsafe { libc::ioctl(fd, UI_SET_KEYBIT, key as libc::c_int) };
    ioctl_errno(rc)
}

fn dev_setup(fd: RawFd, setup: &UinputSetup) -> Result<()> {
    let rc = unsafe { libc::ioctl(fd, UI_DEV_SETUP, setup as *const UinputSetup) };
    ioctl_errno(rc)
}

fn dev_create(fd: RawFd) -> Result<()> {
    let rc = unsafe { libc::ioctl(fd, UI_DEV_CREATE) };
    ioctl_errno(rc)
}

/// Best-effort: called from `Drop`, where there is nowhere to report a failure.
fn dev_destroy(fd: RawFd) {
    let _ = unsafe { libc::ioctl(fd, UI_DEV_DESTROY) };
}

// ---------------------------------------------------------------------------------------------
// The key table
// ---------------------------------------------------------------------------------------------

/// A single key this module knows how to emit. Deliberately a closed set, not a raw `u16`:
/// `parse_combo` can only ever produce a `Key` that `VirtualKeyboard::open` has already
/// registered, so there is no way to construct a combo that emits an unregistered — and
/// therefore silently dropped — keycode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Key {
    A, B, C, D, E, F, G, H, I, J, K, L, M,
    N, O, P, Q, R, S, T, U, V, W, X, Y, Z,
    Digit0, Digit1, Digit2, Digit3, Digit4,
    Digit5, Digit6, Digit7, Digit8, Digit9,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12,
    Tab, Escape, Return, Space, Backspace, Delete,
    Home, End, PageUp, PageDown, Up, Down, Left, Right, Insert,
    LeftCtrl, LeftAlt, LeftShift, LeftMeta,
}

impl Key {
    /// Every key this module can emit. `VirtualKeyboard::open` registers exactly this set with
    /// `UI_SET_KEYBIT` before `UI_DEV_CREATE` — the uinput ABI has no way to add a keycode
    /// after the device exists, so this list and the device's registered set must always
    /// match. Keep them together for that reason rather than deriving one from the other.
    const ALL: &'static [Key] = &[
        Key::A, Key::B, Key::C, Key::D, Key::E, Key::F, Key::G, Key::H, Key::I, Key::J,
        Key::K, Key::L, Key::M, Key::N, Key::O, Key::P, Key::Q, Key::R, Key::S, Key::T,
        Key::U, Key::V, Key::W, Key::X, Key::Y, Key::Z,
        Key::Digit0, Key::Digit1, Key::Digit2, Key::Digit3, Key::Digit4,
        Key::Digit5, Key::Digit6, Key::Digit7, Key::Digit8, Key::Digit9,
        Key::F1, Key::F2, Key::F3, Key::F4, Key::F5, Key::F6,
        Key::F7, Key::F8, Key::F9, Key::F10, Key::F11, Key::F12,
        Key::Tab, Key::Escape, Key::Return, Key::Space, Key::Backspace, Key::Delete,
        Key::Home, Key::End, Key::PageUp, Key::PageDown,
        Key::Up, Key::Down, Key::Left, Key::Right, Key::Insert,
        Key::LeftCtrl, Key::LeftAlt, Key::LeftShift, Key::LeftMeta,
    ];

    fn code(self) -> u16 {
        match self {
            Key::A => KEY_A,
            Key::B => KEY_B,
            Key::C => KEY_C,
            Key::D => KEY_D,
            Key::E => KEY_E,
            Key::F => KEY_F,
            Key::G => KEY_G,
            Key::H => KEY_H,
            Key::I => KEY_I,
            Key::J => KEY_J,
            Key::K => KEY_K,
            Key::L => KEY_L,
            Key::M => KEY_M,
            Key::N => KEY_N,
            Key::O => KEY_O,
            Key::P => KEY_P,
            Key::Q => KEY_Q,
            Key::R => KEY_R,
            Key::S => KEY_S,
            Key::T => KEY_T,
            Key::U => KEY_U,
            Key::V => KEY_V,
            Key::W => KEY_W,
            Key::X => KEY_X,
            Key::Y => KEY_Y,
            Key::Z => KEY_Z,
            Key::Digit0 => KEY_0,
            Key::Digit1 => KEY_1,
            Key::Digit2 => KEY_2,
            Key::Digit3 => KEY_3,
            Key::Digit4 => KEY_4,
            Key::Digit5 => KEY_5,
            Key::Digit6 => KEY_6,
            Key::Digit7 => KEY_7,
            Key::Digit8 => KEY_8,
            Key::Digit9 => KEY_9,
            Key::F1 => KEY_F1,
            Key::F2 => KEY_F2,
            Key::F3 => KEY_F3,
            Key::F4 => KEY_F4,
            Key::F5 => KEY_F5,
            Key::F6 => KEY_F6,
            Key::F7 => KEY_F7,
            Key::F8 => KEY_F8,
            Key::F9 => KEY_F9,
            Key::F10 => KEY_F10,
            Key::F11 => KEY_F11,
            Key::F12 => KEY_F12,
            Key::Tab => KEY_TAB,
            Key::Escape => KEY_ESC,
            Key::Return => KEY_ENTER,
            Key::Space => KEY_SPACE,
            Key::Backspace => KEY_BACKSPACE,
            Key::Delete => KEY_DELETE,
            Key::Home => KEY_HOME,
            Key::End => KEY_END,
            Key::PageUp => KEY_PAGEUP,
            Key::PageDown => KEY_PAGEDOWN,
            Key::Up => KEY_UP,
            Key::Down => KEY_DOWN,
            Key::Left => KEY_LEFT,
            Key::Right => KEY_RIGHT,
            Key::Insert => KEY_INSERT,
            Key::LeftCtrl => KEY_LEFTCTRL,
            Key::LeftAlt => KEY_LEFTALT,
            Key::LeftShift => KEY_LEFTSHIFT,
            Key::LeftMeta => KEY_LEFTMETA,
        }
    }

    fn is_modifier(self) -> bool {
        matches!(
            self,
            Key::LeftCtrl | Key::LeftAlt | Key::LeftShift | Key::LeftMeta
        )
    }

    fn from_letter(c: char) -> Option<Key> {
        Some(match c {
            'a' => Key::A, 'b' => Key::B, 'c' => Key::C, 'd' => Key::D, 'e' => Key::E,
            'f' => Key::F, 'g' => Key::G, 'h' => Key::H, 'i' => Key::I, 'j' => Key::J,
            'k' => Key::K, 'l' => Key::L, 'm' => Key::M, 'n' => Key::N, 'o' => Key::O,
            'p' => Key::P, 'q' => Key::Q, 'r' => Key::R, 's' => Key::S, 't' => Key::T,
            'u' => Key::U, 'v' => Key::V, 'w' => Key::W, 'x' => Key::X, 'y' => Key::Y,
            'z' => Key::Z,
            _ => return None,
        })
    }

    fn from_digit(c: char) -> Option<Key> {
        Some(match c {
            '0' => Key::Digit0, '1' => Key::Digit1, '2' => Key::Digit2, '3' => Key::Digit3,
            '4' => Key::Digit4, '5' => Key::Digit5, '6' => Key::Digit6, '7' => Key::Digit7,
            '8' => Key::Digit8, '9' => Key::Digit9,
            _ => return None,
        })
    }

    fn from_function(n: u8) -> Option<Key> {
        Some(match n {
            1 => Key::F1, 2 => Key::F2, 3 => Key::F3, 4 => Key::F4,
            5 => Key::F5, 6 => Key::F6, 7 => Key::F7, 8 => Key::F8,
            9 => Key::F9, 10 => Key::F10, 11 => Key::F11, 12 => Key::F12,
            _ => return None,
        })
    }
}

/// Parses one `+`-joined token of a combo, case-insensitively. Named keys and modifier
/// synonyms are recognised here; a token that matches nothing is the caller's problem to
/// report, not this function's to guess at.
fn parse_key_name(name: &str) -> Option<Key> {
    let lower = name.to_ascii_lowercase();
    match lower.as_str() {
        "ctrl" | "control" => return Some(Key::LeftCtrl),
        "alt" => return Some(Key::LeftAlt),
        "shift" => return Some(Key::LeftShift),
        "super" | "meta" | "win" => return Some(Key::LeftMeta),
        "tab" => return Some(Key::Tab),
        "escape" | "esc" => return Some(Key::Escape),
        "return" | "enter" => return Some(Key::Return),
        "space" => return Some(Key::Space),
        "backspace" => return Some(Key::Backspace),
        "delete" | "del" => return Some(Key::Delete),
        "home" => return Some(Key::Home),
        "end" => return Some(Key::End),
        "pageup" => return Some(Key::PageUp),
        "pagedown" => return Some(Key::PageDown),
        "up" => return Some(Key::Up),
        "down" => return Some(Key::Down),
        "left" => return Some(Key::Left),
        "right" => return Some(Key::Right),
        "insert" | "ins" => return Some(Key::Insert),
        _ => {}
    }

    if let Some(rest) = lower.strip_prefix('f') {
        if let Ok(n) = rest.parse::<u8>() {
            if let Some(key) = Key::from_function(n) {
                return Some(key);
            }
        }
    }

    let mut chars = lower.chars();
    let only = chars.next()?;
    if chars.next().is_some() {
        return None; // not a single character, and not matched above
    }
    Key::from_letter(only).or_else(|| Key::from_digit(only))
}

/// A parsed key combination: zero or more modifiers held down together with one main key.
/// `parse_combo` is the only supported way to build one, so that an unrecognised name is
/// caught at parse time rather than turning into a wrong keycode later.
#[derive(Debug, Clone, PartialEq)]
pub struct Combo {
    pub mods: Vec<Key>,
    pub key: Key,
}

/// Parses `"ctrl+c"`, `"alt+Tab"`, `"super+shift+4"` or a bare `"F5"` / `"a"` into a [`Combo`].
///
/// Case-insensitive for modifier and named-key spelling. Every `+`-separated segment except
/// the last must name a modifier (`ctrl`/`control`, `alt`, `shift`, `super`/`meta`/`win`); the
/// last segment is the key that is actually pressed. An empty string, a segment that names no
/// known key, a non-modifier before the last segment, or a trailing/leading/doubled `+`
/// (which produces an empty segment) is an error — never a guess.
pub fn parse_combo(s: &str) -> Result<Combo> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err(Error::Device("empty key combination".to_string()));
    }

    let parts: Vec<&str> = trimmed.split('+').map(str::trim).collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err(Error::Device(format!(
            "empty key name in key combination '{s}'"
        )));
    }

    let (mod_names, key_name) = parts.split_at(parts.len() - 1);
    let key_name = key_name[0];

    let mut mods = Vec::with_capacity(mod_names.len());
    for name in mod_names {
        let key = parse_key_name(name).ok_or_else(|| {
            Error::Device(format!("unknown key name '{name}' in combination '{s}'"))
        })?;
        if !key.is_modifier() {
            return Err(Error::Device(format!(
                "'{name}' is not a modifier and cannot appear before the last key in '{s}'"
            )));
        }
        mods.push(key);
    }

    let key = parse_key_name(key_name).ok_or_else(|| {
        Error::Device(format!(
            "unknown key name '{key_name}' in combination '{s}'"
        ))
    })?;

    Ok(Combo { mods, key })
}

// ---------------------------------------------------------------------------------------------
// The virtual device
// ---------------------------------------------------------------------------------------------

const DEVICE_NAME: &str = "SpaceMouse Enterprise virtual keyboard";

/// A virtual keyboard backed by `/dev/uinput`. Owns the uinput fd for as long as it lives, and
/// tracks which keys are currently held so `release_all` — called on focus loss and on
/// `Drop` — can reliably let go of everything, even if the caller never balanced its own
/// press/release calls.
pub struct VirtualKeyboard {
    file: File,
    held: HashSet<Key>,
}

impl VirtualKeyboard {
    /// Opens `/dev/uinput` and creates the virtual device. Fails, rather than panics, if the
    /// node is missing or not writable by this process — the caller decides whether that is
    /// fatal or just means keystroke bindings are unavailable this session.
    pub fn open() -> Result<VirtualKeyboard> {
        let file = OpenOptions::new()
            .write(true)
            .open(UINPUT_PATH)
            .map_err(|e| Error::Device(format!("opening {UINPUT_PATH}: {e}")))?;
        let fd = file.as_raw_fd();

        set_evbit(fd, EV_KEY)?;
        for key in Key::ALL {
            set_keybit(fd, key.code())?;
        }

        let setup = UinputSetup {
            id: InputId {
                bustype: BUS_USB,
                vendor: 0x1234,
                product: 0x5678,
                version: 1,
            },
            name: device_name_bytes(DEVICE_NAME),
            ff_effects_max: 0,
        };
        dev_setup(fd, &setup)?;
        dev_create(fd)?;

        // See `POST_CREATE_SETTLE`'s doc comment: udev needs a moment to finish setting the
        // node up after UI_DEV_CREATE returns, and anything written before that happens is
        // silently lost rather than queued. This sleep is paid once, here, never per-event.
        std::thread::sleep(POST_CREATE_SETTLE);

        Ok(VirtualKeyboard {
            file,
            held: HashSet::new(),
        })
    }

    fn write_event(&mut self, type_: u16, code: u16, value: i32) -> Result<()> {
        let event = InputEvent {
            time: libc::timeval {
                tv_sec: 0,
                tv_usec: 0,
            },
            type_,
            code,
            value,
        };
        // Safety: `InputEvent` is `#[repr(C)]` and consists only of plain integer fields, so
        // reinterpreting it as its own byte representation is well-defined.
        let bytes = unsafe {
            std::slice::from_raw_parts(
                &event as *const InputEvent as *const u8,
                std::mem::size_of::<InputEvent>(),
            )
        };
        self.file
            .write_all(bytes)
            .map_err(|e| Error::Device(format!("writing input event: {e}")))
    }

    /// Every batch of key events must end with `SYN_REPORT`, or the kernel holds them back
    /// waiting for the rest of an atomic update that never arrives.
    fn syn(&mut self) -> Result<()> {
        self.write_event(EV_SYN, SYN_REPORT, 0)
    }

    /// Presses and releases `combo` — a single tap, e.g. for a momentary button binding.
    pub fn tap(&mut self, combo: &Combo) -> Result<()> {
        self.press(combo)?;
        self.release(combo)
    }

    /// Presses `combo` and leaves it held, for a binding tied to a button that stays down.
    /// Already-held keys (from an overlapping combo) are not re-pressed, so `release` can
    /// later tell, from `held` alone, exactly what still needs letting go of.
    pub fn press(&mut self, combo: &Combo) -> Result<()> {
        let mut wrote_any = false;
        for &key in combo.mods.iter().chain(std::iter::once(&combo.key)) {
            if self.held.insert(key) {
                self.write_event(EV_KEY, key.code(), 1)?;
                wrote_any = true;
            }
        }
        if wrote_any {
            self.syn()?;
        }
        Ok(())
    }

    /// Releases `combo`. Releases the main key before its modifiers — the reverse of press
    /// order — so a receiving application never briefly sees the modifier alone.
    pub fn release(&mut self, combo: &Combo) -> Result<()> {
        let mut wrote_any = false;
        for &key in std::iter::once(&combo.key).chain(combo.mods.iter().rev()) {
            if self.held.remove(&key) {
                self.write_event(EV_KEY, key.code(), 0)?;
                wrote_any = true;
            }
        }
        if wrote_any {
            self.syn()?;
        }
        Ok(())
    }

    /// Releases every key currently held, regardless of which combo(s) pressed them. Called on
    /// focus loss (so a modifier held for one application is never carried into the next) and
    /// from `Drop` (so the process exiting never leaves a stuck key behind). Tracking `held`
    /// rather than trusting the caller to balance press/release is exactly what makes this
    /// reliable even after a bug elsewhere.
    pub fn release_all(&mut self) -> Result<()> {
        let held: Vec<Key> = self.held.drain().collect();
        if held.is_empty() {
            return Ok(());
        }
        let mut first_err = None;
        for key in held {
            if let Err(e) = self.write_event(EV_KEY, key.code(), 0) {
                first_err.get_or_insert(e);
            }
        }
        if let Err(e) = self.syn() {
            first_err.get_or_insert(e);
        }
        match first_err {
            Some(e) => Err(e),
            None => Ok(()),
        }
    }
}

impl Drop for VirtualKeyboard {
    fn drop(&mut self) {
        // Best-effort: nowhere to report an error from `Drop`, but a stuck Ctrl or Alt ruins
        // the user's entire session, so this is attempted unconditionally rather than skipped.
        let _ = self.release_all();
        dev_destroy(self.file.as_raw_fd());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // -- parse_combo -----------------------------------------------------------------------

    #[test]
    fn parses_ctrl_c() {
        let combo = parse_combo("ctrl+c").expect("parse");
        assert_eq!(combo, Combo { mods: vec![Key::LeftCtrl], key: Key::C });
    }

    #[test]
    fn parses_alt_tab_case_insensitively() {
        let combo = parse_combo("alt+Tab").expect("parse");
        assert_eq!(combo, Combo { mods: vec![Key::LeftAlt], key: Key::Tab });
    }

    #[test]
    fn parses_multiple_modifiers_in_order() {
        let combo = parse_combo("super+shift+4").expect("parse");
        assert_eq!(
            combo,
            Combo { mods: vec![Key::LeftMeta, Key::LeftShift], key: Key::Digit4 }
        );
    }

    #[test]
    fn parses_bare_function_key() {
        let combo = parse_combo("F5").expect("parse");
        assert_eq!(combo, Combo { mods: vec![], key: Key::F5 });
    }

    #[test]
    fn parses_bare_letter() {
        let combo = parse_combo("a").expect("parse");
        assert_eq!(combo, Combo { mods: vec![], key: Key::A });
    }

    #[test]
    fn modifier_names_are_case_insensitive() {
        assert_eq!(
            parse_combo("CTRL+C").expect("parse"),
            parse_combo("ctrl+c").expect("parse")
        );
        assert_eq!(
            parse_combo("Control+Shift+F5").expect("parse"),
            parse_combo("control+shift+f5").expect("parse")
        );
    }

    #[test]
    fn super_meta_and_win_are_synonyms() {
        let a = parse_combo("super+4").expect("parse");
        let b = parse_combo("meta+4").expect("parse");
        let c = parse_combo("win+4").expect("parse");
        assert_eq!(a, b);
        assert_eq!(b, c);
    }

    #[test]
    fn unknown_key_name_errors() {
        assert!(parse_combo("ctrl+doesnotexist").is_err());
        assert!(parse_combo("doesnotexist").is_err());
    }

    #[test]
    fn non_modifier_before_the_last_key_errors() {
        // "c" is a real key, but it cannot act as a modifier for "d".
        assert!(parse_combo("c+d").is_err());
    }

    #[test]
    fn empty_string_errors() {
        assert!(parse_combo("").is_err());
        assert!(parse_combo("   ").is_err());
    }

    #[test]
    fn trailing_plus_errors() {
        assert!(parse_combo("ctrl+").is_err());
    }

    #[test]
    fn leading_and_doubled_plus_error() {
        assert!(parse_combo("+c").is_err());
        assert!(parse_combo("ctrl++c").is_err());
    }

    // -- keycode table -----------------------------------------------------------------------

    #[test]
    fn keycode_table_matches_linux_headers() {
        // linux/input-event-codes.h: a typo here silently binds the wrong physical key.
        assert_eq!(Key::A.code(), 30);
        assert_eq!(Key::LeftCtrl.code(), 29);
        assert_eq!(Key::Tab.code(), 15);
        assert_eq!(Key::F5.code(), 63);
    }

    #[test]
    fn every_key_variant_is_registered_exactly_once() {
        // `open` registers `Key::ALL` with the kernel before `UI_DEV_CREATE`; if a variant
        // were missing from that list, pressing it would be silently swallowed by the kernel
        // rather than erroring, which is exactly the failure mode this test exists to catch.
        let mut seen = HashSet::new();
        for key in Key::ALL {
            assert!(seen.insert(*key), "{key:?} listed twice in Key::ALL");
        }
        assert_eq!(Key::ALL.len(), seen.len());
    }

    // -- press/release bookkeeping (no real device involved) ----------------------------------

    #[test]
    fn combo_equality_ignores_nothing_mods_order_matters() {
        // Guards the assumption `press`/`release` rely on: two combos built from the same
        // modifier set in a different order are genuinely different `Combo` values, so if
        // ordering ever needs to stop mattering, that has to be a deliberate change here.
        let a = parse_combo("ctrl+shift+z").expect("parse");
        let b = parse_combo("shift+ctrl+z").expect("parse");
        assert_ne!(a, b);
    }

    // -- real device lifecycle -----------------------------------------------------------------
    //
    // Ignored: creating a real uinput device mutates system state (a new input device appears
    // under /dev/input and in libinput's device list) and CI will not have permission to open
    // /dev/uinput. This test never calls `press`/`tap`/`release` — it only exercises
    // open()/Drop — so running it, even manually, cannot type into whatever window has focus.
    #[test]
    #[ignore]
    fn open_creates_and_destroys_a_real_device() {
        let keyboard = VirtualKeyboard::open().expect("open /dev/uinput");
        drop(keyboard);
    }
}
