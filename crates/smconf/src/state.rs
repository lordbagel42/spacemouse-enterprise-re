//! The egui-free half of the configurator: which ActionSet and slot are selected, the
//! loaded catalogues, the search text, the theme choice, and the `bindings.toml` file
//! every edit writes through immediately.
//!
//! Kept separate from [`crate::app::ConfiguratorApp`] (the `eframe::App` half) so every
//! rule here — slot selection, binding, clearing, switching ActionSets, filtering
//! commands, picking a theme, filling defaults, and deciding what an empty state should
//! say — is testable with no egui context, no GPU, and no window.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use lcd::{IconStore, InfoLine, PanelModel, Slot, SLOTS_KEYS12};
use nlserver::bindings::{Bindings, BindingsFile};
use nlserver::catalogue::{Catalogue, CatalogueStore, Command};
use nlserver::Result;

/// A theme `smconf` can preview and persist. Mirrors exactly what [`lcd::Theme`] ships
/// out of the box (`dark()`/`light()`) — this is a picker over those two, not a general
/// theme editor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeChoice {
    Dark,
    Light,
}

impl ThemeChoice {
    /// Every choice the picker offers, in display order.
    pub const ALL: [ThemeChoice; 2] = [ThemeChoice::Dark, ThemeChoice::Light];

    /// The [`lcd::Theme`] this choice renders with. The live preview and the persisted
    /// choice must never disagree, so this is the one place that mapping is made.
    pub fn to_lcd_theme(self) -> lcd::Theme {
        match self {
            ThemeChoice::Dark => lcd::Theme::dark(),
            ThemeChoice::Light => lcd::Theme::light(),
        }
    }

    /// The name shown in the picker and written to the persisted file.
    pub fn name(self) -> &'static str {
        match self {
            ThemeChoice::Dark => "dark",
            ThemeChoice::Light => "light",
        }
    }

    /// Parses [`Self::name`]'s output back, case-insensitively. `None` for anything else
    /// rather than panicking — the persisted file is easy to hand-edit.
    pub fn parse(s: &str) -> Option<ThemeChoice> {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" => Some(ThemeChoice::Dark),
            "light" => Some(ThemeChoice::Light),
            _ => None,
        }
    }
}

impl Default for ThemeChoice {
    /// The same theme [`lcd::Theme`] itself defaults new callers to, so a machine where
    /// `smconf` has never run before previews exactly what the daemon would show.
    fn default() -> ThemeChoice {
        ThemeChoice::Dark
    }
}

/// Where the chosen theme is persisted: a sibling of `bindings.toml` in the same `smnld`
/// config directory (`$XDG_CONFIG_HOME/smnld/theme.toml`, `~/.config/smnld/theme.toml` if
/// unset). Deliberately *not* a table inside `bindings.toml` itself — that file's
/// top-level tables are all taken as ActionSet names (see `nlserver::bindings::Bindings`'s
/// docs), and a `[theme]` table would either collide with that convention or need the same
/// kind of special-case stripping `smnld` already does for `[extended-keys]`, which lives
/// in `crates/nlserver/src/bin/smnld.rs` and is out of this crate's scope to touch. A
/// separate file in the same directory a future daemon already reads is the same
/// discoverability with none of that risk.
pub fn theme_choice_path() -> PathBuf {
    BindingsFile::default_path().with_file_name("theme.toml")
}

/// Reads back a previously saved theme choice, defaulting to [`ThemeChoice::Dark`] if the
/// file is missing, unreadable, or does not parse. The same "never blank the panel"
/// posture `bindings.toml` takes on a bad read, applied here to the theme instead: a
/// broken or absent preference file must never stop the app from opening.
pub fn load_theme_choice(path: &Path) -> ThemeChoice {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| parse_theme_toml(&s))
        .unwrap_or_default()
}

/// Persists `choice` atomically (write a sibling `.tmp`, then rename over the target) —
/// the same reason every other file in this project that a daemon might poll is written
/// that way: a reader must never observe a half-written file.
pub fn save_theme_choice(path: &Path, choice: ThemeChoice) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp_path = PathBuf::from(tmp);
    std::fs::write(&tmp_path, theme_toml(choice))?;
    std::fs::rename(&tmp_path, path)?;
    Ok(())
}

/// The exact bytes [`save_theme_choice`] writes: valid TOML, so a future reader is free to
/// use a real TOML parser even though [`parse_theme_toml`] does not.
fn theme_toml(choice: ThemeChoice) -> String {
    format!("theme = \"{}\"\n", choice.name())
}

