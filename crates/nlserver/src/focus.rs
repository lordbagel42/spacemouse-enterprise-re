//! Knowing which application has keyboard/window focus, so the router can pick the right
//! motion sink and the panel can show the right profile.
//!
//! The session this was built and verified against is Hyprland: `hyprctl activewindow -j`
//! reports the focused window's `class` and `title`, and `$XDG_RUNTIME_DIR/hypr/
//! $HYPRLAND_INSTANCE_SIGNATURE/.socket2.sock` streams `activewindow>>class,title` lines the
//! moment focus changes, which is push-based and needs no polling at all. [`spawn`] prefers
//! that socket, falls back to polling `hyprctl` at a modest rate if the socket is not there,
//! and — critically — never treats "no compositor support" as fatal: it degrades to a single
//! default `FocusedApp` and stops, so a daemon running under some other compositor (or none)
//! just never learns about per-application profiles, exactly as the design doc requires.
//!
//! Reading the socket (or shelling out to `hyprctl`) blocks, so none of this may run on a
//! tokio worker — [`spawn`] runs on its own `std::thread`, mirroring `device.rs`'s `spawn`.

use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::time::Duration;

use tokio::sync::mpsc;

/// The focused window's class and title. `Default` (both fields empty) is the explicit "no
/// app is focused" state — real, not an absence of information — because Hyprland reports it
/// that way itself (`activewindow>>,` when focus is lost to nothing) and the router needs to
/// be able to tell "nothing is focused" from "we haven't heard from the compositor yet".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FocusedApp {
    pub class: String,
    pub title: String,
}

/// Parses one line from Hyprland's `.socket2.sock`.
///
/// Only `activewindow>>CLASS,TITLE` is handled; every other event Hyprland emits on the same
/// socket (`workspace>>`, `openwindow>>`, `activewindowv2>>`, ...) is not something this
/// driver acts on and yields `None`. `strip_prefix` is exact, so `activewindowv2>>...` — a
/// different event with a different payload shape — correctly falls through to `None` rather
/// than being misparsed as `activewindow`.
///
/// The title may itself contain commas (`"hq (Channel) - Hack Club"` does not, but a longer
/// one might), so the class/title split happens on the *first* comma only —
/// `str::split_once` already does exactly that.
///
/// `activewindow>>,` — both sides empty — is Hyprland's way of saying focus was lost to
/// nothing (e.g. all windows closed, or focus moved to the desktop). That is a real, useful
/// state for the router ("no app is focused, so no per-app profile applies"), so it comes
/// back as `Some(FocusedApp::default())` rather than being dropped on the floor.
///
/// A line that doesn't even have the `activewindow>>` prefix, or has the prefix but no comma
/// at all (so there is no title separator to split on), is malformed and yields `None` — this
/// must never panic, since the socket is an external, unversioned wire format.
pub fn parse_hypr_event(line: &str) -> Option<FocusedApp> {
    // Defensive only: Hyprland runs on Linux and `BufRead::lines()` already strips the `\n`,
    // but a stray `\r` must never leak into a `class` a router then string-compares against.
    let line = line.strip_suffix('\r').unwrap_or(line);
    let rest = line.strip_prefix("activewindow>>")?;
    let (class, title) = rest.split_once(',')?;
    Some(FocusedApp {
        class: class.to_string(),
        title: title.to_string(),
    })
}

/// Where focus information is actually coming from. Exposed mainly so a caller (or a test)
/// can tell which strategy [`spawn`] chose, without having to infer it from behaviour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusSource {
    /// Hyprland's `.socket2.sock` is present: push-based, no polling.
    HyprlandSocket,
    /// No socket, but `hyprctl` is on `PATH`: poll `hyprctl activewindow -j`.
    HyprctlPolling,
    /// A wlroots compositor (sway, river, Wayfire, ...) exposing
    /// `zwlr_foreign_toplevel_manager_v1`: push-based, no polling.
    WlrToplevel,
    /// An X11 server (or XWayland) is reachable: track `_NET_ACTIVE_WINDOW` on the root
    /// window, push-based via `PropertyNotify`.
    X11,
    /// None of the above: an unsupported compositor, or no display at all. Focus tracking is
    /// not available; Onshape still works (its focus rides the WAMP session, not this).
    Unavailable,
}

/// How often [`spawn`]'s polling fallback shells out to `hyprctl`. 4 Hz is fast enough that
/// switching applications feels immediate, and slow enough that spawning a process every tick
/// is not a meaningful cost.
const HYPRCTL_POLL_INTERVAL: Duration = Duration::from_millis(250);

