//! Persists the command catalogue Onshape pushes over the wire.
//!
//! Onshape periodically sends a `commands.tree` payload — a nested
//! `{id, label, nodes}` structure, one per ActionSet (`"Default"`,
//! `"Assembly"`, ...) — along with the base64 SVG icons referenced by each
//! command's `id`. This module flattens that tree into an ordered list
//! ([`Catalogue::from_tree`]) and stores it and its icons on disk
//! ([`CatalogueStore`]) so a separate configurator app can read them.
//!
//! The configurator may be reading these files while the daemon is writing
//! them, so every write here is atomic: write to `<final>.tmp`, then
//! `std::fs::rename` over the destination. A reader can never observe a
//! half-written file.

use crate::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

/// One entry in a catalogue: a leaf command or a group heading. Both carry an
/// `id` and a `label` — group nodes are kept because the Windows shim shows
/// category names too, and dropping them would silently drop assignable
/// entries.
///
/// `group` is the label of the top-level context group (e.g. `"Sketch"`,
/// `"Part Studio"`, `"Assembly"`) this command was found nested under, or
/// empty when there is none — either because the entry sits directly at the
/// tree's root, or because the entry is itself a heading (a top-level group,
/// or an intermediate wrapper node Onshape inserts between a group and its
/// commands) rather than an actual, potentially bindable command. This is
/// what makes an Assembly-tab footgun like binding a Sketch-only command
/// detectable instead of silently offered: see [`Catalogue::in_group`].
///
/// `#[serde(default)]` so a catalogue JSON file written before this field
/// existed still loads — it just defaults every command's group to empty,
/// same as an entry with no enclosing group ever had.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Command {
    pub id: String,
    pub label: String,
    #[serde(default)]
    pub group: String,
}

/// The flattened command list for one Onshape ActionSet, in the order
/// Onshape sent them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Catalogue {
    pub action_set: String,
    pub commands: Vec<Command>,
}

impl Catalogue {
    /// Flattens a `commands.tree` payload — `{"nodes": [{"id", "label",
    /// "nodes": [...]}, ...]}` — into an ordered, flat list.
    ///
    /// Every node carrying both an `id` and a `label` is kept, whether or not
    /// it has children (group nodes included by design). A node missing
    /// either field is skipped but still descended into, in case a
    /// well-formed child hides under a malformed parent. This is external,
    /// untrusted input, so nothing here panics: unexpected shapes just yield
    /// fewer commands, never an error.
    ///
    /// Each entry also records which top-level context group (a direct child
    /// of the root `nodes` array — `"Sketch"`, `"Part Studio"`, `"Assembly"`,
    /// `"Default"`, ...) it was found under; see [`Catalogue::in_group`] for
    /// why that matters.
    pub fn from_tree(action_set: &str, tree: &serde_json::Value) -> Catalogue {
        let mut commands = Vec::new();
        if let Some(nodes) = tree.get("nodes").and_then(|v| v.as_array()) {
            flatten(nodes, "", true, &mut commands);
        }
        Catalogue {
            action_set: action_set.to_string(),
            commands,
        }
    }

    /// Every distinct group among this catalogue's commands, in first-seen
    /// order (walking the flattened, already-ordered command list). Includes
    /// `""` if any command has no group — which every top-level heading and
    /// intermediate wrapper node does, so it is typically present.
    pub fn groups(&self) -> Vec<&str> {
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for c in &self.commands {
            if seen.insert(c.group.as_str()) {
                out.push(c.group.as_str());
            }
        }
        out
    }

    /// Commands whose `group` exactly matches `group`, in catalogue order.
    ///
    /// This is the fix for the bug that motivated tracking `group` at all:
    /// an Onshape ActionSet's tree is not a flat list of commands valid in
    /// that mode — e.g. the `Assembly` ActionSet's tree nests a `Sketch`
    /// group (Sketch-only commands), a `Part Studio` group (part-modeling
    /// commands), and an `Assembly` group (the commands that actually do
    /// something in an assembly tab) side by side. Filtering to
    /// `in_group("Assembly")` is how a caller shows only the commands that
    /// apply, instead of all of them.
    pub fn in_group<'a>(&'a self, group: &'a str) -> impl Iterator<Item = &'a Command> + 'a {
        self.commands.iter().filter(move |c| c.group == group)
    }
}

