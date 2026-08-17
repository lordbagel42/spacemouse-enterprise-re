//! Per-ActionSet key bindings: which Onshape command id a V3DK slot runs.
//!
//! `bindings.toml` is written by hand or by the `smconf` configurator, and read here.
//! Top-level tables are Onshape ActionSets (`Default`, `Assembly`, ...); the panel's
//! contents change with them, mirroring how the Windows driver's button banks work.
//!
//! The daemon polls the file's mtime (see `BindingsFile::poll`) rather than watching it,
//! so a separate process can rewrite it and the panel follows within about a second with
//! no restart. The one property that matters more than any other: a malformed or
//! half-written file must never blank the panel. `poll` always keeps the last good
//! `Bindings` on a parse failure and reports the error instead of applying it.

use crate::error::{Error, Result};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// `action_set -> (v3dk slot -> Onshape command id)`.
///
/// Both levels are `BTreeMap`s so iteration (and therefore `to_toml`'s output) is always
/// in sorted order, keeping the file diffable and stable across saves that change nothing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Bindings(BTreeMap<String, BTreeMap<String, String>>);

impl Bindings {
    /// No bindings at all — the state before any file has ever loaded successfully.
    pub fn empty() -> Bindings {
        Bindings::default()
    }

    /// Parse the documented shape:
    ///
    /// ```toml
    /// [Assembly]
    /// V3DK_1 = "extrude"
    /// V3DK_2 = "revolve"
    ///
    /// [Default]
    /// V3DK_1 = "extrude"
    /// ```
    ///
    /// Any top-level table is accepted as an ActionSet name, including ones this session's
    /// Onshape catalogue has not mentioned yet — they are data, not validated against
    /// anything else in this module.
    pub fn parse(toml_str: &str) -> Result<Bindings> {
        toml::from_str::<BTreeMap<String, BTreeMap<String, String>>>(toml_str)
            .map(Bindings)
            .map_err(|e| Error::Protocol(format!("bindings.toml: {e}")))
    }

    /// Serialise back to the same TOML shape `parse` accepts. ActionSets and, within each,
    /// slots are emitted in sorted order (a property of the underlying `BTreeMap`s), so
    /// repeated saves of unchanged content produce byte-identical files.
    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(&self.0).unwrap_or_default()
    }

    /// The command id bound to `v3dk` under `action_set`, if any.
    pub fn get(&self, action_set: &str, v3dk: &str) -> Option<&str> {
        self.0.get(action_set)?.get(v3dk).map(String::as_str)
    }

    /// Bind `v3dk` under `action_set` to `command_id`, creating the ActionSet table if
    /// this is its first binding.
    pub fn set(&mut self, action_set: &str, v3dk: &str, command_id: &str) {
        self.0
            .entry(action_set.to_string())
            .or_default()
            .insert(v3dk.to_string(), command_id.to_string());
    }

    /// Remove the binding for `v3dk` under `action_set`, if it exists. A no-op if either
    /// the ActionSet or the slot is unknown.
    pub fn clear(&mut self, action_set: &str, v3dk: &str) {
        if let Some(slots) = self.0.get_mut(action_set) {
            slots.remove(v3dk);
        }
    }

    /// All known ActionSet names, sorted.
    pub fn action_sets(&self) -> Vec<&str> {
        self.0.keys().map(String::as_str).collect()
    }
}

/// Stat `path`'s mtime. `Ok(None)` means the file does not exist, which is not an error —
/// callers treat it as "no bindings configured yet".
fn stat_mtime(path: &Path) -> std::io::Result<Option<SystemTime>> {
    match fs::metadata(path) {
        Ok(meta) => meta.modified().map(Some),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e),
    }
}

/// A `bindings.toml` on disk, hot-reloaded by mtime polling: `notify` is a `9.0.0-rc`
/// prerelease and one file checked once a second is adequate without it.
pub struct BindingsFile {
    path: PathBuf,
    mtime: Option<SystemTime>,
    bindings: Bindings,
}

