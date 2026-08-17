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
    /// Neither: a different compositor, or none at all. Focus tracking is not available.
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

/// Decides which focus-tracking strategy is available in the current environment: the
/// Hyprland socket if it exists, `hyprctl` polling if only the binary is available, or
/// [`FocusSource::Unavailable`] if neither is.
pub fn detect_source() -> FocusSource {
    if hypr_socket_path().is_some_and(|p| p.exists()) {
        FocusSource::HyprlandSocket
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
fn watch_socket(tx: &mpsc::Sender<FocusedApp>) -> WatchOutcome {
    let Some(path) = hypr_socket_path() else {
        return WatchOutcome::GaveUp;
    };
    let Ok(stream) = UnixStream::connect(&path) else {
        return WatchOutcome::GaveUp;
    };
    let mut last: Option<FocusedApp> = None;
    for line in BufReader::new(stream).lines() {
        let Ok(line) = line else {
            // A read error mid-stream (the compositor restarted, the socket died, ...) is
            // exactly the "this strategy stopped working" case the polling fallback exists
            // for, not a reason to bring the whole daemon down.
            return WatchOutcome::GaveUp;
        };
        if let Some(app) = parse_hypr_event(&line) {
            if send_if_changed(tx, &mut last, app).is_err() {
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
fn watch_polling(tx: &mpsc::Sender<FocusedApp>) -> WatchOutcome {
    let mut last: Option<FocusedApp> = None;
    let mut consecutive_failures = 0u32;
    loop {
        match query_hyprctl_activewindow() {
            Some(app) => {
                consecutive_failures = 0;
                if send_if_changed(tx, &mut last, app).is_err() {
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

/// Runs the fallback chain for a given, already-decided `source`: pick a strategy, run it,
/// and fall back — never fatally — all the way down to sending one default `FocusedApp` and
/// returning, per the module's headline guarantee that a daemon with no compositor support
/// just runs without per-app profiles instead of failing to start.
///
/// Split out from [`watch`] purely so tests can drive the fallback logic itself against a
/// chosen `source` without needing to fake the environment `detect_source` reads.
fn run_with_fallback(source: FocusSource, tx: &mpsc::Sender<FocusedApp>) {
    let outcome = match source {
        FocusSource::HyprlandSocket => match watch_socket(tx) {
            WatchOutcome::ChannelClosed => return,
            WatchOutcome::GaveUp => watch_polling(tx),
        },
        FocusSource::HyprctlPolling => watch_polling(tx),
        FocusSource::Unavailable => WatchOutcome::GaveUp,
    };
    if let WatchOutcome::GaveUp = outcome {
        let _ = tx.blocking_send(FocusedApp::default());
    }
}

/// The watcher thread's whole body: detect what's available in this environment, then run
/// the fallback chain against it. See [`run_with_fallback`] for the actual logic.
fn watch(tx: mpsc::Sender<FocusedApp>) {
    run_with_fallback(detect_source(), &tx);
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

    /// `Unavailable` must degrade to exactly one default `FocusedApp`, then return — never
    /// spin, never panic, never leave the daemon without a signal to fall back to `[default]`.
    ///
    /// Drives `run_with_fallback` directly with a forced `FocusSource::Unavailable`, rather
    /// than going through `detect_source()`'s real environment — this is a plain, non-`tokio`
    /// test on the test's own thread (no runtime, so `blocking_send` is exactly the intended
    /// "non-async context" use), and it never has to touch process-global `PATH`/env vars,
    /// which would risk racing other tests in this binary that shell out to a program on
    /// `PATH` (see `cert/generate.rs`'s `openssl` checks) if `cargo test` runs them in
    /// parallel.
    #[test]
    fn an_unavailable_source_sends_one_default_and_returns() {
        let (tx, mut rx) = mpsc::channel(8);
        run_with_fallback(FocusSource::Unavailable, &tx);
        assert_eq!(rx.try_recv(), Ok(FocusedApp::default()));

        drop(tx);
        assert_eq!(
            rx.try_recv(),
            Err(mpsc::error::TryRecvError::Disconnected),
            "exactly one default must have been sent, nothing more"
        );
    }
}
