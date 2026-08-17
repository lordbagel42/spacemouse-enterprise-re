use std::collections::BTreeMap;

use crate::config::Config;
use crate::error::Result;
use crate::hid::HidTransport;

/// Reports that answer a read, with their data length in bytes.
pub const READABLE_REPORTS: [(u8, usize); 8] = [
    (0x06, 1),
    (0x08, 7),
    (0x09, 7),
    (0x0A, 7),
    (0x13, 1),
    (0x14, 4),
    (0x15, 1),
    (0x1A, 7),
];

/// Reports that accept a write but never answer a read, and whose effect is unknown.
/// One of these is suspected to trigger the sensor calibration the vendor's Windows
/// application exposes. Because they cannot be read back, a change to them cannot be
/// undone from the host.
pub const WRITE_ONLY_UNKNOWN: [u8; 4] = [0x05, 0x07, 0x0b, 0x19];

/// Reports that can be read *and* written, and are therefore restorable.
const RESTORABLE: [u8; 2] = [0x14, 0x15];

/// Proof the caller has read the risk. The field is private, so the only way to
/// obtain one is to call the constructor by its full name.
///
/// The tuple field cannot be constructed from outside the crate:
///
/// ```compile_fail
/// let ack = spacemouse::raw::RiskAcknowledged(());
/// ```
///
/// The supported path compiles and constructs the token without touching hardware:
///
/// ```
/// let _ack = spacemouse::raw::RiskAcknowledged::i_understand_this_may_permanently_alter_the_device();
/// ```
pub struct RiskAcknowledged(());

impl RiskAcknowledged {
    /// Reports 0x05, 0x07, 0x0B and 0x19 are write-only and unidentified. One may
    /// trigger sensor calibration; any may alter factory calibration irreversibly.
    /// Write-only reports cannot be read back, so there is no restore path.
    #[allow(clippy::self_named_constructors)]
    pub fn i_understand_this_may_permanently_alter_the_device() -> Self {
        Self(())
    }
}

/// Every readable report, captured as a before/after reference point.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Snapshot {
    pub reports: BTreeMap<u8, Vec<u8>>,
}

impl Snapshot {
    /// Report IDs whose contents differ between two snapshots.
    pub fn diff(&self, other: &Snapshot) -> Vec<u8> {
        let mut changed = Vec::new();
        for (id, before) in &self.reports {
            if other.reports.get(id) != Some(before) {
                changed.push(*id);
            }
        }
        changed
    }
}

/// What `restore` actually managed to put back.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct RestoreReport {
    pub restored: Vec<u8>,
    /// Present in the snapshot but not writable — reported rather than silently skipped.
    pub unrestorable: Vec<u8>,
}

pub struct RawAccess<'a, T: HidTransport> {
    pub(crate) config: &'a mut Config<T>,
}

impl<T: HidTransport> RawAccess<'_, T> {
    pub fn get_feature(&mut self, id: u8, len: usize) -> Result<Vec<u8>> {
        let mut buf = vec![0u8; len + 1];
        self.config.transport_mut().get_feature(id, &mut buf)?;
        Ok(buf[1..].to_vec())
    }

    pub fn set_feature(&mut self, id: u8, data: &[u8]) -> Result<()> {
        let mut msg = Vec::with_capacity(data.len() + 1);
        msg.push(id);
        msg.extend_from_slice(data);
        self.config.transport_mut().set_feature(&msg)
    }

    pub fn send_output(&mut self, id: u8, data: &[u8]) -> Result<()> {
        let mut msg = Vec::with_capacity(data.len() + 1);
        msg.push(id);
        msg.extend_from_slice(data);
        self.config.transport_mut().write_output(&msg)
    }

    pub fn snapshot(&mut self) -> Result<Snapshot> {
        let mut reports = BTreeMap::new();
        for (id, len) in READABLE_REPORTS {
            if let Ok(data) = self.get_feature(id, len) {
                reports.insert(id, data);
            }
        }
        Ok(Snapshot { reports })
    }

    pub fn restore(&mut self, s: &Snapshot) -> Result<RestoreReport> {
        let mut report = RestoreReport::default();
        for (id, data) in &s.reports {
            if RESTORABLE.contains(id) {
                self.set_feature(*id, data)?;
                report.restored.push(*id);
            } else {
                report.unrestorable.push(*id);
            }
        }
        Ok(report)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::hid::MockHid;

    fn ack() -> RiskAcknowledged {
        RiskAcknowledged::i_understand_this_may_permanently_alter_the_device()
    }

    #[test]
    fn snapshot_reads_every_readable_report() {
        let mut c = Config::new(MockHid::new());
        let snap = c.raw(ack()).snapshot().unwrap();
        for (id, _) in READABLE_REPORTS {
            assert!(snap.reports.contains_key(&id), "missing report 0x{id:02x}");
        }
    }

    #[test]
    fn restore_rewrites_read_write_reports_and_names_the_rest() {
        let mut c = Config::new(MockHid::new());
        let mut snap = Snapshot::default();
        snap.reports.insert(0x14, vec![0xfc, 0xff, 0x07, 0x1c]);
        snap.reports.insert(0x15, vec![0x64]);
        snap.reports.insert(0x08, vec![0; 7]); // read-only, cannot be restored

        let report = c.raw(ack()).restore(&snap).unwrap();
        assert_eq!(report.restored, vec![0x14, 0x15]);
        assert_eq!(report.unrestorable, vec![0x08]);
        assert_eq!(
            c.transport_mut().writes,
            vec![vec![0x14, 0xfc, 0xff, 0x07, 0x1c], vec![0x15, 0x64]]
        );
    }

    #[test]
    fn set_feature_prefixes_the_report_id() {
        let mut c = Config::new(MockHid::new());
        c.raw(ack()).set_feature(0x0b, &[0x01]).unwrap();
        assert_eq!(c.transport_mut().writes, vec![vec![0x0b, 0x01]]);
    }

    #[test]
    fn the_four_unidentified_reports_are_listed_for_the_calibration_hunt() {
        assert_eq!(WRITE_ONLY_UNKNOWN, [0x05, 0x07, 0x0b, 0x19]);
    }
}