/// Parses the one value [`theme_toml`] ever writes. Deliberately not a general TOML
/// parser — this file only ever holds a single `theme = "..."` line — so a comment or a
/// blank line is skipped rather than treated as a parse error, and an unrecognised value
/// falls through to the caller's default instead of failing loudly.
fn parse_theme_toml(s: &str) -> Option<ThemeChoice> {
    for line in s.lines() {
        let line = line.trim();
        let Some(rest) = line.strip_prefix("theme") else {
            continue;
        };
        let rest = rest.trim_start();
        let Some(rest) = rest.strip_prefix('=') else {
            continue;
        };
        let value = rest.trim().trim_matches('"');
        if let Some(choice) = ThemeChoice::parse(value) {
            return Some(choice);
        }
    }
    None
}

/// The two function keys that reach the daemon only via report `0x1C` scan codes, whose
/// mapping to these slot names ships as an unverified default (`smnld`'s own README calls
/// it "inherited verbatim and unverified from the Windows shim's commented-out guess").
/// They are fully bindable — Onshape's dispatch works the same as any other slot — but a
/// binding here may simply never fire on a unit whose scan codes differ, which is worth a
/// quiet hint rather than silence.
pub const UNVERIFIED_EXTENDED_SLOTS: [&str; 2] = ["V3DK_11", "V3DK_12"];

/// Whether `v3dk` is one of [`UNVERIFIED_EXTENDED_SLOTS`].
pub fn is_unverified_extended_slot(v3dk: &str) -> bool {
    UNVERIFIED_EXTENDED_SLOTS.contains(&v3dk)
}

/// What the command browser should show, derived purely from state. Each variant is one
/// self-explanatory empty state a user can land on with no catalogue ever having loaded,
/// rather than a blank list left to speak for itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandBrowserState {
    /// No catalogue has ever been persisted for the current ActionSet — `smnld` has never
    /// run, or has not been asked to show this ActionSet yet.
    NoCatalogue,
    /// A catalogue exists for this ActionSet but has zero commands in it.
    EmptyCatalogue,
    /// A catalogue exists and has commands, but the search text or context filter
    /// matches none of them.
    NoMatches,
    /// There is at least one command to show.
    HasCommands,
}

/// The result of [`ConfiguratorState::fill_defaults`], distinguishing "nothing to fill
/// from" (no catalogue) from "left alone on purpose" (the ActionSet already has a
/// binding) from an actual fill, so the caller can show a message that matches what
/// happened instead of guessing from a bare `Ok(())`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FillDefaultsOutcome {
    /// No catalogue is loaded for the current ActionSet.
    NoCatalogue,
    /// The current ActionSet already has at least one binding, so
    /// [`nlserver::defaults::populate_missing`]'s safety rule left it untouched.
    AlreadyBound,
    /// Slots were filled and `bindings.toml` was saved.
    Filled,
}

/// The configurator's state, independent of egui: which ActionSet and slot are selected,
/// the loaded catalogues, the search text, the theme choice, and the bindings file every
/// edit is saved through. Kept separate from [`crate::app::ConfiguratorApp`] so slot
/// selection, binding, clearing, switching ActionSets, filtering commands, theme
/// selection and filling defaults are all testable without an egui context.
pub struct ConfiguratorState {
    bindings_file: BindingsFile,
    catalogues: HashMap<String, Catalogue>,
    action_sets: Vec<String>,
    current_action_set: String,
    selected_slot: Option<String>,
    search: String,
    /// Which of the current catalogue's context groups the command browser is narrowed
    /// to; `None` means "All" (every command in the catalogue, including ones that do
    /// nothing in the current ActionSet — the pre-fix behaviour, kept available because a
    /// user may deliberately want e.g. a Part Studio command bound while in an assembly).
    /// Defaulted by [`default_group_filter`] to the group matching the current ActionSet
    /// when one exists, since that is the only choice that can never silently bind a
    /// command Onshape will ignore.
    group_filter: Option<String>,
    /// The theme the live preview renders with, and the one written to disk by
    /// [`Self::set_theme`]. Defaults to [`ThemeChoice::Dark`]; a caller that wants to
    /// start from a previously persisted choice calls `set_theme` right after
    /// construction (see [`crate::app::ConfiguratorApp::new`]) rather than this taking an
    /// extra constructor argument every existing caller and test would need to thread
    /// through.
    theme: ThemeChoice,
}

