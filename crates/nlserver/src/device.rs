use crate::error::Result;
use spacemouse::hid::{HidRawDevice, HidTransport};
use spacemouse::input::{Event, EventStream};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Longest we ever wait between reconnect attempts. The daemon retries forever —
/// a device that comes back after an hour must still be picked up — but a capped
/// backoff keeps an absent device from spinning the CPU.
pub const MAX_BACKOFF: Duration = Duration::from_secs(5);

/// Guard against a pathological empty-poll spin in `spawn`'s loop — nothing more.
/// This used to be `POLL_TIMEOUT`, an unconditional 20 ms sleep after *every*
/// iteration, which was the whole bug: it capped the entire pipeline at 50 Hz
/// even on iterations that had just produced real motion. It is not a poll
/// interval and never was one — `HidSource::poll`'s read blocks until the device
/// has something to say, so a *connected* source only ever comes back empty for
/// a `Source` implementation that cannot itself block. 1 ms is short enough that
/// nobody could mistake it for a rate cap, and long enough that such a source
/// cannot spin a core waiting on it. See `idle_delay` for exactly when this is
/// used — never after an iteration that produced events, and never on the
/// disconnected/backoff path, which `HidSource::poll` already paces itself.
const IDLE_GUARD: Duration = Duration::from_millis(1);

/// How long `spawn`'s loop will keep retrying a non-`Motion` event against a
/// full channel before giving up on it. `Motion` samples are dropped on the
/// first `Full` (see `spawn`) because a stale one is worse than a missing
/// one, but `Disconnected`/`Reconnected`/`Button`/`ScanCode` are state
/// transitions or discrete user intent that must not vanish just because a
/// motion burst is temporarily saturating the channel. These variants are
/// rare and low-volume, so a short wait costs nothing in practice; it is
/// bounded rather than unbounded so a genuinely wedged consumer cannot stall
/// `source.poll()` forever, which would in turn stall `HidSource`'s own
/// reconnect/backoff state machine. 100 ms is generous for events this rare.
const NON_MOTION_SEND_BUDGET: Duration = Duration::from_millis(100);

/// Spacing between retries within `NON_MOTION_SEND_BUDGET`. Short enough
/// that the retry loop reacts promptly once the consumer drains the
/// channel, long enough not to spin a core while waiting.
const NON_MOTION_RETRY_INTERVAL: Duration = Duration::from_millis(1);

/// Double the backoff up to the cap, starting from 50 ms.
pub fn next_backoff(prev: Duration) -> Duration {
    if prev.is_zero() {
        return Duration::from_millis(50);
    }
    std::cmp::min(prev * 2, MAX_BACKOFF)
}

/// What the daemon cares about from the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceEvent {
    Motion {
        x: i16,
        y: i16,
        z: i16,
        rx: i16,
        ry: i16,
        rz: i16,
    },
    Button {
        v3dk: u8,
        pressed: bool,
    },
    ScanCode {
        code: u16,
    },
    /// The device went away. Motion must be stopped cleanly by the consumer.
    Disconnected,
    /// It came back. Button state across the gap is unknown and has been forgotten.
    Reconnected,
}

impl DeviceEvent {
    pub fn from_spacemouse(ev: &Event) -> Option<DeviceEvent> {
        match *ev {
            Event::Motion { x, y, z, rx, ry, rz } => {
                Some(DeviceEvent::Motion { x, y, z, rx, ry, rz })
            }
            Event::Button { v3dk, pressed, .. } => Some(DeviceEvent::Button { v3dk, pressed }),
            Event::ScanCode { code, .. } => Some(DeviceEvent::ScanCode { code }),
            _ => None,
        }
    }
}

/// A source of device events.
///
/// Deliberately has no error channel: recovery belongs to the implementation, and a
/// caller must not be able to forget to handle a device drop. Failures surface as
/// `Disconnected` / `Reconnected` events instead.
pub trait Source: Send {
    fn poll(&mut self) -> Vec<DeviceEvent>;
}