/// Consecutive polling failures (an unspawnable `hyprctl`, or one that never returns anything
/// parseable) before the polling loop gives up rather than retrying forever. One or two
/// failures could just be a slow fork/exec under load; this many in a row means the binary is
/// genuinely gone.
const HYPRCTL_GIVE_UP_AFTER: u32 = 5;

/// How long [`watch`] waits before re-detecting the focus source after every strategy has
/// given up. The compositor may simply not be up yet when the daemon starts: systemd reaches
/// `default.target` at login, which can happen before Hyprland has imported its environment
/// (`HYPRLAND_INSTANCE_SIGNATURE`, `XDG_RUNTIME_DIR`) into the user manager and created its
/// event socket. "Give up" must therefore mean "wait and look again", never "stop tracking
/// focus for the rest of the session" — otherwise a boot-time start silently loses every
/// per-application profile, Onshape's included, until the daemon is manually restarted.
const REDETECT_INTERVAL: Duration = Duration::from_secs(3);

/// The path Hyprland's event socket lives at, per its own documentation: a directory named
/// for the current instance under `$XDG_RUNTIME_DIR/hypr/`. `None` if either environment
/// variable needed to build it is absent or empty — which is exactly "not running under
/// Hyprland", the normal case for every other compositor.
fn hypr_socket_path() -> Option<PathBuf> {
    hypr_socket_path_from_env(
        std::env::var("XDG_RUNTIME_DIR").ok(),
        std::env::var("HYPRLAND_INSTANCE_SIGNATURE").ok(),
    )
}

/// The pure decision behind [`hypr_socket_path`], split out so it is testable without
/// mutating process-global environment variables (which would race with every other test in
/// this binary that reads the same ones).
fn hypr_socket_path_from_env(xdg_runtime_dir: Option<String>, instance: Option<String>) -> Option<PathBuf> {
    let runtime_dir = xdg_runtime_dir.filter(|s| !s.is_empty())?;
    let instance = instance.filter(|s| !s.is_empty())?;
    Some(PathBuf::from(runtime_dir).join("hypr").join(instance).join(".socket2.sock"))
}

/// Whether an executable named `name` exists somewhere on `PATH`. Deliberately does not spawn
/// anything — this is a filesystem check only — so [`detect_source`] stays a cheap, side
/// effect free decision the daemon can make on every reconnect attempt if it wants to.
fn command_in_path(name: &str) -> bool {
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    std::env::split_paths(&path_var).any(|dir| dir.join(name).is_file())
}

/// Decides which focus-tracking strategy is available in the current environment, best
/// (push-based, specific) first: the Hyprland event socket, then any wlroots compositor's
/// `zwlr_foreign_toplevel_manager_v1`, then an X11 (or XWayland) server, then `hyprctl`
/// polling, and finally [`FocusSource::Unavailable`] when none is reachable.
///
/// wlr is probed before X11 on purpose: a wlroots session usually also runs XWayland (so a
/// display is present), but native Wayland windows never appear in X11's `_NET_ACTIVE_WINDOW`
/// — only the toplevel protocol sees them.
pub fn detect_source() -> FocusSource {
    if hypr_socket_path().is_some_and(|p| p.exists()) {
        FocusSource::HyprlandSocket
    } else if wlr::available() {
        FocusSource::WlrToplevel
    } else if x11::available() {
        FocusSource::X11
    } else if command_in_path("hyprctl") {
        FocusSource::HyprctlPolling
    } else {
        FocusSource::Unavailable
    }
}

/// A handle to the background focus-watcher thread started by [`spawn`].
///
/// The thread runs until the receiving end of the channel it was given is dropped (at which
/// point a send fails and it exits on its own), so holding or dropping this handle does not
/// itself stop anything — it exists so a caller that wants an orderly shutdown (mainly tests)
/// can [`FocusHandle::join`] rather than leaking a detached thread reference.
pub struct FocusHandle {
    thread: Option<std::thread::JoinHandle<()>>,
}