/// Recursive step behind [`Catalogue::from_tree`]. `group` is the label of
/// the nearest enclosing top-level context group this call's `nodes` sit
/// under, or `""` if none. `top_level` is true only for the outermost call,
/// over the tree's own root `nodes` array — i.e. while iterating the context
/// groups themselves (`"Sketch"`, `"Part Studio"`, `"Assembly"`, ...).
///
/// A node with no children of its own is a leaf — an actual, potentially
/// bindable command — and is tagged with the enclosing group. A node WITH
/// children is itself a heading: either one of the top-level context groups,
/// or an intermediate wrapper Onshape inserts between a group and its
/// commands (the real capture nests each group's commands one level deeper,
/// under a `"Commands"`-labelled node). A heading is never itself "in" a
/// group — only the leaves nested inside it are — so it is always tagged
/// `""`, regardless of depth.
///
/// Only a `top_level` node establishes a *new* enclosing group for its
/// descendants (its own label); everything deeper keeps propagating that
/// same, already-established group unchanged, so an intermediate wrapper's
/// own label (e.g. `"Commands"`) never overrides the real context group's
/// name for the leaves nested inside it.
fn flatten(nodes: &[serde_json::Value], group: &str, top_level: bool, out: &mut Vec<Command>) {
    for node in nodes {
        let id = node.get("id").and_then(|v| v.as_str());
        let label = node.get("label").and_then(|v| v.as_str());
        let children = node.get("nodes").and_then(|v| v.as_array());
        let has_children = children.is_some_and(|c| !c.is_empty());

        if let (Some(id), Some(label)) = (id, label) {
            let tag = if has_children { "" } else { group };
            out.push(Command {
                id: id.to_string(),
                label: label.to_string(),
                group: tag.to_string(),
            });
        }

        if let Some(children) = children {
            let child_group = if top_level { label.unwrap_or("") } else { group };
            flatten(children, child_group, false, out);
        }
    }
}

/// Replaces path separators with `_` so an id or ActionSet name is always a
/// single, safe filename component. `save_catalogue`/`load_catalogue` and
/// `save_icon` all route through this one function, so they can never
/// disagree about what a given name maps to on disk.
fn sanitize_filename(name: &str) -> String {
    name.replace(['/', '\\'], "_")
}

/// Writes `bytes` to `path` atomically: write to `<path>.tmp` alongside it,
/// then `rename` over the destination. `rename` within the same directory is
/// atomic on the filesystems this daemon targets, so a reader polling `path`
/// either sees the old complete file or the new complete file, never a
/// partial one.
fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let mut tmp_name = path.as_os_str().to_os_string();
    tmp_name.push(".tmp");
    let tmp_path = PathBuf::from(tmp_name);
    fs::write(&tmp_path, bytes)?;
    fs::rename(&tmp_path, path)?;
    Ok(())
}

/// On-disk home for catalogues and icons: one JSON file per ActionSet under
/// `catalogues/`, one SVG per icon id under `icons/`.
pub struct CatalogueStore {
    root: PathBuf,
}

impl CatalogueStore {
    pub fn new(root: PathBuf) -> CatalogueStore {
        CatalogueStore { root }
    }

    /// `$XDG_DATA_HOME/smnld/catalogue`, or `~/.local/share/smnld/catalogue`
    /// if `XDG_DATA_HOME` is unset or empty.
    pub fn default_root() -> PathBuf {
        Self::root_from_env(std::env::var("XDG_DATA_HOME").ok(), std::env::var("HOME").ok())
    }

    /// The pure decision behind [`Self::default_root`], split out so it can
    /// be tested without mutating process-global environment variables
    /// (which would race with every other test in the binary that reads
    /// `HOME`).
    fn root_from_env(xdg_data_home: Option<String>, home: Option<String>) -> PathBuf {
        if let Some(xdg) = xdg_data_home.filter(|s| !s.is_empty()) {
            return PathBuf::from(xdg).join("smnld").join("catalogue");
        }
        let home = home.unwrap_or_else(|| ".".to_string());
        PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("smnld")
            .join("catalogue")
    }

    fn catalogues_dir(&self) -> PathBuf {
        self.root.join("catalogues")
    }

    pub fn icons_dir(&self) -> PathBuf {
        self.root.join("icons")
    }

    fn catalogue_path(&self, action_set: &str) -> PathBuf {
        let name = sanitize_filename(action_set);
        self.catalogues_dir().join(format!("{name}.json"))
    }