/// The real device, over hidraw, with reconnection.
///
/// Generic over the transport so the reconnect/backoff state machine — the
/// headline resilience property this whole module exists for (unplug → replug
/// without dropping the WAMP session) — can be driven by a fake `HidTransport`
/// in tests without touching real hardware. Production code only ever sees
/// `HidSource<HidRawDevice>`, built via `open()` or `disconnected()`.
pub struct HidSource<T: HidTransport + Send> {
    /// `None` while disconnected: there is nothing valid to read from.
    stream: Option<EventStream<T>>,
    connected: bool,
    backoff: Duration,
    /// How to obtain a fresh transport after a drop (or, for a source that
    /// started disconnected, the very first one). A closure rather than a
    /// `T::open()` method because `HidTransport` has no such constructor —
    /// only `HidRawDevice` knows how to find itself in sysfs.
    reopen: Box<dyn FnMut() -> Result<T> + Send>,
}

impl<T: HidTransport + Send> HidSource<T> {
    fn from_parts(
        stream: Option<EventStream<T>>,
        connected: bool,
        reopen: Box<dyn FnMut() -> Result<T> + Send>,
    ) -> Self {
        HidSource {
            stream,
            connected,
            backoff: Duration::ZERO,
            reopen,
        }
    }

    /// Test-only: start already connected to a fake `transport`, reopening via
    /// `reopen` after a simulated drop.
    #[cfg(test)]
    fn with_transport(transport: T, reopen: Box<dyn FnMut() -> Result<T> + Send>) -> Self {
        Self::from_parts(Some(EventStream::new(transport)), true, reopen)
    }

    /// Test-only: start disconnected, obtaining the first transport via `reopen`
    /// once polled. Mirrors `HidSource::<HidRawDevice>::disconnected()` for a
    /// fake transport.
    #[cfg(test)]
    fn disconnected_with(reopen: Box<dyn FnMut() -> Result<T> + Send>) -> Self {
        Self::from_parts(None, false, reopen)
    }
}

fn open_hid_raw_device() -> Result<HidRawDevice> {
    HidRawDevice::open()
        .map_err(|e| crate::error::Error::Device(format!("opening the device: {e}")))
}

impl HidSource<HidRawDevice> {
    pub fn open() -> Result<HidSource<HidRawDevice>> {
        let transport = open_hid_raw_device()?;
        Ok(Self::from_parts(
            Some(EventStream::new(transport)),
            true,
            Box::new(open_hid_raw_device),
        ))
    }

    /// Start without a device attached. `poll()` will retry on the usual backoff
    /// until one appears. Lets the daemon autostart before the puck is plugged in.
    pub fn disconnected() -> HidSource<HidRawDevice> {
        Self::from_parts(None, false, Box::new(open_hid_raw_device))
    }
}

impl<T: HidTransport + Send> Source for HidSource<T> {
    /// One report's worth of events per call — deliberately not a batch drain.
    ///
    /// `EventStream::next_events` performs exactly one blocking read; a second call
    /// within the same `poll()` would either return instantly (a real backlog was
    /// queued) or block until the *next* physical report. The device only reports on
    /// change (`SpaceMouse-Enterprise-Protocol.md`: "a client should treat 'no
    /// reports' as 'hold last value'"), so it goes silent the instant a gesture ends
    /// — meaning that second call almost always lands on exactly that silence, and
    /// would sit on the already-read (but not yet forwarded) events from this call
    /// until the user's next touch. That is the same "last fraction of a gesture
    /// dropped" failure `Session`'s final-emit-on-idle logic exists to prevent, just
    /// moved here. A non-blocking peek would dodge it, but that needs either
    /// `O_NONBLOCK` or reaching into `crates/spacemouse`, and both are off the table.
    /// So this stays one report per call — safe and lossless — and `spawn`'s loop
    /// (see `idle_delay`) is what actually stops a backlog from accumulating: with no
    /// sleep between iterations that produce events, it re-polls immediately, so a
    /// real backlog drains one report per essentially-zero-cost iteration instead of
    /// one per the old 20 ms tick.
    fn poll(&mut self) -> Vec<DeviceEvent> {
        if !self.connected {
            std::thread::sleep(self.backoff);
            return match (self.reopen)() {
                Ok(transport) => {
                    self.stream = Some(EventStream::new(transport));
                    self.connected = true;
                    self.backoff = Duration::ZERO;
                    vec![DeviceEvent::Reconnected]
                }
                Err(_) => {
                    self.backoff = next_backoff(self.backoff);
                    Vec::new()
                }
            };
        }

        let stream = self
            .stream
            .as_mut()
            .expect("connected == true implies a live stream");
        match stream.next_events() {
            Ok(events) => events.iter().filter_map(DeviceEvent::from_spacemouse).collect(),
            Err(_) => {
                // A read failure is a replug until proven otherwise. Never fatal.
                self.connected = false;
                self.stream = None;
                self.backoff = next_backoff(Duration::ZERO);
                vec![DeviceEvent::Disconnected]
            }
        }
    }
}