impl ConfiguratorState {
    /// Builds state from an already-polled bindings file and a catalogue map. `action_sets`
    /// controls the ActionSet selector's contents and order, and is expected to always have
    /// at least one entry (see [`load_catalogues`]) so there is always something to select
    /// and bind against, even on a machine where `smnld` has never run.
    pub fn new(
        bindings_file: BindingsFile,
        catalogues: HashMap<String, Catalogue>,
        action_sets: Vec<String>,
    ) -> Self {
        let current_action_set = action_sets
            .first()
            .cloned()
            .unwrap_or_else(|| "Default".to_string());
        let group_filter = default_group_filter(catalogues.get(&current_action_set), &current_action_set);
        Self {
            bindings_file,
            catalogues,
            action_sets,
            current_action_set,
            selected_slot: None,
            search: String::new(),
            group_filter,
            theme: ThemeChoice::default(),
        }
    }

    pub fn action_sets(&self) -> &[String] {
        &self.action_sets
    }

    pub fn current_action_set(&self) -> &str {
        &self.current_action_set
    }

    pub fn selected_slot(&self) -> Option<&str> {
        self.selected_slot.as_deref()
    }

    pub fn search(&self) -> &str {
        &self.search
    }

    pub fn bindings(&self) -> &Bindings {
        self.bindings_file.current()
    }

    pub fn current_catalogue(&self) -> Option<&Catalogue> {
        self.catalogues.get(&self.current_action_set)
    }

    /// The theme the live preview currently renders with.
    pub fn theme(&self) -> ThemeChoice {
        self.theme
    }

    /// Changes the previewed theme. Purely in-memory — persisting the choice to disk is
    /// [`save_theme_choice`]'s job, called by [`crate::app::ConfiguratorApp`] alongside
    /// this so a save failure can be reported without this method needing to do I/O.
    pub fn set_theme(&mut self, theme: ThemeChoice) {
        self.theme = theme;
    }

    /// Re-reads `bindings.toml` if another process touched it since the last poll. A
    /// malformed file returns `Some(message)` while leaving the previous good bindings
    /// completely untouched; that is `BindingsFile::poll`'s contract, not this method's.
    pub fn poll_bindings(&mut self) -> Option<String> {
        self.bindings_file.poll().1
    }

    /// Switches the ActionSet being edited. A no-op if `action_set` isn't one of the known
    /// sets. Deselects the current slot: `Default` and `Assembly` use different command id
    /// namespaces (`extrude` vs. `Sketch-extrude`), so a slot selection from one ActionSet
    /// should never silently carry over and bind against the other's catalogue.
    pub fn switch_action_set(&mut self, action_set: &str) {
        if self.action_sets.iter().any(|s| s == action_set) {
            self.current_action_set = action_set.to_string();
            self.selected_slot = None;
            self.group_filter = default_group_filter(self.catalogues.get(&self.current_action_set), &self.current_action_set);
        }
    }

    /// The context group the command browser is currently narrowed to, or `None` for
    /// "All".
    pub fn group_filter(&self) -> Option<&str> {
        self.group_filter.as_deref()
    }

    /// Narrows (or, with `None`, un-narrows) the command browser to one context group.
    pub fn set_group_filter(&mut self, group: Option<String>) {
        self.group_filter = group;
    }

    /// The distinct, real (non-empty) context groups in the current ActionSet's
    /// catalogue, in first-seen order — the selectable options for the group filter
    /// besides "All". Empty if no catalogue has loaded for the current ActionSet.
    pub fn available_groups(&self) -> Vec<&str> {
        self.current_catalogue()
            .map(|cat| cat.groups().into_iter().filter(|g| !g.is_empty()).collect())
            .unwrap_or_default()
    }

    pub fn select_slot(&mut self, v3dk: &str) {
        self.selected_slot = Some(v3dk.to_string());
    }

    pub fn set_search(&mut self, text: impl Into<String>) {
        self.search = text.into();
    }

    /// Binds the selected slot, under the current ActionSet, to `command_id`, saving
    /// `bindings.toml` immediately so a running daemon picks it up within a second. A no-op
    /// if no slot is selected.
    pub fn bind_selected(&mut self, command_id: &str) -> Result<()> {
        let Some(slot) = self.selected_slot.clone() else {
            return Ok(());
        };
        let mut edited = self.bindings_file.current().clone();
        edited.set(&self.current_action_set, &slot, command_id);
        self.bindings_file.save(&edited)
    }

    /// Clears the selected slot's binding under the current ActionSet, saving immediately.
    /// A no-op if no slot is selected.
    pub fn clear_selected(&mut self) -> Result<()> {
        let Some(slot) = self.selected_slot.clone() else {
            return Ok(());
        };
        let mut edited = self.bindings_file.current().clone();
        edited.clear(&self.current_action_set, &slot);
        self.bindings_file.save(&edited)
    }

