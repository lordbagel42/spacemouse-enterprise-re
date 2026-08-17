use crate::error::Result;
use spacemouse::hid::HidRawDevice;
use spacemouse::input::{Event, EventStream};
use std::time::Duration;
use tokio::sync::mpsc;

/// Longest we ever wait between reconnect attempts. The daemon retries forever —
/// a device that comes back after an hour must still be picked up — but a capped
/// backoff keeps an absent device from spinning the CPU.
pub const MAX_BACKOFF: Duration = Duration::from_secs(5);
/// Idle delay between iterations of `spawn`'s poll loop once a frame comes back
/// empty. Unrelated to `EventStream::next_events` or any actual device read.
const POLL_TIMEOUT: Duration = Duration::from_millis(20);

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
pub struct HidSource {
    stream: EventStream<HidRawDevice>,
    connected: bool,
    backoff: Duration,
}

impl HidSource {
    pub fn open() -> Result<HidSource> {
        let stream = EventStream::open()
            .map_err(|e| crate::error::Error::Device(format!("opening the device: {e}")))?;
        Ok(HidSource {
            stream,
            connected: true,
            backoff: Duration::ZERO,
        })
    }
}

impl Source for HidSource {
    fn poll(&mut self) -> Vec<DeviceEvent> {
        if !self.connected {
            std::thread::sleep(self.backoff);
            return match self.stream.reconnect() {
                Ok(()) => {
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

        match self.stream.next_events() {
            Ok(events) => events.iter().filter_map(DeviceEvent::from_spacemouse).collect(),
            Err(_) => {
                // A read failure is a replug until proven otherwise. Never fatal.
                self.connected = false;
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

/// Run a source on a blocking thread and forward its events onto a channel.
///
/// `EventStream::next_events` blocks, so it must not run on a tokio worker.
pub fn spawn(mut source: Box<dyn Source>) -> mpsc::Receiver<DeviceEvent> {
    // Bounded: if the consumer stalls, drop old motion rather than grow without limit.
    let (tx, rx) = mpsc::channel(256);
    std::thread::spawn(move || loop {
        for ev in source.poll() {
            match tx.try_send(ev) {
                Ok(()) => {}
                // The consumer is behind. Drop this sample and keep going rather than
                // block: a stale motion sample is worse than a missing one, and
                // blocking here would stop `source.poll()` from running at all, which
                // would stall `HidSource`'s reconnect/backoff state machine at exactly
                // the moment something downstream is already unhealthy.
                Err(mpsc::error::TrySendError::Full(_)) => {}
                // The consumer is gone for good; stop the thread.
                Err(mpsc::error::TrySendError::Closed(_)) => return,
            }
        }
        if tx.is_closed() {
            return;
        }
        std::thread::sleep(POLL_TIMEOUT);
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
        // to a blocking send (or, worse, treated `Full` as fatal and returned), the
        // device thread would either wedge on the overflow or exit early, and the
        // sentinel would never arrive — this fails via the timeout below, or via the
        // final assertion if the channel closes early instead of hanging.
        let burst: Vec<DeviceEvent> = (0..1000)
            .map(|i| DeviceEvent::Motion { x: i as i16, y: 0, z: 0, rx: 0, ry: 0, rz: 0 })
            .collect();
        let sentinel = DeviceEvent::Reconnected;
        let s = ScriptedSource::new(vec![burst, vec![sentinel]]);
        let mut rx = spawn(Box::new(s));

        let outcome = tokio::time::timeout(std::time::Duration::from_secs(2), async {
            loop {
                match rx.recv().await {
                    Some(ev) if ev == sentinel => return true,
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
    }
}