/// A deterministic source for tests. Yields each frame once, then empties forever.
pub struct ScriptedSource {
    frames: std::collections::VecDeque<Vec<DeviceEvent>>,
}

impl ScriptedSource {
    pub fn new(frames: Vec<Vec<DeviceEvent>>) -> Self {
        Self {
            frames: frames.into(),
        }
    }
}

impl Source for ScriptedSource {
    fn poll(&mut self) -> Vec<DeviceEvent> {
        self.frames.pop_front().unwrap_or_default()
    }
}

/// Whether — and how long — to sleep between iterations of `spawn`'s loop.
///
/// Pure and free of any `Source`, so the rule that used to cap the whole pipeline
/// at 50 Hz (an unconditional sleep every iteration, event or not) can be tested
/// directly: `None` whenever `produced_events` is true, full stop.
///
/// - An iteration that produced events never sleeps, connected or not: an event
///   already accounts for whatever pacing matters (a real report, or `HidSource`'s
///   own `Reconnected`), and delaying delivery of something already read is worse
///   than sending it on immediately.
/// - A disconnected, empty iteration never sleeps here either — `HidSource::poll`
///   already slept its own (growing) backoff before returning empty, and sleeping
///   again on top would just double it for no benefit.
/// - A connected, empty iteration gets `IDLE_GUARD`: a source whose read can block
///   (the only kind driving real hardware) essentially never takes this path, but
///   nothing stops a future `Source` from being non-blocking, and this is the
///   guard against that one spinning a core.
fn idle_delay(produced_events: bool, connected: bool) -> Option<Duration> {
    if produced_events {
        None
    } else if connected {
        Some(IDLE_GUARD)
    } else {
        None
    }
}