    /// Where an icon for `id` lives (or would live) on disk, sanitised exactly the way
    /// [`Self::save_icon`] sanitises it — the two routes must never be allowed to disagree
    /// about what a given id maps to. Public so a caller that only needs to test for the
    /// file's existence (e.g. `smnld`'s automatic-default-bindings wiring, deciding whether
    /// a command already has artwork before preferring it) can do so without duplicating
    /// the sanitiser itself.
    pub fn icon_path(&self, id: &str) -> PathBuf {
        let name = sanitize_filename(id);
        self.icons_dir().join(format!("{name}.svg"))
    }

    /// Serialises `c` to JSON and writes it atomically under `catalogues/`.
    pub fn save_catalogue(&self, c: &Catalogue) -> Result<()> {
        let path = self.catalogue_path(&c.action_set);
        let bytes = serde_json::to_vec_pretty(c)
            .map_err(|e| Error::Protocol(format!("encoding catalogue: {e}")))?;
        atomic_write(&path, &bytes)
    }

    /// Reads back a catalogue previously saved for `action_set`.
    pub fn load_catalogue(&self, action_set: &str) -> Result<Catalogue> {
        let path = self.catalogue_path(action_set);
        let bytes = fs::read(&path)?;
        serde_json::from_slice(&bytes).map_err(|e| Error::Protocol(format!("decoding catalogue: {e}")))
    }

    /// Every ActionSet with a catalogue currently on disk, read from each
    /// file's own `action_set` field rather than derived from the (possibly
    /// sanitised) filename, so the original name is always what comes back.
    pub fn list_action_sets(&self) -> Vec<String> {
        let mut out = Vec::new();
        let Ok(entries) = fs::read_dir(self.catalogues_dir()) else {
            return out;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(bytes) = fs::read(&path) {
                if let Ok(c) = serde_json::from_slice::<Catalogue>(&bytes) {
                    out.push(c.action_set);
                }
            }
        }
        out.sort();
        out
    }

