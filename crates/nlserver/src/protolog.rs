use crate::error::Result;
use serde_json::{json, Value};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Which way a frame went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// From the browser to us.
    Rx,
    /// From us to the browser.
    Tx,
}

impl Direction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Direction::Rx => "rx",
            Direction::Tx => "tx",
        }
    }
}

/// Newline-delimited JSON capture of every frame, in both directions.
///
/// Deliberately verbatim. This log is the instrument Stage 2 reads to learn how
/// Onshape pushes its command catalogue and icons — a format that is documented
/// nowhere — so interpreting frames at capture time would throw away the answer.
pub struct ProtoLog {
    sink: Option<Box<dyn Write + Send>>,
}

impl ProtoLog {
    /// A log that discards everything. Costs one branch per frame.
    pub fn disabled() -> Self {
        Self { sink: None }
    }

    /// Append to `path`, creating it if needed.
    pub fn to_file(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let f = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(Self::to_writer(Box::new(f)))
    }

    pub fn to_writer(w: Box<dyn Write + Send>) -> Self {
        Self { sink: Some(w) }
    }

    pub fn is_enabled(&self) -> bool {
        self.sink.is_some()
    }

    fn now_micros() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_micros() as u64)
            .unwrap_or(0)
    }

    fn emit(&mut self, record: Value) {
        let Some(sink) = self.sink.as_mut() else {
            return;
        };
        // A failed log write must never take the session down with it.
        let mut line = match serde_json::to_string(&record) {
            Ok(s) => s,
            Err(_) => return,
        };
        line.push('\n');
        let _ = sink.write_all(line.as_bytes());
        let _ = sink.flush();
    }

    /// Record one wire frame, exactly as it appeared.
    pub fn record(&mut self, dir: Direction, conn: &str, frame: &Value) {
        if self.sink.is_none() {
            return;
        }
        self.emit(json!({
            "t": Self::now_micros(),
            "dir": dir.as_str(),
            "conn": conn,
            "frame": frame,
        }));
    }

    /// Record something that is not a frame — a replug, a timeout, a refusal.
    pub fn note(&mut self, conn: &str, text: &str) {
        if self.sink.is_none() {
            return;
        }
        self.emit(json!({
            "t": Self::now_micros(),
            "dir": "note",
            "conn": conn,
            "text": text,
        }));
    }
}

impl std::fmt::Debug for ProtoLog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProtoLog")
            .field("enabled", &self.sink.is_some())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    /// A writer that keeps everything in memory so tests can read it back.
    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Shared {
        fn text(&self) -> String {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
        }
    }

    #[test]
    fn records_one_line_per_frame_in_order() {
        let sink = Shared::default();
        let mut log = ProtoLog::to_writer(Box::new(sink.clone()));
        log.record(Direction::Rx, "c1", &json!([2, "a", "3dx_rpc:create"]));
        log.record(Direction::Tx, "c1", &json!([3, "a", {"connexion": "Q"}]));

        let text = sink.text();
        let lines: Vec<&str> = text.trim_end().split('\n').collect();
        assert_eq!(lines.len(), 2, "got: {text}");

        let first: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(first["dir"], json!("rx"));
        assert_eq!(first["conn"], json!("c1"));
        assert_eq!(first["frame"], json!([2, "a", "3dx_rpc:create"]));
        assert!(first["t"].is_u64(), "missing timestamp");

        let second: serde_json::Value = serde_json::from_str(lines[1]).unwrap();
        assert_eq!(second["dir"], json!("tx"));
    }

    #[test]
    fn the_frame_is_preserved_exactly() {
        let sink = Shared::default();
        let mut log = ProtoLog::to_writer(Box::new(sink.clone()));
        // An unknown-shaped frame, of the kind Stage 2 is hunting for.
        let odd = json!([2, "z", "self:update", "", "commands.tree",
                        {"actionSets": [{"id": "Part Studio", "icons": ["PHN2Zz4="]}]}]);
        log.record(Direction::Rx, "c1", &odd);
        let line: serde_json::Value =
            serde_json::from_str(sink.text().trim_end()).unwrap();
        assert_eq!(line["frame"], odd, "frame was not preserved verbatim");
    }

    #[test]
    fn a_disabled_log_writes_nothing_and_does_not_error() {
        let mut log = ProtoLog::disabled();
        log.record(Direction::Rx, "c1", &json!([1, 2, 3]));
        log.note("c1", "still fine");
    }

    #[test]
    fn notes_are_distinguishable_from_frames() {
        let sink = Shared::default();
        let mut log = ProtoLog::to_writer(Box::new(sink.clone()));
        log.note("c1", "device replugged");
        let line: serde_json::Value =
            serde_json::from_str(sink.text().trim_end()).unwrap();
        assert_eq!(line["dir"], json!("note"));
        assert_eq!(line["text"], json!("device replugged"));
        assert!(line.get("frame").is_none());
    }

    #[test]
    fn writes_to_a_real_file() {
        let dir = std::env::temp_dir().join(format!("protolog-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("frames.ndjson");
        {
            let mut log = ProtoLog::to_file(&path).unwrap();
            log.record(Direction::Tx, "c1", &json!([0, "sid", 1, "smnld"]));
        }
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"dir\":\"tx\""), "got: {text}");
        std::fs::remove_dir_all(&dir).ok();
    }
}