impl FocusHandle {
    /// Blocks until the watcher thread exits. Normally only returns once the channel's
    /// receiver has been dropped; a no-op if called twice.
    pub fn join(mut self) {
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

/// Parses `hyprctl activewindow -j`'s JSON. Modern Hyprland's `-j` flag always emits valid
/// JSON, including `{}` when nothing is focused, so a missing `class`/`title` field is not an
/// error — it is the same "no app focused" state `parse_hypr_event` represents as an empty
/// `FocusedApp`, and is folded into it the same way rather than treated as a query failure.
/// `None` here is reserved for genuinely unparseable output, which is what actually indicates
/// `hyprctl` is broken or absent.
fn parse_hyprctl_json(s: &str) -> Option<FocusedApp> {
    let v: serde_json::Value = serde_json::from_str(s).ok()?;
    let class = v.get("class").and_then(|c| c.as_str()).unwrap_or("").to_string();
    let title = v.get("title").and_then(|c| c.as_str()).unwrap_or("").to_string();
    Some(FocusedApp { class, title })
}

/// Shells out to `hyprctl activewindow -j` and parses its output. `None` covers every way
/// this can fail to tell us anything: the binary is missing, it could not be executed, it
/// exited non-zero, or it printed something `parse_hyprctl_json` cannot make sense of.
fn query_hyprctl_activewindow() -> Option<FocusedApp> {
    let output = std::process::Command::new("hyprctl")
        .args(["activewindow", "-j"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    parse_hyprctl_json(&String::from_utf8_lossy(&output.stdout))
}

/// What made a watcher loop stop, so [`watch`] knows whether to fall back to a weaker
/// strategy or stop entirely.
enum WatchOutcome {
    /// The channel's receiver was dropped; there is no one left to send to. Nothing should
    /// retry — the daemon itself is shutting down or has moved on.
    ChannelClosed,
    /// This strategy is not going to work (the socket could not be opened or died, or
    /// `hyprctl` is not answering). The caller should try a weaker fallback.
    GaveUp,
}

/// Sends `app` to `tx` only if it differs from `last`, updating `last` on send. Centralises
/// the "only send on change" rule both the socket and polling loops need, so a poll tick or a
/// socket line that reports the same focus as before does not spam the router with no-op
/// switches.
fn send_if_changed(tx: &mpsc::Sender<FocusedApp>, last: &mut Option<FocusedApp>, app: FocusedApp) -> Result<(), ()> {
    if last.as_ref() == Some(&app) {
        return Ok(());
    }
    if tx.blocking_send(app.clone()).is_err() {
        return Err(());
    }
    *last = Some(app);
    Ok(())
}

/// Follows Hyprland's event socket, forwarding a [`FocusedApp`] each time `activewindow`
/// reports a change. Runs until the socket cannot be opened or read (`GaveUp`, so the caller
/// can fall back to polling) or the channel closes (`ChannelClosed`, so the caller stops for
/// good).
fn watch_socket(tx: &mpsc::Sender<FocusedApp>, last: &mut Option<FocusedApp>) -> WatchOutcome {
    let Some(path) = hypr_socket_path() else {
        return WatchOutcome::GaveUp;
    };
    let Ok(stream) = UnixStream::connect(&path) else {
        return WatchOutcome::GaveUp;
    };
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else {
            // A read error mid-stream (the compositor restarted, the socket died, ...) is
            // exactly the "this strategy stopped working" case the polling fallback exists
            // for, not a reason to bring the whole daemon down.
            return WatchOutcome::GaveUp;
        };
        if let Some(app) = parse_hypr_event(&line) {
            if send_if_changed(tx, last, app).is_err() {
                return WatchOutcome::ChannelClosed;
            }
        }
    }
    // EOF: the compositor closed the socket. Treat it the same as a read error.
    WatchOutcome::GaveUp
}

/// Polls `hyprctl activewindow -j` at [`HYPRCTL_POLL_INTERVAL`], forwarding a [`FocusedApp`]
/// each time it changes. Gives up after [`HYPRCTL_GIVE_UP_AFTER`] consecutive query failures
/// rather than retrying forever against a binary that is never coming back.
fn watch_polling(tx: &mpsc::Sender<FocusedApp>, last: &mut Option<FocusedApp>) -> WatchOutcome {
    let mut consecutive_failures = 0u32;
    loop {
        match query_hyprctl_activewindow() {
            Some(app) => {
                consecutive_failures = 0;
                if send_if_changed(tx, last, app).is_err() {
                    return WatchOutcome::ChannelClosed;
                }
            }
            None => {
                consecutive_failures += 1;
                if consecutive_failures >= HYPRCTL_GIVE_UP_AFTER {
                    return WatchOutcome::GaveUp;
                }
            }
        }
        std::thread::sleep(HYPRCTL_POLL_INTERVAL);
    }
}

/// Runs the fallback chain for a given, already-decided `source`: try the socket, fall back to
/// polling, and report how it ended. Unlike an earlier version, this no longer emits the
/// default `FocusedApp` itself — that (and the decision to try again) belongs to [`watch`],
/// which owns the retry loop and the shared `last` used to keep from spamming duplicates.
///
/// `last` is threaded through both watchers (and reused across retries by the caller) so a
/// socket→polling fallback, or a reconnect after the compositor restarts, does not re-announce
/// a focus that has not actually changed.
///
/// Split out from [`watch`] purely so tests can drive the fallback logic itself against a
/// chosen `source` without needing to fake the environment `detect_source` reads.
fn run_with_fallback(
    source: FocusSource,
    tx: &mpsc::Sender<FocusedApp>,
    last: &mut Option<FocusedApp>,
) -> WatchOutcome {
    match source {
        FocusSource::HyprlandSocket => match watch_socket(tx, last) {
            WatchOutcome::ChannelClosed => WatchOutcome::ChannelClosed,
            WatchOutcome::GaveUp => watch_polling(tx, last),
        },
        FocusSource::WlrToplevel => wlr::watch(tx, last),
        FocusSource::X11 => x11::watch(tx, last),
        FocusSource::HyprctlPolling => watch_polling(tx, last),
        FocusSource::Unavailable => WatchOutcome::GaveUp,
    }
}

/// The watcher thread's whole body: keep detecting what's available and running the fallback
/// chain against it, re-detecting after every give-up rather than stopping for good — see
/// [`REDETECT_INTERVAL`] for why a boot-time start makes this recovery mandatory. Returns only
/// when the channel's receiver is gone (the daemon is shutting down). Whenever no strategy is
/// available it emits a single default `FocusedApp` (deduped through `last`) so the router
/// falls back to the default profile, then waits and looks again.
fn watch(tx: mpsc::Sender<FocusedApp>) {
    watch_retrying(
        |tx, last| run_with_fallback(detect_source(), tx, last),
        &tx,
        REDETECT_INTERVAL,
        std::thread::sleep,
    );
}

/// The retry loop behind [`watch`], with its three impure dependencies — the per-attempt work,
/// the wall-clock sleep — passed in so a test can drive the control flow (retry after a
/// give-up, stop on channel close, emit exactly one default across a run of give-ups) without
/// real sockets, real `hyprctl`, or a real three-second wait between iterations.
fn watch_retrying(
    mut attempt: impl FnMut(&mpsc::Sender<FocusedApp>, &mut Option<FocusedApp>) -> WatchOutcome,
    tx: &mpsc::Sender<FocusedApp>,
    interval: Duration,
    mut sleep: impl FnMut(Duration),
) {
    let mut last: Option<FocusedApp> = None;
    loop {
        match attempt(tx, &mut last) {
            WatchOutcome::ChannelClosed => return,
            WatchOutcome::GaveUp => {
                // "No app is focused" — but only if that is news, so a compositor that is not
                // up yet does not flood the router with an identical default every interval.
                if send_if_changed(tx, &mut last, FocusedApp::default()).is_err() {
                    return;
                }
                sleep(interval);
            }
        }
    }
}

/// Spawns the focus watcher on its own OS thread — never a tokio worker, since both the
/// socket read and the `hyprctl` spawn block — and sends the focused app on `tx` whenever it
/// changes. See the module docs for the fallback chain; the short version is that this never
/// fails fatally, and a daemon on a compositor we don't specifically support just gets a
/// single default `FocusedApp` and moves on with the default profile.
pub fn spawn(tx: mpsc::Sender<FocusedApp>) -> FocusHandle {
    let thread = std::thread::spawn(move || watch(tx));
    FocusHandle { thread: Some(thread) }
}

/// The X11 focus backend: track `_NET_ACTIVE_WINDOW` on the root window and read the active
/// window's class and title. Works on any X11 desktop and on XWayland. Pure-Rust connection
/// (`x11rb`), so it links no C libraries.
mod x11 {
    use super::{send_if_changed, FocusedApp, WatchOutcome};
    use tokio::sync::mpsc;
    use x11rb::connection::Connection;
    use x11rb::protocol::xproto::{
        AtomEnum, ChangeWindowAttributesAux, ConnectionExt, EventMask, Window,
    };
    use x11rb::protocol::Event;

    struct Atoms {
        active_window: u32,
        wm_name: u32,
        utf8_string: u32,
    }

    fn intern(conn: &impl Connection, name: &[u8]) -> Option<u32> {
        Some(conn.intern_atom(false, name).ok()?.reply().ok()?.atom)
    }

    /// True if an X11 (or XWayland) server accepts a connection right now.
    pub fn available() -> bool {
        x11rb::connect(None).is_ok()
    }

    pub fn watch(tx: &mpsc::Sender<FocusedApp>, last: &mut Option<FocusedApp>) -> WatchOutcome {
        let Ok((conn, screen_num)) = x11rb::connect(None) else {
            return WatchOutcome::GaveUp;
        };
        let root = conn.setup().roots[screen_num].root;
        let (Some(active_window), Some(wm_name), Some(utf8_string)) = (
            intern(&conn, b"_NET_ACTIVE_WINDOW"),
            intern(&conn, b"_NET_WM_NAME"),
            intern(&conn, b"UTF8_STRING"),
        ) else {
            return WatchOutcome::GaveUp;
        };
        let atoms = Atoms { active_window, wm_name, utf8_string };

        // Ask the server to report every root-window property change (which includes
        // `_NET_ACTIVE_WINDOW`). `check()` flushes and surfaces a failure here, up front,
        // rather than mid-loop.
        let aux = ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE);
        match conn.change_window_attributes(root, &aux) {
            Ok(cookie) => {
                if cookie.check().is_err() {
                    return WatchOutcome::GaveUp;
                }
            }
            Err(_) => return WatchOutcome::GaveUp,
        }

        if let Some(app) = read_active_app(&conn, root, &atoms) {
            if send_if_changed(tx, last, app).is_err() {
                return WatchOutcome::ChannelClosed;
            }
        }

        loop {
            match conn.wait_for_event() {
                Ok(Event::PropertyNotify(ev)) if ev.atom == atoms.active_window => {
                    if let Some(app) = read_active_app(&conn, root, &atoms) {
                        if send_if_changed(tx, last, app).is_err() {
                            return WatchOutcome::ChannelClosed;
                        }
                    }
                }
                Ok(_) => {}
                // The server went away or the connection broke: let the caller re-detect.
                Err(_) => return WatchOutcome::GaveUp,
            }
        }
    }

    /// Reads `_NET_ACTIVE_WINDOW` off the root, then that window's class and title. A missing
    /// or zero active window is a real "nothing is focused" state, returned as the default.
    fn read_active_app(conn: &impl Connection, root: Window, atoms: &Atoms) -> Option<FocusedApp> {
        let reply = conn
            .get_property(false, root, atoms.active_window, AtomEnum::WINDOW, 0, 1)
            .ok()?
            .reply()
            .ok()?;
        let win = reply.value32().and_then(|mut it| it.next()).unwrap_or(0);
        if win == 0 {
            return Some(FocusedApp::default());
        }
        Some(FocusedApp {
            class: wm_class(conn, win).unwrap_or_default(),
            title: window_title(conn, win, atoms).unwrap_or_default(),
        })
    }

    /// The second NUL-delimited field of `WM_CLASS` — the class, matching what Hyprland
    /// reports for XWayland windows — falling back to the first (the instance) if there is
    /// only one.
    fn wm_class(conn: &impl Connection, win: Window) -> Option<String> {
        let reply = conn
            .get_property(false, win, AtomEnum::WM_CLASS, AtomEnum::STRING, 0, 1024)
            .ok()?
            .reply()
            .ok()?;
        let mut parts = reply.value.split(|&b| b == 0).filter(|s| !s.is_empty());
        let instance = parts.next();
        let class = parts.next().or(instance)?;
        Some(String::from_utf8_lossy(class).into_owned())
    }

    fn get_string(conn: &impl Connection, win: Window, prop: u32, ty: u32) -> Option<String> {
        let reply = conn.get_property(false, win, prop, ty, 0, 1024).ok()?.reply().ok()?;
        if reply.value.is_empty() {
            return None;
        }
        Some(String::from_utf8_lossy(&reply.value).into_owned())
    }

    /// `_NET_WM_NAME` (UTF-8) if set, else legacy `WM_NAME`. Informational only — the router
    /// matches on class — so an empty result is fine.
    fn window_title(conn: &impl Connection, win: Window, atoms: &Atoms) -> Option<String> {
        get_string(conn, win, atoms.wm_name, atoms.utf8_string).or_else(|| {
            get_string(conn, win, u32::from(AtomEnum::WM_NAME), u32::from(AtomEnum::STRING))
        })
    }
}

/// The wlroots focus backend: bind `zwlr_foreign_toplevel_manager_v1` and follow which
/// toplevel carries the `activated` state. Covers sway, river, Wayfire and other wlroots
/// compositors; Hyprland is handled by its own socket first. Native Wayland windows appear
/// here (unlike X11's `_NET_ACTIVE_WINDOW`, which only sees XWayland).
mod wlr {
    use super::{send_if_changed, FocusedApp, WatchOutcome};
    use std::collections::HashMap;
    use tokio::sync::mpsc;
    use wayland_client::backend::ObjectId;
    use wayland_client::globals::{registry_queue_init, GlobalListContents};
    use wayland_client::protocol::wl_registry::WlRegistry;
    use wayland_client::{event_created_child, Connection, Dispatch, EventQueue, Proxy, QueueHandle};
    use wayland_protocols_wlr::foreign_toplevel::v1::client::zwlr_foreign_toplevel_handle_v1::{
        self, ZwlrForeignToplevelHandleV1,
    };
    use wayland_protocols_wlr::foreign_toplevel::v1::client::zwlr_foreign_toplevel_manager_v1::{
        self, ZwlrForeignToplevelManagerV1,
    };

    /// `zwlr_foreign_toplevel_handle_v1::state::activated` — the toplevel that currently has
    /// keyboard focus. The `state` event carries a wl_array of these `u32` values.
    const ACTIVATED: u32 = 2;

    #[derive(Default)]
    struct Toplevel {
        app_id: String,
        title: String,
        activated: bool,
    }

    struct State {
        toplevels: HashMap<ObjectId, Toplevel>,
        focused: Option<ObjectId>,
        emit: Option<FocusedApp>,
        finished: bool,
    }

    impl Dispatch<WlRegistry, GlobalListContents> for State {
        fn event(
            _: &mut Self,
            _: &WlRegistry,
            _: <WlRegistry as Proxy>::Event,
            _: &GlobalListContents,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            // Globals are tracked by `registry_queue_init`; the manager is the only one we
            // bind, and it never disappears except via its own `finished` event.
        }
    }

    impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for State {
        fn event(
            state: &mut Self,
            _: &ZwlrForeignToplevelManagerV1,
            event: zwlr_foreign_toplevel_manager_v1::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } => {
                    state.toplevels.insert(toplevel.id(), Toplevel::default());
                }
                zwlr_foreign_toplevel_manager_v1::Event::Finished => state.finished = true,
                _ => {}
            }
        }

        event_created_child!(State, ZwlrForeignToplevelManagerV1, [
            zwlr_foreign_toplevel_manager_v1::EVT_TOPLEVEL_OPCODE => (ZwlrForeignToplevelHandleV1, ()),
        ]);
    }