/// Run a source on a blocking thread and forward its events onto a channel.
///
/// `EventStream::next_events` blocks, so it must not run on a tokio worker.
///
/// Connectivity is tracked here purely by watching for `Disconnected`/`Reconnected`
/// among a source's own events — `Source` has no separate way to ask, by design
/// (see its trait docs) — and starts optimistically `true`: the only source this
/// runs against in production either starts connected or reports `Disconnected`
/// itself the moment it isn't (see `HidSource::poll`), and a source that starts
/// disconnected and never says so just costs one needless `IDLE_GUARD` sleep per
/// iteration instead of zero, which is not worth tracking more precisely for.
pub fn spawn(mut source: Box<dyn Source>) -> mpsc::Receiver<DeviceEvent> {
    // Bounded: if the consumer stalls, drop old motion rather than grow without limit.
    let (tx, rx) = mpsc::channel(256);
    std::thread::spawn(move || {
        let mut connected = true;
        loop {
            let events = source.poll();
            let produced_events = !events.is_empty();
            for ev in &events {
                match ev {
                    DeviceEvent::Disconnected => connected = false,
                    DeviceEvent::Reconnected => connected = true,
                    _ => {}
                }
            }
            for ev in events {
                match ev {
                    DeviceEvent::Motion { .. } => match tx.try_send(ev) {
                        Ok(()) => {}
                        // The consumer is behind. Drop this sample and keep going
                        // rather than block: a stale motion sample is worse than a
                        // missing one, and blocking here would stop `source.poll()`
                        // from running at all, which would stall `HidSource`'s
                        // reconnect/backoff state machine at exactly the moment
                        // something downstream is already unhealthy.
                        Err(mpsc::error::TrySendError::Full(_)) => {}
                        // The consumer is gone for good; stop the thread.
                        Err(mpsc::error::TrySendError::Closed(_)) => return,
                    },
                    // Every other variant is a state transition (`Disconnected` /
                    // `Reconnected`) or discrete user intent (`Button` /
                    // `ScanCode`), and dropping it silently is a real bug, not an
                    // acceptable degradation the way it is for `Motion`: losing a
                    // `Reconnected` leaves the consumer believing the device is
                    // still dead after a successful replug, and losing a `Button`
                    // makes a keypress vanish -- most likely exactly when a motion
                    // burst is saturating the channel, i.e. while the user is
                    // moving the puck with one hand and reaching for a key with
                    // the other. So retry against `Full` for a short, bounded
                    // window instead of dropping on the first attempt -- and
                    // bounded rather than unbounded so a genuinely wedged consumer
                    // still can't stall `source.poll()` (and with it `HidSource`'s
                    // own reconnect/backoff machine) forever.
                    _ => {
                        let deadline = Instant::now() + NON_MOTION_SEND_BUDGET;
                        loop {
                            match tx.try_send(ev) {
                                Ok(()) => break,
                                Err(mpsc::error::TrySendError::Closed(_)) => return,
                                Err(mpsc::error::TrySendError::Full(_)) => {
                                    if Instant::now() >= deadline {
                                        eprintln!(
                                            "device: dropping {ev:?} after waiting \
                                             {NON_MOTION_SEND_BUDGET:?} for a full channel; \
                                             the consumer is far behind"
                                        );
                                        break;
                                    }
                                    std::thread::sleep(NON_MOTION_RETRY_INTERVAL);
                                }
                            }
                        }
                    }
                }
            }
            if tx.is_closed() {
                return;
            }
            if let Some(delay) = idle_delay(produced_events, connected) {
                std::thread::sleep(delay);
            }
        }
    });
    rx
}

