use std::thread;
use std::time::Duration;

use crate::error::Result;
use crate::hid::{HidRawDevice, HidTransport};
use crate::input::{Decoder, Event};

const REPORT_BUF: usize = 64;
const RECONNECT_INTERVAL: Duration = Duration::from_millis(300);

pub struct EventStream<T: HidTransport> {
    transport: T,
    decoder: Decoder,
}

impl<T: HidTransport> EventStream<T> {
    pub fn new(transport: T) -> Self {
        Self {
            transport,
            decoder: Decoder::new(),
        }
    }

    /// Read one report and decode it. A single report can yield several events —
    /// multiple buttons can change at once, and report 0x1C carries six slots.
    pub fn next_events(&mut self) -> Result<Vec<Event>> {
        let mut buf = [0u8; REPORT_BUF];
        let n = self.transport.read(&mut buf)?;
        if n == 0 {
            return Ok(Vec::new());
        }
        Ok(self.decoder.decode(&buf[..n]))
    }
}

impl EventStream<HidRawDevice> {
    pub fn open() -> Result<Self> {
        Ok(Self::new(HidRawDevice::open()?))
    }

    /// Block until the device reappears after a replug, then resume.
    ///
    /// Re-enumeration gives the node a new number, so this rescans sysfs rather than
    /// reopening the old path. Button state is discarded: what happened while the
    /// device was gone is unknowable.
    pub fn reconnect(&mut self) -> Result<()> {
        loop {
            match HidRawDevice::open() {
                Ok(dev) => {
                    self.transport = dev;
                    self.decoder.forget_button_state();
                    return Ok(());
                }
                Err(_) => thread::sleep(RECONNECT_INTERVAL),
            }
        }
    }

    pub fn path(&self) -> &str {
        self.transport.path()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hid::MockHid;

    #[test]
    fn drains_queued_reports_in_order() {
        let mut hid = MockHid::new();
        hid.reads
            .push_back(vec![0x01, 0xf6, 0xff, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        hid.reads.push_back(vec![0x03, 0x01, 0x00, 0x00, 0x00]);

        let mut s = EventStream::new(hid);
        assert!(matches!(
            s.next_events().unwrap()[0],
            Event::Motion { x: -10, .. }
        ));
        assert!(matches!(
            s.next_events().unwrap()[0],
            Event::Button { usage: 1, .. }
        ));
    }

    #[test]
    fn an_empty_read_yields_no_events_rather_than_blocking_forever() {
        let mut s = EventStream::new(MockHid::new());
        assert!(s.next_events().unwrap().is_empty());
    }

    #[test]
    #[ignore = "requires the device"]
    fn reads_live_reports() {
        // `read()` on hidraw BLOCKS until a report arrives. The original version of this
        // test called `next_events()` fifty times with nothing to stop each call from
        // blocking, so with nobody touching the puck it hung forever — it has cost real
        // wall-clock time twice.
        //
        // A "usually terminates" fix (e.g. just a short sleep and hoping) is not good
        // enough, so this switches the device's fd to `O_NONBLOCK` right after opening it
        // — for THIS one open file description only, via `HidRawDevice`'s `AsRawFd` impl;
        // `HidRawDevice::open()` itself is untouched and still blocks for every other
        // caller, which is what `smctl monitor` wants. With `O_NONBLOCK` set, a `read()`
        // with nothing queued returns `EWOULDBLOCK` immediately instead of blocking, so the
        // polling loop below is bounded by wall-clock time, not by hoping the device
        // produces data: it cannot hang no matter what the puck does.
        //
        // Push the cap while this runs to see it decode a real event; if nobody does,
        // the test still passes (that is expected — it must not require a human) but
        // says so on stdout instead of silently asserting nothing.
        use libc::{fcntl, F_GETFL, F_SETFL, O_NONBLOCK};
        use std::os::fd::AsRawFd;
        use std::time::{Duration, Instant};

        let mut s = EventStream::<crate::hid::HidRawDevice>::open().unwrap();
        let fd = s.transport.as_raw_fd();
        let flags = unsafe { fcntl(fd, F_GETFL) };
        assert!(flags >= 0, "F_GETFL on the hidraw fd failed");
        let rc = unsafe { fcntl(fd, F_SETFL, flags | O_NONBLOCK) };
        assert_eq!(rc, 0, "failed to set O_NONBLOCK on the hidraw fd");

        const DEADLINE: Duration = Duration::from_secs(5);
        let start = Instant::now();
        let mut saw_event = false;
        while start.elapsed() < DEADLINE {
            match s.next_events() {
                Ok(events) if !events.is_empty() => {
                    saw_event = true;
                    break;
                }
                Ok(_) => {} // a report decoded to zero events (e.g. an unchanged 0x1D)
                Err(crate::error::Error::Hid(ref e))
                    if e.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(e) => panic!("unexpected error reading from hidraw: {e}"),
            }
            thread::sleep(Duration::from_millis(20));
        }

        if saw_event {
            println!("reads_live_reports: decoded at least one live event");
        } else {
            println!(
                "reads_live_reports: no input observed in {:?} (nobody touched the device) — \
                 passing by design, since this test must not require a human",
                DEADLINE
            );
        }
    }
}