    impl Dispatch<ZwlrForeignToplevelHandleV1, ()> for State {
        fn event(
            state: &mut Self,
            handle: &ZwlrForeignToplevelHandleV1,
            event: zwlr_foreign_toplevel_handle_v1::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            use zwlr_foreign_toplevel_handle_v1::Event;
            let id = handle.id();
            match event {
                Event::AppId { app_id } => {
                    if let Some(t) = state.toplevels.get_mut(&id) {
                        t.app_id = app_id;
                    }
                }
                Event::Title { title } => {
                    if let Some(t) = state.toplevels.get_mut(&id) {
                        t.title = title;
                    }
                }
                Event::State { state: bytes } => {
                    // A wl_array of u32 in native byte order; the complete current state each
                    // time, so recomputing `activated` from scratch is correct.
                    let activated = bytes
                        .chunks_exact(4)
                        .any(|c| u32::from_ne_bytes([c[0], c[1], c[2], c[3]]) == ACTIVATED);
                    if let Some(t) = state.toplevels.get_mut(&id) {
                        t.activated = activated;
                    }
                }
                // `done` is the atomic-commit signal: act on the toplevel's settled state.
                Event::Done => {
                    if let Some(t) = state.toplevels.get(&id) {
                        if t.activated {
                            state.focused = Some(id.clone());
                            state.emit =
                                Some(FocusedApp { class: t.app_id.clone(), title: t.title.clone() });
                        } else if state.focused.as_ref() == Some(&id) {
                            state.focused = None;
                            state.emit = Some(FocusedApp::default());
                        }
                    }
                }
                Event::Closed => {
                    state.toplevels.remove(&id);
                    if state.focused.as_ref() == Some(&id) {
                        state.focused = None;
                        state.emit = Some(FocusedApp::default());
                    }
                }
                _ => {}
            }
        }
    }