    /// Fills every empty slot of the current ActionSet with sensible defaults, via
    /// `nlserver::defaults::populate_missing`. That function's safety rule is honoured
    /// here rather than reimplemented: an ActionSet with even one existing binding is a
    /// user's hand-tuned configuration and is left completely untouched, reported back as
    /// [`FillDefaultsOutcome::AlreadyBound`] rather than silently doing nothing. `icons` is
    /// taken as a parameter rather than owned by this struct for the same reason
    /// [`Self::build_model`] takes it that way: it lets a real `IconStore` (with its GPU
    /// texture cache) live in [`crate::app::ConfiguratorApp`] instead of duplicated here.
    pub fn fill_defaults(&mut self, icons: &IconStore) -> Result<FillDefaultsOutcome> {
        let Some(cat) = self.current_catalogue() else {
            return Ok(FillDefaultsOutcome::NoCatalogue);
        };
        let icons_available = |id: &str| icons.has(id);
        let mut edited = self.bindings_file.current().clone();
        let populated = nlserver::defaults::populate_missing(&mut edited, &[cat], &icons_available);
        if populated.is_empty() {
            return Ok(FillDefaultsOutcome::AlreadyBound);
        }
        self.bindings_file.save(&edited)?;
        Ok(FillDefaultsOutcome::Filled)
    }

    /// The text to show on a slot button: the bound command's label from the current
    /// catalogue, the raw command id if it's bound but the catalogue doesn't know it (a
    /// stale binding), or `"unbound"`.
    pub fn slot_label(&self, v3dk: &str) -> String {
        match self.bindings().get(&self.current_action_set, v3dk) {
            None => "unbound".to_string(),
            Some(id) => self
                .current_catalogue()
                .and_then(|cat| cat.commands.iter().find(|c| c.id == id))
                .map(|c| c.label.clone())
                .unwrap_or_else(|| id.to_string()),
        }
    }

    /// Commands in the current ActionSet's catalogue whose id or label contains the search
    /// text, case-insensitively (all of them if the search is empty), and whose group
    /// matches [`Self::group_filter`] (all of them if it is `None`, i.e. "All"). Empty if
    /// no catalogue has loaded for the current ActionSet.
    pub fn filtered_commands(&self) -> Vec<&Command> {
        let Some(cat) = self.current_catalogue() else {
            return Vec::new();
        };
        let query = self.search.trim().to_lowercase();
        cat.commands
            .iter()
            .filter(|c| match &self.group_filter {
                Some(group) => &c.group == group,
                None => true,
            })
            .filter(|c| {
                query.is_empty()
                    || c.id.to_lowercase().contains(&query)
                    || c.label.to_lowercase().contains(&query)
            })
            .collect()
    }

    /// What the command browser should currently show — see [`CommandBrowserState`] for
    /// what each case means. A pure classification over [`Self::current_catalogue`] and
    /// [`Self::filtered_commands`], so the widget code only has to match on it rather than
    /// re-deriving the same rules inline.
    pub fn command_browser_state(&self) -> CommandBrowserState {
        let Some(cat) = self.current_catalogue() else {
            return CommandBrowserState::NoCatalogue;
        };
        if cat.commands.is_empty() {
            return CommandBrowserState::EmptyCatalogue;
        }
        if self.filtered_commands().is_empty() {
            CommandBrowserState::NoMatches
        } else {
            CommandBrowserState::HasCommands
        }
    }

    /// Builds the live-preview panel model for the current ActionSet: one slot per
    /// [`SLOTS_KEYS12`] entry, in order. A slot's icon is included only when `icons` actually
    /// has it rasterisable — 34 of 194 real Onshape commands per ActionSet are custom
    /// FeatureScript features with no shipped artwork, and reserving an icon box for an id
    /// that will never rasterise would leave a hole in the tile rather than the deliberate
    /// label-only layout `lcd::render` draws when `Slot.icon` is `None`.
    pub fn build_model(&self, icons: &IconStore) -> PanelModel {
        let bindings = self.bindings();
        let cat = self.current_catalogue();
        let slots = SLOTS_KEYS12
            .iter()
            .map(|&v3dk| {
                let bound = bindings.get(&self.current_action_set, v3dk);
                let label = match bound {
                    None => String::new(),
                    Some(id) => cat
                        .and_then(|c| c.commands.iter().find(|cmd| cmd.id == id))
                        .map(|cmd| cmd.label.clone())
                        .unwrap_or_else(|| id.to_string()),
                };
                let icon = bound.filter(|id| icons.has(id)).map(str::to_string);
                Slot {
                    v3dk: v3dk.to_string(),
                    label,
                    icon,
                    pressed: false,
                }
            })
            .collect();
        PanelModel {
            info: InfoLine {
                app: "Onshape".to_string(),
                mode: self.current_action_set.clone(),
                // The configurator previews Onshape bindings; it has no daemon to ask for
                // the live driver toggles, so it never draws the chips.
                ..Default::default()
            },
            slots,
        }
    }
}