/// True if spacenavd holds the device. Running both produces doubled input, so the
/// daemon refuses to start rather than fight it.
pub fn spacenavd_running() -> bool {
    std::process::Command::new("pgrep")
        .arg("-x")
        .arg("spacenavd")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    /// A fake `HidTransport` for exercising `HidSource`'s reconnect/backoff
    /// state machine without a real device. `read` succeeds (returning a report
    /// that decodes to one motion event) while `healthy` is true, and fails
    /// otherwise — standing in for a device that has been unplugged.
    #[derive(Clone)]
    struct FakeTransport {
        healthy: Arc<AtomicBool>,
    }

    impl FakeTransport {
        fn new(healthy: Arc<AtomicBool>) -> Self {
            Self { healthy }
        }

        /// Build a `reopen` closure sharing this transport's `healthy` flag:
        /// reopening succeeds (producing a fresh, equally healthy transport)
        /// exactly when the device is currently present.
        fn reopener(healthy: Arc<AtomicBool>) -> Box<dyn FnMut() -> Result<FakeTransport> + Send> {
            Box::new(move || {
                if healthy.load(Ordering::SeqCst) {
                    Ok(FakeTransport::new(healthy.clone()))
                } else {
                    Err(crate::error::Error::Device("fake device absent".into()))
                }
            })
        }
    }

    impl HidTransport for FakeTransport {
        fn set_feature(&mut self, _data: &[u8]) -> spacemouse::Result<()> {
            Ok(())
        }

        fn get_feature(&mut self, _id: u8, buf: &mut [u8]) -> spacemouse::Result<usize> {
            Ok(buf.len())
        }

        fn write_output(&mut self, _data: &[u8]) -> spacemouse::Result<()> {
            Ok(())
        }

        fn read(&mut self, buf: &mut [u8]) -> spacemouse::Result<usize> {
            if !self.healthy.load(Ordering::SeqCst) {
                return Err(spacemouse::Error::DeviceNotFound);
            }
            // A report that `Decoder` turns into exactly one Motion event (see
            // `drains_queued_reports_in_order` in `spacemouse::input::stream`).
            let report: [u8; 13] = [0x01, 0xf6, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0];
            let n = report.len().min(buf.len());
            buf[..n].copy_from_slice(&report[..n]);
            Ok(n)
        }
    }

    #[test]
    fn a_scripted_source_yields_its_frames_in_order_then_stops() {
        let mut s = ScriptedSource::new(vec![
            vec![DeviceEvent::Motion { x: 10, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }],
            vec![DeviceEvent::Button { v3dk: 14, pressed: true }],
            vec![],
        ]);
        assert_eq!(
            s.poll(),
            vec![DeviceEvent::Motion { x: 10, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }]
        );
        assert_eq!(s.poll(), vec![DeviceEvent::Button { v3dk: 14, pressed: true }]);
        assert!(s.poll().is_empty());
        assert!(s.poll().is_empty(), "an exhausted source must keep answering");
    }

    /// F6/Part 1 regression: the bug that pinned the whole pipeline to 50 Hz was an
    /// unconditional sleep after *every* iteration of `spawn`'s loop, including ones
    /// that had just produced real motion. `idle_delay` is the pure heart of the fix,
    /// so this pins its truth table directly rather than only through `spawn` end to
    /// end: producing events must never sleep, regardless of connectivity.
    #[test]
    fn producing_events_never_sleeps_connected_or_not() {
        assert_eq!(idle_delay(true, true), None, "connected + events must not sleep");
        assert_eq!(idle_delay(true, false), None, "disconnected + events must not sleep");
    }

    #[test]
    fn a_disconnected_empty_iteration_does_not_sleep_here_either() {
        // `HidSource::poll` already slept its own growing backoff before returning
        // empty; sleeping again in `spawn`'s loop on top of that would just double it.
        assert_eq!(idle_delay(false, false), None);
    }

    #[test]
    fn a_connected_empty_iteration_gets_the_short_idle_guard_not_the_old_cap() {
        assert_eq!(idle_delay(false, true), Some(IDLE_GUARD));
        assert!(
            IDLE_GUARD < Duration::from_millis(20),
            "the guard must be far shorter than the old 20 ms POLL_TIMEOUT: {IDLE_GUARD:?}"
        );
    }

    #[test]
    fn a_drop_surfaces_as_an_event_not_an_error() {
        // The Source contract has no error channel at all; this test documents that
        // by construction. If `poll` ever returns Result, this stops compiling.
        let mut s = ScriptedSource::new(vec![
            vec![DeviceEvent::Disconnected],
            vec![DeviceEvent::Reconnected],
        ]);
        let first: Vec<DeviceEvent> = s.poll();
        assert_eq!(first, vec![DeviceEvent::Disconnected]);
        assert_eq!(s.poll(), vec![DeviceEvent::Reconnected]);
    }

    #[test]
    fn motion_maps_from_the_spacemouse_event_type() {
        let ev = spacemouse::input::Event::Motion { x: 1, y: 2, z: 3, rx: 4, ry: 5, rz: 6 };
        assert_eq!(
            DeviceEvent::from_spacemouse(&ev),
            Some(DeviceEvent::Motion { x: 1, y: 2, z: 3, rx: 4, ry: 5, rz: 6 })
        );
    }

    #[test]
    fn buttons_and_scancodes_map_across() {
        let b = spacemouse::input::Event::Button {
            usage: 1,
            v3dk: 14,
            name: None,
            pressed: true,
        };
        assert_eq!(
            DeviceEvent::from_spacemouse(&b),
            Some(DeviceEvent::Button { v3dk: 14, pressed: true })
        );
        let s = spacemouse::input::Event::ScanCode { code: 0x2C, extended: true };
        assert_eq!(
            DeviceEvent::from_spacemouse(&s),
            Some(DeviceEvent::ScanCode { code: 0x2C })
        );
    }

    #[test]
    fn backoff_is_capped_and_monotonic() {
        let mut d = std::time::Duration::from_millis(0);
        let mut prev = std::time::Duration::from_millis(0);
        for _ in 0..20 {
            d = next_backoff(d);
            assert!(d >= prev, "backoff went backwards");
            assert!(d <= MAX_BACKOFF, "backoff exceeded the cap: {d:?}");
            prev = d;
        }
        assert_eq!(d, MAX_BACKOFF, "backoff never reached its cap");
    }

    #[tokio::test]
    async fn spawn_forwards_events_over_a_channel() {
        let s = ScriptedSource::new(vec![
            vec![DeviceEvent::Motion { x: 7, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }],
            vec![DeviceEvent::Button { v3dk: 20, pressed: false }],
        ]);
        let mut rx = spawn(Box::new(s));
        assert_eq!(
            rx.recv().await,
            Some(DeviceEvent::Motion { x: 7, y: 0, z: 0, rx: 0, ry: 0, rz: 0 })
        );
        assert_eq!(
            rx.recv().await,
            Some(DeviceEvent::Button { v3dk: 20, pressed: false })
        );
    }

    #[tokio::test]
    async fn a_full_channel_drops_events_instead_of_blocking_the_device_thread() {
        // `spawn`'s channel capacity is 256; this single frame is nearly 4x that, so
        // the device thread's `try_send` calls will hit `Full` well before the frame
        // is exhausted. A distinct sentinel frame follows. If `spawn` ever went back
        // to a blocking send for *every* event (or, worse, treated `Full` as fatal
        // and returned), the device thread would either wedge on the overflow or
        // exit early, and the sentinel would never arrive — this fails via the
        // timeout below, or via the first assertion if the channel closes early
        // instead of hanging.
        //
        // The second assertion is the other half of the policy: `Motion` must still
        // be dropped on overflow rather than retried/blocked like the sentinel is,
        // or the throughput fix `IDLE_GUARD` exists for would be silently undone.
        let burst: Vec<DeviceEvent> = (0..1000)
            .map(|i| DeviceEvent::Motion { x: i as i16, y: 0, z: 0, rx: 0, ry: 0, rz: 0 })
            .collect();
        let sentinel = DeviceEvent::Reconnected;
        let s = ScriptedSource::new(vec![burst, vec![sentinel]]);
        let mut rx = spawn(Box::new(s));

        let mut motion_received = 0usize;
        let outcome = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match rx.recv().await {
                    Some(ev) if ev == sentinel => return true,
                    Some(DeviceEvent::Motion { .. }) => motion_received += 1,
                    Some(_) => continue,
                    None => return false, // channel closed before the sentinel arrived
                }
            }
        })
        .await;

        assert_eq!(
            outcome,
            Ok(true),
            "the device thread must survive a channel overflow without blocking or exiting"
        );
        assert!(
            motion_received < 1000,
            "expected some of the 1000 motion samples to be dropped by the overflow, but all \
             {motion_received} arrived — did Motion stop being dropped on Full?"
        );
    }

    /// The user-visible half of F/event-drop: a `Button` press is discrete user
    /// intent, not a resampleable value like `Motion`, so it must survive the same
    /// overflow that `Motion` is allowed to shed. Without the fix, a user pressing
    /// a key while also moving the puck (i.e. exactly when the channel is likely to
    /// be saturated) could have their keypress silently vanish.
    #[tokio::test]
    async fn a_button_event_survives_a_full_channel_overflow() {
        let burst: Vec<DeviceEvent> = (0..1000)
            .map(|i| DeviceEvent::Motion { x: i as i16, y: 0, z: 0, rx: 0, ry: 0, rz: 0 })
            .collect();
        let button = DeviceEvent::Button { v3dk: 14, pressed: true };
        let s = ScriptedSource::new(vec![burst, vec![button]]);
        let mut rx = spawn(Box::new(s));

        let outcome = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match rx.recv().await {
                    Some(ev) if ev == button => return true,
                    Some(_) => continue,
                    None => return false, // channel closed before the button arrived
                }
            }
        })
        .await;

        assert_eq!(
            outcome,
            Ok(true),
            "a Button event must survive a channel overflow rather than being dropped like Motion"
        );
    }

    /// F3: the headline resilience property — unplug, then replug, without
    /// dropping the WAMP session — exercised end to end against `HidSource`
    /// itself (not just `next_backoff` or `ScriptedSource`) via a fake
    /// transport: healthy reads, then a drop (exactly one `Disconnected`),
    /// then backing off rather than spinning while the device stays absent,
    /// then a `Reconnected` and normal events resuming once it comes back.
    #[test]
    fn hid_source_reconnect_state_machine() {
        let healthy = Arc::new(AtomicBool::new(true));
        let mut s: HidSource<FakeTransport> = HidSource::with_transport(
            FakeTransport::new(healthy.clone()),
            FakeTransport::reopener(healthy.clone()),
        );

        // Healthy: reads succeed, nothing spurious is reported.
        for _ in 0..3 {
            let events = s.poll();
            assert!(
                events
                    .iter()
                    .all(|e| !matches!(e, DeviceEvent::Disconnected | DeviceEvent::Reconnected)),
                "healthy polling must not report a drop or a reconnect: {events:?}"
            );
        }

        // The transport starts failing (the puck is unplugged).
        healthy.store(false, Ordering::SeqCst);
        let dropped = s.poll();
        assert_eq!(
            dropped,
            vec![DeviceEvent::Disconnected],
            "a single Disconnected must be emitted on drop"
        );
        let backoff_after_drop = s.backoff;
        assert!(backoff_after_drop > Duration::ZERO, "backoff must start growing on drop");

        // Subsequent polls while still absent must back off rather than spin:
        // no repeated Disconnected, and the backoff keeps growing.
        let empty1 = s.poll();
        assert!(empty1.is_empty(), "Disconnected must not repeat while absent: {empty1:?}");
        assert!(s.backoff > backoff_after_drop, "backoff did not grow: spinning instead of backing off");
        let backoff_after_empty1 = s.backoff;

        let empty2 = s.poll();
        assert!(empty2.is_empty(), "Disconnected must not repeat while absent: {empty2:?}");
        assert!(s.backoff > backoff_after_empty1, "backoff stopped growing: spinning instead of backing off");

        // The transport recovers.
        healthy.store(true, Ordering::SeqCst);
        let recovered = s.poll();
        assert_eq!(
            recovered,
            vec![DeviceEvent::Reconnected],
            "must emit exactly one Reconnected on recovery"
        );
        assert_eq!(s.backoff, Duration::ZERO, "backoff must reset on reconnect");

        // Normal events resume.
        let events = s.poll();
        assert!(
            events.iter().any(|e| matches!(e, DeviceEvent::Motion { .. })),
            "motion events must resume after reconnecting: {events:?}"
        );
    }

    /// F4: an absent device at boot must never kill the daemon. A source built
    /// with `disconnected_with` (the generic twin of
    /// `HidSource::<HidRawDevice>::disconnected()`) must poll quietly — no
    /// spurious `Disconnected`, no panic — until a device appears, at which
    /// point `poll()`'s existing reconnect logic picks it up.
    #[test]
    fn a_source_starting_disconnected_is_quiet_until_a_device_appears() {
        let healthy = Arc::new(AtomicBool::new(false)); // no device at boot
        let mut s: HidSource<FakeTransport> =
            HidSource::disconnected_with(FakeTransport::reopener(healthy.clone()));

        for _ in 0..3 {
            let events = s.poll();
            assert!(
                events.is_empty(),
                "no device yet: polling must be quiet, not {events:?}"
            );
        }

        // The device appears.
        healthy.store(true, Ordering::SeqCst);
        let events = s.poll();
        assert_eq!(
            events,
            vec![DeviceEvent::Reconnected],
            "must notice the device once it appears"
        );

        let events = s.poll();
        assert!(
            events.iter().any(|e| matches!(e, DeviceEvent::Motion { .. })),
            "normal events must flow once connected: {events:?}"
        );
    }

    /// Confirms the exact constructor another agent's autostart wiring depends
    /// on — `HidSource::open().unwrap_or_else(|_| HidSource::disconnected())` —
    /// exists with this name and returns the `HidRawDevice` flavour. It must
    /// not touch a real device merely to construct (this machine has one at
    /// /dev/hidraw4, and no test may depend on that), so this only builds it;
    /// the reconnect/backoff behaviour itself is covered generically above via
    /// `HidSource<FakeTransport>`.
    #[test]
    fn disconnected_builds_the_hidraw_flavour_without_touching_a_device() {
        let _s: HidSource<HidRawDevice> = HidSource::disconnected();
    }
}
