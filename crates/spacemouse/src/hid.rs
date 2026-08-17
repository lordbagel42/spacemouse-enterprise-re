use std::collections::{HashMap, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::Read;
use std::os::fd::{AsRawFd, RawFd};

use crate::error::{Error, Result};

/// The `HID_ID` line the kernel writes for `256f:c633`.
const HID_ID: &str = "HID_ID=0003:0000256F:0000C633";

/// Everything the HID side needs. A trait so configuration and input decoding can be
/// tested without a device.
pub trait HidTransport {
    fn set_feature(&mut self, data: &[u8]) -> Result<()>;
    /// Fills `buf` with the report ID followed by its data. Returns bytes read.
    fn get_feature(&mut self, id: u8, buf: &mut [u8]) -> Result<usize>;
    fn write_output(&mut self, data: &[u8]) -> Result<()>;
    fn read(&mut self, buf: &mut [u8]) -> Result<usize>;
}

pub fn uevent_matches(contents: &str) -> bool {
    contents.lines().any(|l| l.trim() == HID_ID)
}

/// The hidraw node number is not stable across a replug, so this rescans sysfs
/// rather than remembering a path.
pub fn find_hidraw_node() -> Result<String> {
    let dir = fs::read_dir("/sys/class/hidraw").map_err(Error::Hid)?;
    let mut names: Vec<String> = dir
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n.starts_with("hidraw"))
        .collect();
    names.sort();

    for name in names {
        let uevent = format!("/sys/class/hidraw/{name}/device/uevent");
        if let Ok(text) = fs::read_to_string(&uevent) {
            if uevent_matches(&text) {
                return Ok(format!("/dev/{name}"));
            }
        }
    }
    Err(Error::DeviceNotFound)
}

pub struct HidRawDevice {
    file: File,
    path: String,
}

impl HidRawDevice {
    pub fn open() -> Result<Self> {
        let path = find_hidraw_node()?;
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .open(&path)
            .map_err(Error::Hid)?;
        Ok(Self { file, path })
    }

    pub fn path(&self) -> &str {
        &self.path
    }
}

impl AsRawFd for HidRawDevice {
    /// Exposes the underlying fd so callers (and tests) can, for example, switch it to
    /// `O_NONBLOCK` with `fcntl` without this module needing to grow a bespoke API for it.
    /// Doing so affects only this one open file description, not `HidRawDevice::open`'s
    /// normal blocking behaviour for other handles.
    fn as_raw_fd(&self) -> RawFd {
        self.file.as_raw_fd()
    }
}

// hidraw ioctl encodings, from <linux/hidraw.h>.
const HIDIOCSFEATURE_DIR: u64 = 3; // _IOC_READ | _IOC_WRITE
const HIDIOCGFEATURE_DIR: u64 = 3;
const HIDRAW_IOC_MAGIC: u64 = b'H' as u64;

fn ioc(dir: u64, nr: u64, size: u64) -> u64 {
    (dir << 30) | (size << 16) | (HIDRAW_IOC_MAGIC << 8) | nr
}

impl HidTransport for HidRawDevice {
    fn set_feature(&mut self, data: &[u8]) -> Result<()> {
        let req = ioc(HIDIOCSFEATURE_DIR, 0x06, data.len() as u64);
        let rc = unsafe { libc::ioctl(self.file.as_raw_fd(), req, data.as_ptr()) };
        if rc < 0 {
            return Err(Error::Hid(std::io::Error::last_os_error()));
        }
        Ok(())
    }

    fn get_feature(&mut self, id: u8, buf: &mut [u8]) -> Result<usize> {
        buf.fill(0);
        buf[0] = id;
        let req = ioc(HIDIOCGFEATURE_DIR, 0x07, buf.len() as u64);
        let rc = unsafe { libc::ioctl(self.file.as_raw_fd(), req, buf.as_mut_ptr()) };
        if rc < 0 {
            return Err(Error::Hid(std::io::Error::last_os_error()));
        }
        Ok(rc as usize)
    }

    fn write_output(&mut self, data: &[u8]) -> Result<()> {
        use std::io::Write;
        self.file.write_all(data).map_err(Error::Hid)
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        Read::read(&mut self.file, buf).map_err(Error::Hid)
    }
}

/// Test double. Public but hidden so integration tests and the raw-report journal
/// tests can use it.
#[doc(hidden)]
#[derive(Debug, Default)]
pub struct MockHid {
    pub writes: Vec<Vec<u8>>,
    pub outputs: Vec<Vec<u8>>,
    pub feature_responses: HashMap<u8, Vec<u8>>,
    pub reads: VecDeque<Vec<u8>>,
}

impl MockHid {
    pub fn new() -> Self {
        Self::default()
    }
}

impl HidTransport for MockHid {
    fn set_feature(&mut self, data: &[u8]) -> Result<()> {
        self.writes.push(data.to_vec());
        Ok(())
    }

    fn get_feature(&mut self, id: u8, buf: &mut [u8]) -> Result<usize> {
        buf.fill(0);
        buf[0] = id;
        if let Some(data) = self.feature_responses.get(&id) {
            let n = data.len().min(buf.len() - 1);
            buf[1..1 + n].copy_from_slice(&data[..n]);
        }
        Ok(buf.len())
    }

    fn write_output(&mut self, data: &[u8]) -> Result<()> {
        self.outputs.push(data.to_vec());
        Ok(())
    }

    fn read(&mut self, buf: &mut [u8]) -> Result<usize> {
        match self.reads.pop_front() {
            Some(r) => {
                let n = r.len().min(buf.len());
                buf[..n].copy_from_slice(&r[..n]);
                Ok(n)
            }
            None => Ok(0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_our_device_in_a_uevent_file() {
        let ours = "DRIVER=hid-generic\n\
                    HID_ID=0003:0000256F:0000C633\n\
                    HID_NAME=3Dconnexion SpaceMouse Enterprise\n";
        assert!(uevent_matches(ours));
    }

    #[test]
    fn ignores_other_devices() {
        let other = "DRIVER=hid-generic\n\
                     HID_ID=0003:00001532:000000B4\n\
                     HID_NAME=Razer Naga\n";
        assert!(!uevent_matches(other));
    }

    #[test]
    fn mock_hid_records_feature_writes_verbatim() {
        let mut m = MockHid::new();
        m.set_feature(&[0x11, 0x64]).unwrap();
        assert_eq!(m.writes, vec![vec![0x11, 0x64]]);
    }

    #[test]
    fn mock_hid_returns_canned_feature_reads() {
        let mut m = MockHid::new();
        m.feature_responses
            .insert(0x08, vec![0x4b, 0x00, 0x01, 0x07, 0xb8, 0x12, 0xc5]);
        let mut buf = [0u8; 8];
        let n = m.get_feature(0x08, &mut buf).unwrap();
        assert_eq!(n, 8);
        assert_eq!(&buf[1..8], &[0x4b, 0x00, 0x01, 0x07, 0xb8, 0x12, 0xc5]);
    }

    #[test]
    #[ignore = "requires the device"]
    fn reads_the_known_device_identity() {
        let mut dev = HidRawDevice::open().unwrap();
        let mut buf = [0u8; 8];
        dev.get_feature(0x08, &mut buf).unwrap();
        assert_eq!(&buf[1..8], &[0x4b, 0x00, 0x01, 0x07, 0xb8, 0x12, 0xc5]);
    }
}