    /// Writes an icon's raw SVG bytes atomically under `icons/`. `id` is
    /// sanitised the same way `catalogue_path`/`load_catalogue` sanitise
    /// ActionSet names, via the shared [`sanitize_filename`].
    pub fn save_icon(&self, id: &str, svg_bytes: &[u8]) -> Result<()> {
        let path = self.icon_path(id);
        atomic_write(&path, svg_bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    /// A directory under `std::env::temp_dir()`, unique per test (process id
    /// plus a per-process counter, since many tests share one process),
    /// removed on drop. Tests must never write to the real `default_root()`.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> TempDir {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "nlserver-catalogue-test-{}-{tag}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create unique temp dir");
            TempDir(path)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn store(tag: &str) -> (TempDir, CatalogueStore) {
        let dir = TempDir::new(tag);
        let store = CatalogueStore::new(dir.0.clone());
        (dir, store)
    }

    /// Two levels of nesting, matching the shape of the real capture:
    /// a group node containing leaf commands, plus a top-level leaf.
    fn sample_tree() -> serde_json::Value {
        serde_json::json!({
            "nodes": [
                {
                    "id": "Sketch",
                    "label": "Sketch",
                    "nodes": [
                        { "id": "extrude", "label": "Extrude" },
                        { "id": "revolve", "label": "Revolve" }
                    ]
                },
                { "id": "loose", "label": "Loose command" }
            ]
        })
    }

    #[test]
    fn from_tree_flattens_group_and_leaf_nodes_in_order() {
        let cat = Catalogue::from_tree("Default", &sample_tree());
        assert_eq!(cat.action_set, "Default");
        let ids: Vec<&str> = cat.commands.iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, vec!["Sketch", "extrude", "revolve", "loose"]);
        assert_eq!(cat.commands[0].label, "Sketch", "group node must be kept");
        assert_eq!(cat.commands[1].label, "Extrude");
        assert_eq!(cat.commands[2].label, "Revolve");
    }

    #[test]
    fn from_tree_skips_nodes_missing_id_or_label_but_still_descends() {
        let tree = serde_json::json!({
            "nodes": [
                { "label": "no id here", "nodes": [ { "id": "ok", "label": "OK" } ] },
                { "id": "no-label-here", "nodes": [] },
                "not even an object",
                42
            ]
        });
        let cat = Catalogue::from_tree("Default", &tree);
        assert_eq!(cat.commands.len(), 1);
        assert_eq!(cat.commands[0].id, "ok");
    }

    #[test]
    fn from_tree_on_missing_nodes_field_is_empty_not_panicking() {
        let cat = Catalogue::from_tree("Default", &serde_json::json!({}));
        assert!(cat.commands.is_empty());
    }

    #[test]
    fn save_then_load_round_trips_order() {
        let (_dir, store) = store("roundtrip");
        let cat = Catalogue::from_tree("Default", &sample_tree());
        store.save_catalogue(&cat).expect("save");
        let loaded = store.load_catalogue("Default").expect("load");
        assert_eq!(loaded, cat);
    }

    #[test]
    fn save_is_atomic_no_tmp_survives_and_file_parses() {
        let (_dir, store) = store("atomic");
        // A large catalogue, so a torn write would be more likely to be caught.
        let commands: Vec<Command> = (0..5000)
            .map(|i| Command {
                id: format!("cmd-{i}"),
                label: format!("Command {i}"),
                group: String::new(),
            })
            .collect();
        let cat = Catalogue {
            action_set: "Big".to_string(),
            commands,
        };
        store.save_catalogue(&cat).expect("save");

        let dir = store.catalogues_dir();
        let mut saw_final = false;
        for entry in fs::read_dir(&dir).expect("read catalogues dir") {
            let entry = entry.expect("dir entry");
            let name = entry.file_name();
            let name = name.to_string_lossy();
            assert!(!name.ends_with(".tmp"), "leftover tmp file: {name}");
            if name == "Big.json" {
                saw_final = true;
            }
        }
        assert!(saw_final, "final catalogue file missing");

        let loaded = store.load_catalogue("Big").expect("load");
        assert_eq!(loaded, cat);
    }

    #[test]
    fn save_icon_with_slash_in_id_makes_one_file_no_subdir() {
        let (_dir, store) = store("icon-slash");
        store
            .save_icon("Assembly/insertPartOrAssembly", b"<svg/>")
            .expect("save icon");

        let entries: Vec<_> = fs::read_dir(store.icons_dir())
            .expect("read icons dir")
            .map(|e| e.expect("dir entry"))
            .collect();
        assert_eq!(entries.len(), 1, "expected exactly one file");
        assert!(entries[0].file_type().expect("file type").is_file());
        assert_eq!(entries[0].file_name(), "Assembly_insertPartOrAssembly.svg");
    }

    #[test]
    fn load_and_save_agree_on_a_slash_bearing_action_set_name() {
        let (_dir, store) = store("action-set-slash");
        let cat = Catalogue::from_tree("Weird/Set", &sample_tree());
        store.save_catalogue(&cat).expect("save");
        let loaded = store.load_catalogue("Weird/Set").expect("load");
        assert_eq!(loaded, cat);
    }

    #[test]
    fn list_action_sets_returns_both_after_saving_two() {
        let (_dir, store) = store("list");
        store
            .save_catalogue(&Catalogue::from_tree("Default", &sample_tree()))
            .expect("save Default");
        store
            .save_catalogue(&Catalogue::from_tree("Assembly", &sample_tree()))
            .expect("save Assembly");
        let sets = store.list_action_sets();
        assert_eq!(sets, vec!["Assembly".to_string(), "Default".to_string()]);
    }

    #[test]
    fn list_action_sets_is_empty_when_nothing_saved_yet() {
        let (_dir, store) = store("list-empty");
        assert!(store.list_action_sets().is_empty());
    }

    #[test]
    fn default_root_returns_a_path_under_smnld_catalogue() {
        // Exercises the real function (real env) without asserting an exact
        // value, since the test environment's HOME/XDG_DATA_HOME are not ours
        // to control.
        let root = CatalogueStore::default_root();
        assert!(root.ends_with("catalogue"));
        assert!(root.to_string_lossy().contains("smnld"));
    }

    #[test]
    fn default_root_honours_xdg_data_home() {
        let root = CatalogueStore::root_from_env(
            Some("/x/data".to_string()),
            Some("/x/home".to_string()),
        );
        assert_eq!(root, PathBuf::from("/x/data/smnld/catalogue"));
    }

    #[test]
    fn default_root_falls_back_to_home_local_share_when_xdg_unset() {
        let root = CatalogueStore::root_from_env(None, Some("/x/home".to_string()));
        assert_eq!(root, PathBuf::from("/x/home/.local/share/smnld/catalogue"));
    }

    #[test]
    fn default_root_treats_an_empty_xdg_data_home_as_unset() {
        let root =
            CatalogueStore::root_from_env(Some(String::new()), Some("/x/home".to_string()));
        assert_eq!(root, PathBuf::from("/x/home/.local/share/smnld/catalogue"));
    }

    /// Proves the flattener against real Onshape output, not just a
    /// hand-written fixture: the committed capture has 351 commands across
    /// two ActionSets (`Default` uses plain ids like `extrude`; `Assembly`
    /// prefixes them, e.g. `Sketch-extrude`).
    #[test]
    fn real_onshape_capture_flattens_plausibly() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../harvest/onshape-capture/commands-tree.json"
        );
        let raw = fs::read_to_string(path).expect("read committed capture; is it still there?");
        let doc: serde_json::Value = serde_json::from_str(&raw).expect("parse capture json");
        let obj = doc.as_object().expect("top level object keyed by ActionSet");
        assert!(obj.len() >= 2, "expected at least two ActionSets in the real capture");