    /// Connect, initialise the registry, and bind the foreign-toplevel manager. `None` if the
    /// display is unreachable or the compositor does not implement the protocol — which is
    /// exactly the availability probe [`available`] needs.
    fn setup() -> Option<(Connection, EventQueue<State>, ZwlrForeignToplevelManagerV1)> {
        let conn = Connection::connect_to_env().ok()?;
        let (globals, queue) = registry_queue_init::<State>(&conn).ok()?;
        let manager =
            globals.bind::<ZwlrForeignToplevelManagerV1, State, ()>(&queue.handle(), 1..=3, ()).ok()?;
        Some((conn, queue, manager))
    }

    /// True if a wlroots compositor exposing the foreign-toplevel manager is reachable.
    pub fn available() -> bool {
        setup().is_some()
    }

    pub fn watch(tx: &mpsc::Sender<FocusedApp>, last: &mut Option<FocusedApp>) -> WatchOutcome {
        // `_conn`/`_manager` are held for the life of the loop: dropping either tears the
        // Wayland connection down.
        let Some((_conn, mut queue, _manager)) = setup() else {
            return WatchOutcome::GaveUp;
        };
        let mut state = State {
            toplevels: HashMap::new(),
            focused: None,
            emit: None,
            finished: false,
        };
        loop {
            if queue.blocking_dispatch(&mut state).is_err() || state.finished {
                return WatchOutcome::GaveUp;
            }
            if let Some(app) = state.emit.take() {
                if send_if_changed(tx, last, app).is_err() {
                    return WatchOutcome::ChannelClosed;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_normal_activewindow_line() {
        let app = parse_hypr_event("activewindow>>Slack,hq (Channel) - Hack Club - Slack").expect("parses");
        assert_eq!(app.class, "Slack");
        assert_eq!(app.title, "hq (Channel) - Hack Club - Slack");
    }

    #[test]
    fn splits_the_title_on_the_first_comma_only() {
        let app = parse_hypr_event("activewindow>>Slack,hq (Channel) - Hack Club, more, commas").expect("parses");
        assert_eq!(app.class, "Slack");
        assert_eq!(app.title, "hq (Channel) - Hack Club, more, commas");
    }

    #[test]
    fn empty_activewindow_event_means_focus_was_lost_not_dropped() {
        let app = parse_hypr_event("activewindow>>,").expect("must still parse, not be dropped");
        assert_eq!(app, FocusedApp::default());
        assert_eq!(app.class, "");
        assert_eq!(app.title, "");
    }

    #[test]
    fn a_non_activewindow_event_is_ignored() {
        assert_eq!(parse_hypr_event("workspace>>2"), None);
        assert_eq!(parse_hypr_event("openwindow>>abcd,1,Slack,hq"), None);
        // A real, similarly-named event this driver does not (yet) act on: the "v2" prefix
        // must not be swallowed by a loose match against "activewindow".
        assert_eq!(parse_hypr_event("activewindowv2>>abcd1234"), None);
    }

    #[test]
    fn a_malformed_line_returns_none_rather_than_panicking() {
        assert_eq!(parse_hypr_event(""), None);
        assert_eq!(parse_hypr_event("not an event at all"), None);
        // Has the right prefix but no comma at all, so there is no title separator.
        assert_eq!(parse_hypr_event("activewindow>>NoCommaHere"), None);
    }

    #[test]
    fn a_trailing_carriage_return_does_not_leak_into_the_class() {
        let app = parse_hypr_event("activewindow>>Slack,hq (Channel)\r").expect("parses");
        assert_eq!(app.class, "Slack");
        assert_eq!(app.title, "hq (Channel)");
    }

    #[test]
    fn hypr_socket_path_requires_both_env_vars_non_empty() {
        assert_eq!(hypr_socket_path_from_env(None, Some("abc".into())), None);
        assert_eq!(hypr_socket_path_from_env(Some("/run/user/1000".into()), None), None);
        assert_eq!(hypr_socket_path_from_env(Some(String::new()), Some("abc".into())), None);

        let p = hypr_socket_path_from_env(Some("/run/user/1000".into()), Some("abc123".into()))
            .expect("both vars present and non-empty must build a path");
        assert_eq!(p, PathBuf::from("/run/user/1000/hypr/abc123/.socket2.sock"));
    }

    #[test]
    fn hyprctl_json_with_no_active_window_becomes_a_default_focused_app() {
        // What `hyprctl activewindow -j` prints when nothing is focused.
        let app = parse_hyprctl_json("{}").expect("empty object still parses");
        assert_eq!(app, FocusedApp::default());
    }

    #[test]
    fn hyprctl_json_normal_case_extracts_class_and_title() {
        let app = parse_hyprctl_json(r#"{"class":"Slack","title":"hq (Channel) - Hack Club"}"#).expect("parses");
        assert_eq!(app.class, "Slack");
        assert_eq!(app.title, "hq (Channel) - Hack Club");
    }

    #[test]
    fn garbage_hyprctl_output_is_a_query_failure_not_a_panic() {
        assert_eq!(parse_hyprctl_json("not json"), None);
        assert_eq!(parse_hyprctl_json(""), None);
    }

    #[test]
    fn send_if_changed_suppresses_repeats_but_forwards_real_changes() {
        let (tx, mut rx) = mpsc::channel(8);
        let mut last = None;

        let slack = FocusedApp { class: "Slack".into(), title: "t1".into() };
        assert!(send_if_changed(&tx, &mut last, slack.clone()).is_ok());
        assert!(send_if_changed(&tx, &mut last, slack.clone()).is_ok(), "same app again must still be Ok");

        let chrome = FocusedApp { class: "Google-chrome".into(), title: "t2".into() };
        assert!(send_if_changed(&tx, &mut last, chrome.clone()).is_ok());

        drop(tx);
        assert_eq!(rx.try_recv(), Ok(slack), "only the first occurrence should have been forwarded");
        assert_eq!(rx.try_recv(), Ok(chrome), "a real change must be forwarded");
        assert!(rx.try_recv().is_err(), "no third message: the repeat must have been suppressed");
    }

    /// `Unavailable` gives up without emitting anything itself: emitting the default (and
    /// deciding whether to retry) is now [`watch_retrying`]'s job, not `run_with_fallback`'s.
    ///
    /// Drives `run_with_fallback` directly with a forced `FocusSource::Unavailable`, rather
    /// than going through `detect_source()`'s real environment — this is a plain, non-`tokio`
    /// test on the test's own thread, and it never has to touch process-global `PATH`/env
    /// vars, which would risk racing other tests in this binary that shell out to a program on
    /// `PATH` (see `cert/generate.rs`'s `openssl` checks) if `cargo test` runs them in
    /// parallel.
    #[test]
    fn an_unavailable_source_gives_up_without_emitting() {
        let (tx, mut rx) = mpsc::channel(8);
        let mut last = None;
        let outcome = run_with_fallback(FocusSource::Unavailable, &tx, &mut last);
        assert!(matches!(outcome, WatchOutcome::GaveUp));

        drop(tx);
        assert!(
            rx.try_recv().is_err(),
            "run_with_fallback no longer emits the default itself — watch_retrying does"
        );
    }

    /// The recovery guarantee that makes a boot-time start reliable: after a give-up the loop
    /// re-detects and tries again rather than stopping, it stops only when the channel closes,
    /// and a run of consecutive give-ups (a compositor that is not up yet) emits the default
    /// exactly once, never one per interval.
    #[test]
    fn watch_retrying_retries_after_give_up_and_deduplicates_the_default() {
        let (tx, mut rx) = mpsc::channel(8);
        let mut attempts = 0u32;
        // Give up twice, then report the channel closed so the loop terminates.
        let attempt = |_tx: &mpsc::Sender<FocusedApp>, _last: &mut Option<FocusedApp>| {
            attempts += 1;
            if attempts < 3 {
                WatchOutcome::GaveUp
            } else {
                WatchOutcome::ChannelClosed
            }
        };
        let mut slept = 0u32;
        watch_retrying(attempt, &tx, Duration::ZERO, |_d| slept += 1);

        assert_eq!(attempts, 3, "must retry after each give-up, then stop on channel close");
        assert_eq!(slept, 2, "waits once after each of the two give-ups");

        assert_eq!(rx.try_recv(), Ok(FocusedApp::default()), "one default on the first give-up");
        assert!(
            rx.try_recv().is_err(),
            "the second give-up must be deduplicated — no default flood while the compositor is down"
        );
    }
}