impl BindingsFile {
    /// Track `path`. Nothing is read yet; call `poll` to load the initial state.
    pub fn new(path: PathBuf) -> BindingsFile {
        BindingsFile {
            path,
            mtime: None,
            bindings: Bindings::empty(),
        }
    }

    /// `$XDG_CONFIG_HOME/smnld/bindings.toml`, falling back to `~/.config/smnld/bindings.toml`.
    pub fn default_path() -> PathBuf {
        let config_home = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| {
                let home = std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."));
                home.join(".config")
            });
        config_home.join("smnld").join("bindings.toml")
    }

    /// Re-read the file if its mtime changed since the last successful check.
    ///
    /// Returns `(changed, error)`: `changed` is true only when the parsed bindings differ
    /// from what was already loaded. A missing file is not an error — it yields empty
    /// bindings. A parse error on an existing file leaves the previous good bindings
    /// completely untouched and is reported as `Some(message)`; it is never fatal.
    pub fn poll(&mut self) -> (bool, Option<String>) {
        let mtime = match stat_mtime(&self.path) {
            Ok(m) => m,
            Err(e) => return (false, Some(Error::Io(e).to_string())),
        };

        let new_mtime = match mtime {
            None => {
                let had_bindings = self.bindings != Bindings::empty();
                self.bindings = Bindings::empty();
                self.mtime = None;
                return (had_bindings, None);
            }
            Some(t) => t,
        };

        if self.mtime == Some(new_mtime) {
            return (false, None);
        }

        let contents = match fs::read_to_string(&self.path) {
            Ok(c) => c,
            Err(e) => return (false, Some(Error::Io(e).to_string())),
        };

        // We have now observed this version of the file, good or bad. Recording the
        // mtime here means a persistently-broken file is reported once, not every tick.
        self.mtime = Some(new_mtime);

        match Bindings::parse(&contents) {
            Ok(b) => {
                let changed = b != self.bindings;
                self.bindings = b;
                (changed, None)
            }
            Err(e) => (false, Some(e.to_string())),
        }
    }

    /// The last successfully loaded bindings (or `Bindings::empty()` if none has loaded yet).
    pub fn current(&self) -> &Bindings {
        &self.bindings
    }

    /// Write `b` to disk atomically (write a sibling `.tmp` file, then rename over the
    /// target) so a reader — including our own next `poll` — never observes a partial
    /// file, and adopt `b` as the current bindings.
    pub fn save(&mut self, b: &Bindings) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent)?;
            }
        }

        let tmp_path = {
            let mut s = self.path.as_os_str().to_owned();
            s.push(".tmp");
            PathBuf::from(s)
        };
        fs::write(&tmp_path, b.to_toml())?;
        fs::rename(&tmp_path, &self.path)?;

        self.bindings = b.clone();
        self.mtime = stat_mtime(&self.path).ok().flatten();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs::{File, FileTimes};
    use std::time::Duration;

    const GOOD_1: &str = "[Assembly]\nV3DK_1 = \"extrude\"\nV3DK_2 = \"revolve\"\n\n[Default]\nV3DK_1 = \"extrude\"\n";
    const GOOD_2: &str = "[Assembly]\nV3DK_1 = \"revolve\"\n";
    const MALFORMED: &str = "[Assembly\nV3DK_1 = \"extrude\"\n";

    /// A private scratch directory under the process's own subtree of the system temp
    /// dir, named by pid and a per-test tag so concurrently-running tests never collide.
    /// Never the real `default_path()`.
    fn scratch_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "nlserver-bindings-test-{}-{tag}",
            std::process::id()
        ));
        fs::create_dir_all(&dir).expect("create scratch dir");
        dir
    }

    /// Move `path`'s mtime forward by `by`, deterministically, with no reliance on
    /// filesystem timestamp resolution or wall-clock sleeps.
    fn advance_mtime(path: &Path, by: Duration) {
        let file = File::options()
            .write(true)
            .open(path)
            .expect("open for mtime set");
        let current = file
            .metadata()
            .expect("stat")
            .modified()
            .expect("mtime supported");
        let times = FileTimes::new().set_modified(current + by);
        file.set_times(times).expect("set mtime");
    }

    #[test]
    fn parses_the_documented_shape() {
        let b = Bindings::parse(GOOD_1).expect("parse");
        assert_eq!(b.get("Assembly", "V3DK_1"), Some("extrude"));
        assert_eq!(b.get("Assembly", "V3DK_2"), Some("revolve"));
        assert_eq!(b.get("Default", "V3DK_1"), Some("extrude"));
        assert_eq!(b.get("Default", "V3DK_2"), None);
        assert_eq!(b.get("NoSuchSet", "V3DK_1"), None);
    }

    #[test]
    fn to_toml_round_trips_through_parse() {
        let b = Bindings::parse(GOOD_1).expect("parse");
        let s = b.to_toml();
        let b2 = Bindings::parse(&s).expect("reparse");
        assert_eq!(b, b2, "round trip through to_toml changed the bindings");
    }

    #[test]
    fn set_get_clear_round_trip_in_memory() {
        let mut b = Bindings::empty();
        assert_eq!(b.get("Assembly", "V3DK_1"), None);

        b.set("Assembly", "V3DK_1", "extrude");
        assert_eq!(b.get("Assembly", "V3DK_1"), Some("extrude"));

        b.clear("Assembly", "V3DK_1");
        assert_eq!(b.get("Assembly", "V3DK_1"), None);

        // Clearing an absent ActionSet or slot must not panic.
        b.clear("NoSuchSet", "V3DK_9");

        // A binding survives clearing an unrelated one, and to_toml stays parseable
        // even with an emptied-out ActionSet table left behind.
        b.set("Assembly", "V3DK_1", "extrude");
        b.set("Assembly", "V3DK_2", "revolve");
        b.clear("Assembly", "V3DK_2");
        assert_eq!(b.get("Assembly", "V3DK_1"), Some("extrude"));
        assert_eq!(b.get("Assembly", "V3DK_2"), None);
        let reparsed = Bindings::parse(&b.to_toml()).expect("reparse after clear");
        assert_eq!(reparsed.get("Assembly", "V3DK_1"), Some("extrude"));
    }

    #[test]
    fn unknown_action_set_is_retained_not_dropped() {
        let src = "[Sketch]\nV3DK_1 = \"line\"\n\n[Assembly]\nV3DK_2 = \"revolve\"\n";
        let mut b = Bindings::parse(src).expect("parse");
        let mut sets = b.action_sets();
        sets.sort_unstable();
        assert_eq!(sets, vec!["Assembly", "Sketch"]);

        // Editing one ActionSet must not disturb a set this session never touched.
        b.set("Assembly", "V3DK_1", "extrude");
        assert_eq!(b.get("Sketch", "V3DK_1"), Some("line"));

        let reparsed = Bindings::parse(&b.to_toml()).expect("reparse");
        assert_eq!(reparsed.get("Sketch", "V3DK_1"), Some("line"));
    }

    #[test]
    fn to_toml_output_is_sorted_actionsets_then_slots() {
        let mut b = Bindings::empty();
        b.set("B", "V3DK_2", "y");
        b.set("B", "V3DK_1", "x");
        b.set("A", "V3DK_1", "z");

        let s = b.to_toml();
        let pos_a = s.find("[A]").expect("has [A]");
        let pos_b = s.find("[B]").expect("has [B]");
        assert!(pos_a < pos_b, "ActionSets are not sorted:\n{s}");

        let after_b = &s[pos_b..];
        let pos_1 = after_b.find("V3DK_1").expect("has V3DK_1");
        let pos_2 = after_b.find("V3DK_2").expect("has V3DK_2");
        assert!(pos_1 < pos_2, "slots within an ActionSet are not sorted:\n{s}");
    }

    #[test]
    fn malformed_toml_is_rejected_without_panicking() {
        assert!(Bindings::parse(MALFORMED).is_err());
        assert!(Bindings::parse("").is_ok(), "an empty file is zero ActionSets, not an error");
    }

    #[test]
    fn missing_file_is_not_an_error() {
        let dir = scratch_dir("missing");
        let path = dir.join("bindings.toml"); // never created
        let mut bf = BindingsFile::new(path);

        let (changed, err) = bf.poll();
        assert!(!changed);
        assert!(err.is_none());
        assert!(bf.current().action_sets().is_empty());

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn poll_returns_false_when_nothing_changed() {
        let dir = scratch_dir("no-change");
        let path = dir.join("bindings.toml");
        fs::write(&path, GOOD_1).expect("write");
        let mut bf = BindingsFile::new(path);

        let (first, err) = bf.poll();
        assert!(first, "first successful load should report a change");
        assert!(err.is_none());

        let (second, err) = bf.poll();
        assert!(!second, "polling again with no edit must report no change");
        assert!(err.is_none());

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn poll_returns_true_after_a_real_edit() {
        let dir = scratch_dir("real-edit");
        let path = dir.join("bindings.toml");
        fs::write(&path, GOOD_1).expect("write v1");
        let mut bf = BindingsFile::new(path.clone());

        let (changed, err) = bf.poll();
        assert!(changed);
        assert!(err.is_none());
        assert_eq!(bf.current().get("Assembly", "V3DK_1"), Some("extrude"));

        fs::write(&path, GOOD_2).expect("write v2");
        advance_mtime(&path, Duration::from_secs(5));

        let (changed, err) = bf.poll();
        assert!(changed, "a real content change must be reported as changed");
        assert!(err.is_none());
        assert_eq!(bf.current().get("Assembly", "V3DK_1"), Some("revolve"));

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn malformed_file_leaves_previous_bindings_intact_and_reports_error() {
        let dir = scratch_dir("malformed");
        let path = dir.join("bindings.toml");
        fs::write(&path, GOOD_1).expect("write good");
        let mut bf = BindingsFile::new(path.clone());

        let (changed, err) = bf.poll();
        assert!(changed);
        assert!(err.is_none());
        let good = bf.current().clone();

        fs::write(&path, MALFORMED).expect("write garbage");
        advance_mtime(&path, Duration::from_secs(5));

        let (changed, err) = bf.poll();
        assert!(!changed, "a malformed file must not be adopted as a change");
        assert!(err.is_some(), "a malformed file must be reported");
        assert_eq!(bf.current(), &good, "previous good bindings must survive intact");

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn save_writes_atomically_and_leaves_no_tmp_file() {
        let dir = scratch_dir("save");
        let path = dir.join("bindings.toml");
        let mut bf = BindingsFile::new(path.clone());

        let mut b = Bindings::empty();
        b.set("Assembly", "V3DK_1", "extrude");
        bf.save(&b).expect("save");

        assert_eq!(bf.current().get("Assembly", "V3DK_1"), Some("extrude"));
        assert!(path.exists());
        assert!(!dir.join("bindings.toml.tmp").exists());

        // A save should not leave the file looking "changed" to a subsequent poll.
        let (changed, err) = bf.poll();
        assert!(!changed);
        assert!(err.is_none());

        fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn default_path_honours_xdg_config_home() {
        let dir = scratch_dir("xdg");
        let previous = std::env::var_os("XDG_CONFIG_HOME");
        std::env::set_var("XDG_CONFIG_HOME", &dir);

        let p = BindingsFile::default_path();

        match previous {
            Some(v) => std::env::set_var("XDG_CONFIG_HOME", v),
            None => std::env::remove_var("XDG_CONFIG_HOME"),
        }

        assert_eq!(p, dir.join("smnld").join("bindings.toml"));
        fs::remove_dir_all(&dir).ok();
    }
}
