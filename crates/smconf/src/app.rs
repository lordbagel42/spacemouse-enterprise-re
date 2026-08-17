//! State and UI for the SpaceMouse Enterprise button configurator.
//!
//! [`ConfiguratorState`] is the pure, egui-free half: which ActionSet and slot are
//! selected, the loaded catalogues, the search text, and the `bindings.toml` file every
//! edit writes through immediately. It is exercised directly by the tests at the bottom of
//! this file. [`ConfiguratorApp`] is the `eframe::App` half: it draws widgets and turns
//! clicks into calls on [`ConfiguratorState`]'s methods, plus owns the icon rasteriser and
//! the GPU textures the preview and command list need.
//!
//! The live preview is not a mockup: [`ConfiguratorState::build_model`] builds the same
//! [`lcd::PanelModel`] the daemon builds, and [`ConfiguratorApp::show_preview`] renders it
//! with the same [`lcd::render::render`] the daemon sends to the physical panel.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use eframe::egui;
use lcd::{IconStore, InfoLine, Layout, PanelModel, Slot, SLOTS_KEYS12};
use nlserver::bindings::{Bindings, BindingsFile};
use nlserver::catalogue::{Catalogue, CatalogueStore, Command};
use nlserver::Result;

/// Side length, in pixels, of a rasterised command icon in the command list.
const ICON_PX: u32 = 22;

/// The configurator's state, independent of egui: which ActionSet and slot are selected,
/// the loaded catalogues, the search text, and the bindings file every edit is saved
/// through. Kept separate from [`ConfiguratorApp`] so slot selection, binding, clearing,
/// switching ActionSets and filtering commands are all testable without an egui context.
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

/// Expands the renderer's RGB24 output to RGBA8 for `egui::ColorImage`, alpha 255
/// throughout. The preview must show exactly the daemon's pixels, so no colour channel is
/// touched — only a fourth byte is inserted per pixel.
fn expand_rgb_to_rgba(rgb: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(rgb.len() / 3 * 4);
    for px in rgb.chunks_exact(3) {
        out.extend_from_slice(&[px[0], px[1], px[2], 255]);
    }
    out
}

/// The eframe application: wires [`ConfiguratorState`] to widgets, and owns the icon
/// rasteriser plus the GPU textures the preview and command list reuse across frames.
pub struct ConfiguratorApp {
    state: ConfiguratorState,
    icons: IconStore,
    theme: lcd::Theme,
    preview_texture: Option<egui::TextureHandle>,
    icon_textures: HashMap<String, egui::TextureHandle>,
    status: Option<String>,
}

impl ConfiguratorApp {
    /// Loads bindings and whatever catalogue exists at `catalogue_root` (which may be
    /// nothing at all — see the module docs on [`load_catalogues`]) and builds a ready app.
    /// Never fails: a missing bindings file or catalogue produces empty, editable state
    /// rather than an error, since this app must be usable on a machine where nothing has
    /// ever run.
    pub fn new(bindings_path: PathBuf, catalogue_root: PathBuf) -> Self {
        let mut bindings_file = BindingsFile::new(bindings_path);
        let (_changed, poll_error) = bindings_file.poll();
        let (catalogues, action_sets) = load_catalogues(&catalogue_root, bindings_file.current());
        let icons = IconStore::from_dir(&CatalogueStore::new(catalogue_root).icons_dir());
        Self {
            state: ConfiguratorState::new(bindings_file, catalogues, action_sets),
            icons,
            theme: lcd::Theme::dark(),
            preview_texture: None,
            icon_textures: HashMap::new(),
            status: poll_error,
        }
    }

