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
        let mut s = EventStream::<crate::hid::HidRawDevice>::open().unwrap();
        // Push the cap while this runs.
        for _ in 0..50 {
            let _ = s.next_events();
        }
    }
}