/// The command browser's safe default group filter for `action_set`: the group in
/// `catalogue` whose name matches `action_set`, if one exists, else `None` ("All"). This
/// is what stops the bug that motivated the whole group filter — offering a Sketch or
/// Part Studio command while an Assembly tab is open — from being re-introduced by a
/// browser that starts unfiltered. When no group matches (e.g. no catalogue has loaded
/// yet, or this ActionSet's tree has no context groups of its own), there is nothing safe
/// to narrow to, so "All" is the only option and stays the default.
fn default_group_filter(catalogue: Option<&Catalogue>, action_set: &str) -> Option<String> {
    catalogue?
        .groups()
        .into_iter()
        .find(|group| *group == action_set)
        .map(str::to_string)
}

/// Discovers ActionSets and loads their catalogues from `catalogue_root`. Falls back to
/// whatever ActionSets `bindings` already mentions, and failing that to `"Default"`, so a
/// machine where `smnld` has never run still gets one selectable, bindable ActionSet
/// instead of an empty selector. A catalogue that fails to load (e.g. a race with the
/// daemon writing it) is skipped rather than treated as fatal.
pub fn load_catalogues(
    catalogue_root: &Path,
    bindings: &Bindings,
) -> (HashMap<String, Catalogue>, Vec<String>) {
    let store = CatalogueStore::new(catalogue_root.to_path_buf());
    let mut action_sets = store.list_action_sets();
    if action_sets.is_empty() {
        action_sets = bindings.action_sets().into_iter().map(str::to_string).collect();
    }
    if action_sets.is_empty() {
        action_sets.push("Default".to_string());
    }
    action_sets.sort();
    action_sets.dedup();

    let mut catalogues = HashMap::new();
    for set in &action_sets {
        if let Ok(cat) = store.load_catalogue(set) {
            catalogues.insert(set.clone(), cat);
        }
    }
    (catalogues, action_sets)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static COUNTER: AtomicU64 = AtomicU64::new(0);

    /// A scratch directory unique to this test process and call site, cleaned up on drop.
    /// Never the real `BindingsFile::default_path()`.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(tag: &str) -> TempDir {
            let n = COUNTER.fetch_add(1, Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!(
                "smconf-state-test-{}-{tag}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create scratch dir");
            TempDir(path)
        }

        fn bindings_path(&self) -> PathBuf {
            self.0.join("bindings.toml")
        }

        fn theme_path(&self) -> PathBuf {
            self.0.join("theme.toml")
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn state_with(dir: &TempDir, catalogues: HashMap<String, Catalogue>, action_sets: Vec<String>) -> ConfiguratorState {
        let bindings_file = BindingsFile::new(dir.bindings_path());
        ConfiguratorState::new(bindings_file, catalogues, action_sets)
    }

    fn sample_catalogue(action_set: &str, commands: &[(&str, &str)]) -> Catalogue {
        Catalogue {
            action_set: action_set.to_string(),
            commands: commands
                .iter()
                .map(|(id, label)| Command {
                    id: id.to_string(),
                    label: label.to_string(),
                    group: String::new(),
                })
                .collect(),
        }
    }

    /// Like [`sample_catalogue`], but each entry also carries the group it was found
    /// under, for exercising the group filter.
    fn sample_catalogue_with_groups(action_set: &str, commands: &[(&str, &str, &str)]) -> Catalogue {
        Catalogue {
            action_set: action_set.to_string(),
            commands: commands
                .iter()
                .map(|(id, label, group)| Command {
                    id: id.to_string(),
                    label: label.to_string(),
                    group: group.to_string(),
                })
                .collect(),
        }
    }

    #[test]
    fn bind_then_clear_round_trips_through_bindings() {
        let dir = TempDir::new("round-trip");
        let mut state = state_with(&dir, HashMap::new(), vec!["Default".to_string()]);

        state.select_slot("V3DK_1");
        state.bind_selected("extrude").expect("bind should save");
        assert_eq!(state.bindings().get("Default", "V3DK_1"), Some("extrude"));

        // The write must actually have hit disk, not just in-memory state.
        let mut reloaded = BindingsFile::new(dir.bindings_path());
        reloaded.poll();
        assert_eq!(reloaded.current().get("Default", "V3DK_1"), Some("extrude"));

        state.clear_selected().expect("clear should save");
        assert_eq!(state.bindings().get("Default", "V3DK_1"), None);

        let mut reloaded_again = BindingsFile::new(dir.bindings_path());
        reloaded_again.poll();
        assert_eq!(reloaded_again.current().get("Default", "V3DK_1"), None);
    }

    #[test]
    fn binding_in_one_action_set_does_not_affect_another() {
        let dir = TempDir::new("cross-action-set");
        let mut state = state_with(
            &dir,
            HashMap::new(),
            vec!["Default".to_string(), "Assembly".to_string()],
        );

        state.switch_action_set("Assembly");
        state.select_slot("V3DK_1");
        state
            .bind_selected("Sketch-extrude")
            .expect("bind under Assembly");
        assert_eq!(state.bindings().get("Assembly", "V3DK_1"), Some("Sketch-extrude"));
        assert_eq!(state.bindings().get("Default", "V3DK_1"), None);

        state.switch_action_set("Default");
        assert_eq!(
            state.selected_slot(),
            None,
            "switching ActionSet must deselect the slot"
        );
        state.select_slot("V3DK_1");
        state.bind_selected("extrude").expect("bind under Default");

        assert_eq!(state.bindings().get("Default", "V3DK_1"), Some("extrude"));
        assert_eq!(
            state.bindings().get("Assembly", "V3DK_1"),
            Some("Sketch-extrude"),
            "binding Default must not disturb Assembly"
        );
    }

    #[test]
    fn search_filter_matches_id_or_label_case_insensitively() {
        let dir = TempDir::new("search-filter");
        let mut catalogues = HashMap::new();
        catalogues.insert(
            "Default".to_string(),
            sample_catalogue(
                "Default",
                &[
                    ("extrude", "Extrude"),
                    ("revolve", "Revolve"),
                    ("Sketch-extrude", "Boolean"),
                ],
            ),
        );
        let mut state = state_with(&dir, catalogues, vec!["Default".to_string()]);

        state.set_search("EXTRUDE");
        let ids: Vec<&str> = state.filtered_commands().iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, vec!["extrude", "Sketch-extrude"], "id match must be case-insensitive");

        state.set_search("boolean");
        let ids: Vec<&str> = state.filtered_commands().iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, vec!["Sketch-extrude"], "label match must be case-insensitive");

        state.set_search("");
        assert_eq!(state.filtered_commands().len(), 3, "an empty search matches everything");

        state.set_search("no such command");
        assert!(state.filtered_commands().is_empty());
    }

    /// The regression test for the actual bug, at the command-browser layer: a group
    /// filter narrows the list to one context, and "All" restores the full, unfiltered
    /// list — so a user can deliberately reach a command outside the current ActionSet's
    /// own group, but never lands there by default.
    #[test]
    fn group_filter_narrows_the_list_and_all_restores_it() {
        let dir = TempDir::new("group-filter");
        let mut catalogues = HashMap::new();
        catalogues.insert(
            "Assembly".to_string(),
            sample_catalogue_with_groups(
                "Assembly",
                &[
                    ("Sketch-extrude", "Extrude", "Sketch"),
                    ("Part Studio-newSketch", "Sketch", "Part Studio"),
                    ("mate_FASTENED", "Fastened mate", "Assembly"),
                    ("Assembly-insertPartOrAssembly", "Insert", "Assembly"),
                ],
            ),
        );
        let mut state = state_with(&dir, catalogues, vec!["Assembly".to_string()]);

        // The default, per default_group_filter, is the group matching the ActionSet.
        assert_eq!(state.group_filter(), Some("Assembly"));
        let ids: Vec<&str> = state.filtered_commands().iter().map(|c| c.id.as_str()).collect();
        assert_eq!(
            ids,
            vec!["mate_FASTENED", "Assembly-insertPartOrAssembly"],
            "the default filter must show only the ActionSet's own group"
        );

        state.set_group_filter(Some("Sketch".to_string()));
        let ids: Vec<&str> = state.filtered_commands().iter().map(|c| c.id.as_str()).collect();
        assert_eq!(ids, vec!["Sketch-extrude"], "narrowing to Sketch must show only Sketch commands");

        state.set_group_filter(None);
        assert_eq!(state.filtered_commands().len(), 4, "\"All\" must restore the full list");
    }

    /// [`default_group_filter`]'s safe-default rule directly, independent of the command
    /// list it produces: it picks the group matching the ActionSet when one exists, and
    /// falls back to "All" (`None`) when the catalogue has no such group, or hasn't loaded
    /// at all — never an arbitrary or the first-seen group.
    #[test]
    fn default_group_filter_matches_the_action_set_or_falls_back_to_all() {
        let matching = sample_catalogue_with_groups(
            "Assembly",
            &[("mate_FASTENED", "Fastened mate", "Assembly"), ("Sketch-extrude", "Extrude", "Sketch")],
        );
        assert_eq!(default_group_filter(Some(&matching), "Assembly"), Some("Assembly".to_string()));

        let no_matching_group = sample_catalogue_with_groups("Default", &[("extrude", "Extrude", "")]);
        assert_eq!(default_group_filter(Some(&no_matching_group), "Default"), None);

        assert_eq!(default_group_filter(None, "Assembly"), None, "no catalogue at all must fall back to All");
    }

    /// Switching ActionSet must re-derive the default group filter for the newly current
    /// catalogue, not carry over the previous ActionSet's filter — otherwise switching
    /// from "Assembly" (filtered to "Assembly") to "Default" would leave the browser
    /// narrowed to a group name "Default"'s own catalogue may not even have.
    #[test]
    fn switching_action_set_re_derives_the_default_group_filter() {
        let dir = TempDir::new("group-filter-switch");
        let mut catalogues = HashMap::new();
        catalogues.insert(
            "Assembly".to_string(),
            sample_catalogue_with_groups("Assembly", &[("mate_FASTENED", "Fastened mate", "Assembly")]),
        );
        catalogues.insert("Default".to_string(), sample_catalogue("Default", &[("extrude", "Extrude")]));
        let mut state = state_with(&dir, catalogues, vec!["Assembly".to_string(), "Default".to_string()]);
        assert_eq!(state.group_filter(), Some("Assembly"));

        state.switch_action_set("Default");
        assert_eq!(
            state.group_filter(),
            None,
            "Default's catalogue has no \"Default\" group, so the filter must fall back to All"
        );
    }

    #[test]
    fn build_model_omits_icon_when_the_icon_store_does_not_have_it() {
        let dir = TempDir::new("build-model-icon-gate");
        let mut catalogues = HashMap::new();
        catalogues.insert("Default".to_string(), sample_catalogue("Default", &[("extrude", "Extrude")]));
        let mut state = state_with(&dir, catalogues, vec!["Default".to_string()]);
        state.select_slot("V3DK_1");
        state.bind_selected("extrude").expect("bind");

        let empty_icons = IconStore::new();
        let model = state.build_model(&empty_icons);
        let slot = model.slots.iter().find(|s| s.v3dk == "V3DK_1").expect("slot present");
        assert_eq!(slot.label, "Extrude");
        assert_eq!(slot.icon, None, "no icon in the store must yield a label-only slot");
    }

    #[test]
    fn load_catalogues_falls_back_to_bindings_then_to_default() {
        let dir = TempDir::new("load-catalogues-fallback");
        // No catalogues directory has ever been written under this root.
        let mut bindings = Bindings::empty();
        bindings.set("Sketch", "V3DK_1", "line");

        let (catalogues, action_sets) = load_catalogues(&dir.0, &bindings);
        assert!(catalogues.is_empty());
        assert_eq!(action_sets, vec!["Sketch".to_string()]);

        let (catalogues, action_sets) = load_catalogues(&dir.0, &Bindings::empty());
        assert!(catalogues.is_empty());
        assert_eq!(action_sets, vec!["Default".to_string()], "no data at all must still yield one ActionSet");
    }

    #[test]
    fn theme_choice_round_trips_through_the_persisted_file() {
        let dir = TempDir::new("theme-round-trip");
        let path = dir.theme_path();

        assert_eq!(
            load_theme_choice(&path),
            ThemeChoice::Dark,
            "a missing file must default to dark, not error"
        );

        save_theme_choice(&path, ThemeChoice::Light).expect("save light");
        assert_eq!(load_theme_choice(&path), ThemeChoice::Light);

        save_theme_choice(&path, ThemeChoice::Dark).expect("save dark");
        assert_eq!(load_theme_choice(&path), ThemeChoice::Dark);

        assert!(!dir.0.join("theme.toml.tmp").exists(), "no leftover tmp file after a save");
    }

    #[test]
    fn theme_choice_falls_back_to_dark_on_a_malformed_file() {
        let dir = TempDir::new("theme-malformed");
        let path = dir.theme_path();
        fs::write(&path, "not a theme file at all\n").expect("write garbage");
        assert_eq!(load_theme_choice(&path), ThemeChoice::Dark);
    }

    #[test]
    fn theme_choice_path_sits_next_to_bindings_toml() {
        let bindings_path = BindingsFile::default_path();
        let theme_path = theme_choice_path();
        assert_eq!(theme_path.parent(), bindings_path.parent());
        assert_eq!(theme_path.file_name().unwrap(), "theme.toml");
    }

    #[test]
    fn unverified_extended_slots_are_exactly_keys_eleven_and_twelve() {
        assert!(is_unverified_extended_slot("V3DK_11"));
        assert!(is_unverified_extended_slot("V3DK_12"));
        assert!(!is_unverified_extended_slot("V3DK_10"));
        assert!(!is_unverified_extended_slot("V3DK_1"));
        for v3dk in SLOTS_KEYS12 {
            assert_eq!(
                is_unverified_extended_slot(v3dk),
                UNVERIFIED_EXTENDED_SLOTS.contains(&v3dk)
            );
        }
    }

    #[test]
    fn command_browser_state_covers_every_empty_state_and_the_happy_path() {
        let dir = TempDir::new("browser-state");

        // No catalogue at all for this ActionSet.
        let state = state_with(&dir, HashMap::new(), vec!["Default".to_string()]);
        assert_eq!(state.command_browser_state(), CommandBrowserState::NoCatalogue);

        // A catalogue exists but has no commands.
        let mut empty_cat = HashMap::new();
        empty_cat.insert("Default".to_string(), sample_catalogue("Default", &[]));
        let state = state_with(&dir, empty_cat, vec!["Default".to_string()]);
        assert_eq!(state.command_browser_state(), CommandBrowserState::EmptyCatalogue);

        // A catalogue with commands, but the search matches none of them.
        let mut cat = HashMap::new();
        cat.insert("Default".to_string(), sample_catalogue("Default", &[("extrude", "Extrude")]));
        let mut state = state_with(&dir, cat, vec!["Default".to_string()]);
        assert_eq!(state.command_browser_state(), CommandBrowserState::HasCommands);
        state.set_search("no such command");
        assert_eq!(state.command_browser_state(), CommandBrowserState::NoMatches);
    }

    #[test]
    fn fill_defaults_fills_an_action_set_with_no_bindings_at_all() {
        let dir = TempDir::new("fill-defaults-empty");
        let mut catalogues = HashMap::new();
        catalogues.insert(
            "Assembly".to_string(),
            sample_catalogue_with_groups(
                "Assembly",
                &[
                    ("mate_FASTENED", "Fastened mate", "Assembly"),
                    ("Assembly-insertPartOrAssembly", "Insert", "Assembly"),
                    ("Sketch-extrude", "Extrude", "Sketch"),
                ],
            ),
        );
        let mut state = state_with(&dir, catalogues, vec!["Assembly".to_string()]);
        let no_icons = IconStore::new();

        let outcome = state.fill_defaults(&no_icons).expect("fill defaults");
        assert_eq!(outcome, FillDefaultsOutcome::Filled);
        assert_eq!(state.bindings().get("Assembly", "V3DK_1"), Some("mate_FASTENED"));
        assert_eq!(state.bindings().get("Assembly", "V3DK_2"), Some("Assembly-insertPartOrAssembly"));
        assert_eq!(
            state.bindings().get("Assembly", "V3DK_3"),
            None,
            "Sketch-extrude belongs to a different group and must not be picked"
        );

        // The write must actually have hit disk.
        let mut reloaded = BindingsFile::new(dir.bindings_path());
        reloaded.poll();
        assert_eq!(reloaded.current().get("Assembly", "V3DK_1"), Some("mate_FASTENED"));
    }

    #[test]
    fn fill_defaults_never_touches_an_action_set_with_an_existing_binding() {
        let dir = TempDir::new("fill-defaults-guarded");
        let mut catalogues = HashMap::new();
        catalogues.insert(
            "Assembly".to_string(),
            sample_catalogue_with_groups("Assembly", &[("mate_FASTENED", "Fastened mate", "Assembly")]),
        );
        let mut state = state_with(&dir, catalogues, vec!["Assembly".to_string()]);
        state.select_slot("V3DK_1");
        state.bind_selected("hand-picked").expect("hand bind");

        let no_icons = IconStore::new();
        let outcome = state.fill_defaults(&no_icons).expect("fill defaults");
        assert_eq!(outcome, FillDefaultsOutcome::AlreadyBound);
        assert_eq!(state.bindings().get("Assembly", "V3DK_1"), Some("hand-picked"));
        assert_eq!(state.bindings().get("Assembly", "V3DK_2"), None);
    }

    #[test]
    fn fill_defaults_reports_no_catalogue_rather_than_erroring() {
        let dir = TempDir::new("fill-defaults-no-catalogue");
        let mut state = state_with(&dir, HashMap::new(), vec!["Default".to_string()]);
        let no_icons = IconStore::new();
        let outcome = state.fill_defaults(&no_icons).expect("fill defaults");
        assert_eq!(outcome, FillDefaultsOutcome::NoCatalogue);
    }
}