        let mut all_commands = Vec::new();
        let mut max_count = 0;
        for (action_set, tree) in obj {
            let cat = Catalogue::from_tree(action_set, tree);
            max_count = max_count.max(cat.commands.len());
            all_commands.extend(cat.commands);
        }
        assert!(
            max_count > 150,
            "expected >150 commands for at least one ActionSet, got {max_count}"
        );

        let find = |id: &str| {
            all_commands
                .iter()
                .find(|c| c.id == id)
                .map(|c| c.label.as_str())
        };
        assert_eq!(find("extrude"), Some("Extrude"));
        assert_eq!(find("revolve"), Some("Revolve"));
    }

    /// The regression test for the actual bug: the real `Assembly` ActionSet's tree nests
    /// `Sketch`, `Part Studio`, and `Assembly` context groups side by side, but only the
    /// `Assembly` group's 33 commands actually do anything in an assembly tab. Before
    /// `group` tracking, `from_tree` flattened all three groups' commands into one
    /// indistinguishable list, so a user could bind (and a configurator could offer) a
    /// Sketch or Part Studio command that Onshape silently ignores while an Assembly tab
    /// is open.
    #[test]
    fn in_group_assembly_excludes_sketch_and_part_studio_commands() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../harvest/onshape-capture/commands-tree.json"
        );
        let raw = fs::read_to_string(path).expect("read committed capture; is it still there?");
        let doc: serde_json::Value = serde_json::from_str(&raw).expect("parse capture json");
        let tree = doc.get("Assembly").expect("capture must have an \"Assembly\" ActionSet");

        let cat = Catalogue::from_tree("Assembly", tree);

        let non_empty_groups: std::collections::HashSet<&str> =
            cat.groups().into_iter().filter(|g| !g.is_empty()).collect();
        assert_eq!(
            non_empty_groups,
            std::collections::HashSet::from(["Sketch", "Part Studio", "Assembly"]),
            "the Assembly ActionSet's tree must nest exactly these three named context groups"
        );

        let assembly_commands: Vec<&Command> = cat.in_group("Assembly").collect();
        assert_eq!(
            assembly_commands.len(),
            33,
            "expected exactly the 33 commands that do something in an assembly tab"
        );
        assert!(
            assembly_commands.iter().any(|c| c.id == "mate_FASTENED"),
            "a real Assembly-group command must be included"
        );
        assert!(
            !assembly_commands.iter().any(|c| c.id == "Sketch-extrude"),
            "a Sketch-only command must never be offered under the Assembly group"
        );
    }

    /// A catalogue JSON file written before `Command` gained its `group` field must still
    /// load — `#[serde(default)]` should default the missing field to empty rather than
    /// failing to parse — so an existing `~/.local/share/smnld/catalogue/` keeps working
    /// after an upgrade instead of every catalogue silently vanishing until `smnld`
    /// happens to re-push one.
    #[test]
    fn load_catalogue_without_a_group_field_still_parses() {
        let (_dir, store) = store("old-format");
        let path = store.catalogue_path("Default");
        fs::create_dir_all(path.parent().expect("parent dir")).expect("create catalogues dir");
        fs::write(
            &path,
            r#"{
                "action_set": "Default",
                "commands": [
                    { "id": "extrude", "label": "Extrude" }
                ]
            }"#,
        )
        .expect("write old-format catalogue");

        let loaded = store.load_catalogue("Default").expect("an old-format file must still load");
        assert_eq!(loaded.commands.len(), 1);
        assert_eq!(loaded.commands[0].id, "extrude");
        assert_eq!(loaded.commands[0].label, "Extrude");
        assert_eq!(loaded.commands[0].group, "", "a missing group field must default to empty");
    }
}