    fn show_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.label("ActionSet:");
            let current = self.state.current_action_set().to_string();
            egui::ComboBox::from_id_salt("smconf_action_set")
                .selected_text(current.clone())
                .show_ui(ui, |ui| {
                    for set in self.state.action_sets().to_vec() {
                        if ui.selectable_label(set == current, &set).clicked() {
                            self.state.switch_action_set(&set);
                        }
                    }
                });
            if let Some(status) = self.status.clone() {
                ui.separator();
                ui.colored_label(egui::Color32::from_rgb(214, 90, 90), status);
            }
        });
    }

    fn show_slot_grid(&mut self, ui: &mut egui::Ui) {
        ui.heading("Function Keys");
        egui::Grid::new("smconf_slot_grid")
            .num_columns(6)
            .spacing([6.0, 6.0])
            .show(ui, |ui| {
                for (i, v3dk) in SLOTS_KEYS12.iter().enumerate() {
                    let label = self.state.slot_label(v3dk);
                    let selected = self.state.selected_slot() == Some(*v3dk);
                    let text = format!("{v3dk}\n{label}");
                    let button = egui::Button::selectable(selected, text);
                    if ui.add_sized([96.0, 44.0], button).clicked() {
                        self.state.select_slot(v3dk);
                    }
                    if (i + 1) % 6 == 0 {
                        ui.end_row();
                    }
                }
            });

        ui.add_space(10.0);
        let can_clear = self.state.selected_slot().is_some();
        if ui
            .add_enabled(can_clear, egui::Button::new("Clear binding"))
            .clicked()
        {
            self.record_result(|state| state.clear_selected());
        }
    }

    fn show_command_browser(&mut self, ui: &mut egui::Ui) {
        ui.heading("Commands");
        let mut search = self.state.search().to_string();
        if ui.text_edit_singleline(&mut search).changed() {
            self.state.set_search(search);
        }

        ui.horizontal(|ui| {
            ui.label("Context:");
            let current = self.state.group_filter().unwrap_or("All").to_string();
            egui::ComboBox::from_id_salt("smconf_group_filter")
                .selected_text(current.clone())
                .show_ui(ui, |ui| {
                    if ui.selectable_label(current == "All", "All").clicked() {
                        self.state.set_group_filter(None);
                    }
                    for group in self.state.available_groups().into_iter().map(str::to_string).collect::<Vec<_>>() {
                        if ui.selectable_label(current == group, &group).clicked() {
                            self.state.set_group_filter(Some(group));
                        }
                    }
                });
        });
        ui.separator();

        if self.state.current_catalogue().is_none() {
            ui.add_space(24.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("No command catalogue yet for this ActionSet.").strong());
                ui.label("Start `smnld` and open an Onshape document to populate it.");
            });
            return;
        }

        if self.state.selected_slot().is_none() {
            ui.weak("Select a function key on the left before binding a command.");
        }

        // Own the id/label/group triple before mutating self.state below; filtered_commands()
        // borrows the current catalogue immutably for as long as its Vec is alive.
        let commands: Vec<(String, String, String)> = self
            .state
            .filtered_commands()
            .into_iter()
            .map(|c| (c.id.clone(), c.label.clone(), c.group.clone()))
            .collect();

        if commands.is_empty() {
            ui.weak("No commands match your search.");
        }

        let ctx = ui.ctx().clone();
        egui::ScrollArea::vertical().show(ui, |ui| {
            for (id, label, group) in commands {
                if self.icons.has(&id) && !self.icon_textures.contains_key(&id) {
                    if let Some(px) = self.icons.raster(&id, ICON_PX, ICON_PX) {
                        let image =
                            egui::ColorImage::from_rgba_unmultiplied([ICON_PX as usize; 2], px);
                        let tex = ctx.load_texture(
                            format!("smconf-cmd-icon-{id}"),
                            image,
                            egui::TextureOptions::LINEAR,
                        );
                        self.icon_textures.insert(id.clone(), tex);
                    }
                }

                let row = ui
                    .horizontal(|ui| {
                        if let Some(tex) = self.icon_textures.get(&id) {
                            ui.add(
                                egui::Image::new(tex)
                                    .fit_to_exact_size(egui::vec2(ICON_PX as f32, ICON_PX as f32)),
                            );
                        } else {
                            // Deliberate blank spacer, not a broken layout: about a sixth of
                            // real Onshape commands (custom FeatureScript features) ship no
                            // icon at all, so keep this row's label aligned with iconed rows
                            // instead of leaving a ragged left edge.
                            ui.add_space(ICON_PX as f32);
                        }
                        ui.label(&label);
                        // Shown on every row, not just mismatches (unlike the panel's tile
                        // label): with "All" selected, a row's group is the only way to tell
                        // a command that does something in the current ActionSet from one
                        // that silently won't — the exact ambiguity a group-less command
                        // browser had before this fix.
                        if !group.is_empty() {
                            ui.weak(format!("· {group}"));
                        }
                    })
                    .response
                    .interact(egui::Sense::click());

                if row.clicked() {
                    self.record_result(|state| state.bind_selected(&id));
                }
            }
        });
    }

    fn show_preview(&mut self, ui: &mut egui::Ui) {
        ui.heading("Live Preview");
        let model = self.state.build_model(&self.icons);
        let frame = lcd::render::render(&model, &self.theme, Layout::keys12(), &mut self.icons);
        let rgba = expand_rgb_to_rgba(frame.as_bytes());
        let image = egui::ColorImage::from_rgba_unmultiplied([lcd::PANEL_W, lcd::PANEL_H], &rgba);

        let ctx = ui.ctx().clone();
        match &mut self.preview_texture {
            Some(tex) => tex.set(image, egui::TextureOptions::NEAREST),
            None => {
                self.preview_texture =
                    Some(ctx.load_texture("smconf-preview", image, egui::TextureOptions::NEAREST));
            }
        }

        if let Some(tex) = &self.preview_texture {
            ui.add(egui::Image::new(tex).fit_to_original_size(2.0));
        }
    }

    /// Runs a mutating state operation and records its error (if any) as the status line,
    /// clearing a previous error on success so a fixed problem doesn't linger on screen.
    fn record_result(&mut self, op: impl FnOnce(&mut ConfiguratorState) -> Result<()>) {
        match op(&mut self.state) {
            Ok(()) => self.status = None,
            Err(e) => self.status = Some(format!("failed to save bindings.toml: {e}")),
        }
    }
}

impl eframe::App for ConfiguratorApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(msg) = self.state.poll_bindings() {
            self.status = Some(msg);
        }

        egui::TopBottomPanel::top("smconf_header").show(ctx, |ui| self.show_header(ui));
        egui::TopBottomPanel::bottom("smconf_preview")
            .resizable(false)
            .exact_height(330.0)
            .show(ctx, |ui| self.show_preview(ui));
        egui::SidePanel::left("smconf_slots")
            .resizable(false)
            .default_width(620.0)
            .show(ctx, |ui| self.show_slot_grid(ui));
        egui::CentralPanel::default().show(ctx, |ui| self.show_command_browser(ui));
    }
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
                "smconf-app-test-{}-{tag}-{n}",
                std::process::id()
            ));
            fs::create_dir_all(&path).expect("create scratch dir");
            TempDir(path)
        }

        fn bindings_path(&self) -> PathBuf {
            self.0.join("bindings.toml")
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
}
