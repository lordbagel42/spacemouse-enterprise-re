//! Widget code for the SpaceMouse Enterprise button configurator.
//!
//! [`ConfiguratorApp`] is the `eframe::App` half: it draws widgets and turns clicks into
//! calls on [`crate::state::ConfiguratorState`]'s methods, plus owns the icon rasteriser
//! and the GPU textures the preview and command list need. All the pure state and
//! decision logic — which ActionSet and slot are selected, the theme choice, what an
//! empty command browser should say, filling defaults — lives in [`crate::state`] and is
//! exercised directly by the tests there, with no egui context required.
//!
//! The live preview is not a mockup: [`crate::state::ConfiguratorState::build_model`]
//! builds the same [`lcd::PanelModel`] the daemon builds, and [`ConfiguratorApp::show_preview`]
//! renders it with the same [`lcd::render::render`] the daemon sends to the physical panel.

use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui;
use lcd::{IconStore, Layout, SLOTS_KEYS12};
use nlserver::bindings::BindingsFile;
use nlserver::catalogue::CatalogueStore;

use crate::state::{
    is_unverified_extended_slot, load_theme_choice, save_theme_choice, theme_choice_path,
    CommandBrowserState, ConfiguratorState, FillDefaultsOutcome, ThemeChoice,
};

/// Side length, in pixels, of a rasterised command icon in the command list.
const ICON_PX: u32 = 22;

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
    /// Where the theme choice is written on every change; see `crate::state::theme_choice_path`.
    theme_path: PathBuf,
    preview_texture: Option<egui::TextureHandle>,
    icon_textures: HashMap<String, egui::TextureHandle>,
    status: Option<String>,
}

impl ConfiguratorApp {
    /// Loads bindings, the persisted theme choice, and whatever catalogue exists at
    /// `catalogue_root` (which may be nothing at all — see [`crate::state::load_catalogues`])
    /// and builds a ready app. Never fails: a missing bindings file, theme file, or
    /// catalogue produces empty, editable state rather than an error, since this app must
    /// be usable on a machine where nothing has ever run.
    pub fn new(bindings_path: PathBuf, catalogue_root: PathBuf) -> Self {
        let mut bindings_file = BindingsFile::new(bindings_path);
        let (_changed, poll_error) = bindings_file.poll();
        let (catalogues, action_sets) =
            crate::state::load_catalogues(&catalogue_root, bindings_file.current());
        let icons = IconStore::from_dir(&CatalogueStore::new(catalogue_root).icons_dir());

        let theme_path = theme_choice_path();
        let mut state = ConfiguratorState::new(bindings_file, catalogues, action_sets);
        state.set_theme(load_theme_choice(&theme_path));

        Self {
            state,
            icons,
            theme_path,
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

            ui.separator();
            ui.label("Theme:");
            let current_theme = self.state.theme();
            egui::ComboBox::from_id_salt("smconf_theme")
                .selected_text(current_theme.name())
                .show_ui(ui, |ui| {
                    for choice in ThemeChoice::ALL {
                        if ui.selectable_label(current_theme == choice, choice.name()).clicked() {
                            self.set_theme(choice);
                        }
                    }
                });

            if let Some(status) = self.status.clone() {
                ui.separator();
                ui.colored_label(egui::Color32::from_rgb(214, 90, 90), status);
            }
        });
    }

    /// Applies a new theme choice and persists it immediately, so a running (or
    /// not-yet-started) daemon has the choice available the moment it looks for it. A
    /// write failure is surfaced as the status line, the same way a bindings save failure
    /// is, rather than silently reverting the picker.
    fn set_theme(&mut self, choice: ThemeChoice) {
        self.state.set_theme(choice);
        if let Err(e) = save_theme_choice(&self.theme_path, choice) {
            self.status = Some(format!("failed to save theme choice: {e}"));
        }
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
                    let unverified = is_unverified_extended_slot(v3dk);
                    let text = if unverified {
                        format!("{v3dk} *\n{label}")
                    } else {
                        format!("{v3dk}\n{label}")
                    };
                    let button = egui::Button::selectable(selected, text);
                    let mut response = ui.add_sized([96.0, 44.0], button);
                    if unverified {
                        response = response.on_hover_text(
                            "Reaches the daemon only via report 0x1C scan codes; the \
                             code-to-key mapping is an unverified default on this unit. \
                             Still bindable - run `smnld learn-keys` if it doesn't fire.",
                        );
                    }
                    if response.clicked() {
                        self.state.select_slot(v3dk);
                    }
                    if (i + 1) % 6 == 0 {
                        ui.end_row();
                    }
                }
            });

        ui.add_space(10.0);
        ui.horizontal(|ui| {
            let can_clear = self.state.selected_slot().is_some();
            if ui
                .add_enabled(can_clear, egui::Button::new("Clear binding"))
                .clicked()
            {
                self.record_result(|state| state.clear_selected());
            }

            let can_fill = self.state.current_catalogue().is_some();
            let fill_clicked = ui
                .add_enabled(can_fill, egui::Button::new("Fill defaults"))
                .on_hover_text(
                    "Populate every empty slot in this ActionSet from Onshape's own \
                     commands. Never touches an ActionSet that already has any binding.",
                )
                .clicked();
            if fill_clicked {
                match self.state.fill_defaults(&self.icons) {
                    Ok(FillDefaultsOutcome::Filled) => self.status = None,
                    Ok(FillDefaultsOutcome::AlreadyBound) => {
                        self.status = Some(
                            "This ActionSet already has bindings; Fill defaults only \
                             applies when it's empty."
                                .to_string(),
                        );
                    }
                    Ok(FillDefaultsOutcome::NoCatalogue) => {
                        self.status = Some(
                            "No catalogue yet for this ActionSet - start smnld and open \
                             an Onshape document."
                                .to_string(),
                        );
                    }
                    Err(e) => self.status = Some(format!("failed to save bindings.toml: {e}")),
                }
            }
        });

        ui.add_space(6.0);
        ui.weak("* keys 11-12 use an unverified scan-code mapping - see crates/nlserver's README.");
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

        match self.state.command_browser_state() {
            CommandBrowserState::NoCatalogue => {
                ui.add_space(24.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("No command catalogue yet for this ActionSet.").strong());
                    ui.label("Start `smnld` and open an Onshape document to populate it.");
                });
                return;
            }
            CommandBrowserState::EmptyCatalogue => {
                ui.add_space(24.0);
                ui.vertical_centered(|ui| {
                    ui.label(egui::RichText::new("This ActionSet has no commands yet.").strong());
                    ui.label("Onshape hasn't sent any for it yet - try opening the matching document view.");
                });
                return;
            }
            CommandBrowserState::NoMatches => {
                ui.weak("No commands match your search or context filter.");
            }
            CommandBrowserState::HasCommands => {}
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
        let theme = self.state.theme().to_lcd_theme();
        let frame = lcd::render::render(&model, &theme, Layout::keys12(), &mut self.icons);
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
    fn record_result(&mut self, op: impl FnOnce(&mut ConfiguratorState) -> nlserver::Result<()>) {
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
