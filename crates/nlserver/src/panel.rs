//! Turns Onshape's live state into frames on the SpaceMouse Enterprise's 640x150 LCD.
//!
//! [`build_model`] is a free, pure function: it is where every error-handling rule for
//! turning a (possibly absent) [`Catalogue`] and the current [`Bindings`] into a
//! [`PanelModel`] lives, so every rule is testable with no device attached. [`PanelDriver`]
//! owns the real USB display, renders through `lcd::render::render`, and skips the write
//! when the frame is unchanged from the last one actually sent — the panel is event-driven,
//! not a continuous stream, because saturating this full-speed device starves other USB
//! devices sharing its controller.

use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

use lcd::render::render;
use lcd::{IconStore, InfoLine, Layout, PanelModel, Slot, Theme, SLOTS_KEYS12};
use spacemouse::display::{Display, Framebuffer, UsbTransport};

use crate::bindings::Bindings;
use crate::catalogue::{Catalogue, Command};
use crate::error::{Error, Result};

/// Builds the panel's content model from Onshape's live state.
///
/// A **free function** and **pure** — no I/O, no device — so every rule below is testable
/// without hardware:
///
/// - no catalogue at all: every slot's label is its own V3DK name and has no icon,
///   regardless of what is bound. The panel must show something legible before Onshape has
///   ever connected, and a raw V3DK name at least identifies the physical key.
/// - a slot with no binding: an empty label and no icon.
/// - a bound id that IS in the catalogue: the command's label, and `icon: Some(id)`. Whether
///   that id actually has artwork is the renderer's concern, not this function's — about 18%
///   of real Onshape commands (custom FeatureScript features) ship no icon, and that is a
///   routine, expected case, not an error.
/// - a bound id that is NOT in the catalogue (a stale binding, e.g. after Onshape drops a
///   command from an ActionSet): the raw id as the label, no icon. Blanking the tile instead
///   would hide the problem rather than surface it.
///
/// `action_set` is the one namespace both `b` and `cat` are read through. Onshape's two
/// ActionSets use different id shapes — `"Default"` uses plain ids like `"extrude"`,
/// `"Assembly"` prefixes them (e.g. `"Sketch-extrude"`) — so a binding is only ever looked up,
/// and a catalogue id only ever matched, within the one ActionSet it belongs to; ids are
/// never assumed to be global.
pub fn build_model(cat: Option<&Catalogue>, b: &Bindings, action_set: &str, pressed: Option<&str>) -> PanelModel {
    let slots = SLOTS_KEYS12
        .iter()
        .map(|&v3dk| {
            let (label, icon) = match cat {
                None => (v3dk.to_string(), None),
                Some(catalogue) => match b.get(action_set, v3dk) {
                    None => (String::new(), None),
                    Some(id) => match catalogue.commands.iter().find(|c| c.id == id) {
                        Some(cmd) => (labelled(cmd, catalogue), Some(id.to_string())),
                        None => (id.to_string(), None),
                    },
                },
            };
            Slot { v3dk: v3dk.to_string(), label, icon, pressed: pressed == Some(v3dk) }
        })
        .collect();

    PanelModel {
        info: InfoLine {
            app: "Onshape".to_string(),
            mode: action_set.to_string(),
            ..Default::default()
        },
        slots,
    }
}

/// The label for a bound-and-known command's tile: normally just `cmd.label`, but prefixed
/// with `"{group}: "` whenever `cmd.group` is non-empty, differs from `cat.action_set`, AND
/// `cat` actually has a group named after its own ActionSet — i.e. there is a "native"
/// context to contrast against.
///
/// That mismatch is the exact footgun that motivated tracking `group` at all: a command
/// found in the catalogue under, say, the `"Sketch"` context group does nothing while an
/// `"Assembly"` ActionSet is active (that catalogue's tree nests an `"Assembly"` group
/// alongside `"Sketch"` and `"Part Studio"`), and a tile that just showed "Extrude" would
/// look identical to a working binding. Surfacing the origin group inline — short, since
/// the tile is ~100px wide and the renderer truncates with an ellipsis — makes a stale or
/// wrong-context binding visible at a glance instead of silently doing nothing when
/// pressed.
///
/// But the real `Default` ActionSet's catalogue has no `"Default"` group at all — every one
/// of its commands is necessarily filed under some other group (`Sketch`, `Part Studio`,
/// `Assembly`, ...), so every tile would mismatch and the prefix would fire on all of them,
/// eating the whole label for zero information (see the regression this fixes: every
/// `Default` tile rendering as `"Part Studio: Sk…"` instead of `"Sketch"`). Requiring
/// `cat.groups()` to actually contain `cat.action_set` is what tells "no native group
/// exists, so nothing is out of place" apart from "a native group exists, and this command
/// isn't in it". A command with no group (including anything loaded from a pre-`group`
/// on-disk catalogue) is never prefixed either way.
fn labelled(cmd: &Command, cat: &Catalogue) -> String {
    let has_native_group = cat.groups().contains(&cat.action_set.as_str());
    if has_native_group && !cmd.group.is_empty() && cmd.group != cat.action_set {
        format!("{}: {}", cmd.group, cmd.label)
    } else {
        cmd.label.clone()
    }
}

/// Owns the physical display and decides, frame to frame, whether there is anything worth
/// sending. `open` binds to the real LCD over USB; `refresh` renders a [`PanelModel`] and
/// writes it only when the rendered bytes differ from the last frame actually sent, or when
/// `force` says to send regardless (e.g. a periodic insurance resend).
pub struct PanelDriver {
    display: Display<UsbTransport>,
    icons: IconStore,
    theme: Theme,
    layout: Layout,
    /// Hash of the last frame's bytes actually written to the device. `None` until the
    /// first successful send, so that first call always goes out no matter what it renders.
    last_hash: Option<u64>,
}

impl PanelDriver {
    /// Opens the physical display over USB. Fails if no SpaceMouse Enterprise is present or
    /// its display interface is already claimed elsewhere; the caller decides whether that
    /// is fatal or just "run without a panel this session".
    pub fn open(theme: Theme, icons: IconStore) -> Result<PanelDriver> {
        let transport =
            UsbTransport::open().map_err(|e| Error::Device(format!("opening the panel display: {e}")))?;
        Ok(PanelDriver { display: Display::new(transport), icons, theme, layout: Layout::keys12(), last_hash: None })
    }

    /// Renders `model` and writes it to the device, unless its bytes are identical to the
    /// last frame actually sent and `force` is false. Returns whether a frame was sent, so a
    /// caller polling on a timer can tell "nothing changed" from "sent" without duplicating
    /// the hash comparison itself.
    ///
    /// A failed write leaves the underlying [`Display`] poisoned by design: a partial USB
    /// transfer cannot be taken back, so the device may be desynced (see
    /// [`Display::send`](spacemouse::display::Display::send)). Recovery here is exactly one
    /// attempt — [`Display::reset`](spacemouse::display::Display::reset) to re-enumerate the
    /// device, then retry the same send once — never a retry loop, which would just hammer a
    /// device that is not coming back within this call. If the retry also fails, that error
    /// is returned.
    pub fn refresh(&mut self, model: &PanelModel, force: bool) -> Result<bool> {
        let frame = render(model, &self.theme, self.layout, &mut self.icons);
        let bytes = frame.as_bytes();
        let next_hash = hash_frame(bytes);

        if !should_send(self.last_hash, next_hash, force) {
            return Ok(false);
        }

        let mut fb = Framebuffer::new();
        fb.from_rgb24(bytes).map_err(|e| Error::Device(format!("building the panel framebuffer: {e}")))?;

        if self.display.send(&fb).is_err() {
            self.display.reset().map_err(|e| Error::Device(format!("resetting the panel display: {e}")))?;
            self.display.send(&fb).map_err(|e| Error::Device(format!("resending after a panel reset: {e}")))?;
        }

        self.last_hash = Some(next_hash);
        Ok(true)
    }

    /// Adds (or replaces) an icon pushed mid-session, so it renders on the *next*
    /// [`refresh`](Self::refresh) with no daemon restart. Forwards straight to the owned
    /// [`IconStore::insert_svg`] — nothing about the physical display or the USB interface
    /// is touched by adding an icon to an in-memory store, so this never reopens or
    /// reclaims it. Returns `false` if `svg` could not be parsed, in which case whatever
    /// was previously stored under `id`, if anything, is left in place.
    ///
    /// **Known gap:** [`IconStore`]'s rasterisation cache is private, with no per-id
    /// invalidation exposed to callers outside `crates/lcd`. If `id` was already
    /// rasterised by *this* `PanelDriver` earlier in the session (i.e. a slot bound to it
    /// was already drawn once) and Onshape now re-pushes *different* artwork under the
    /// same id, the stale pixels keep being served until the next restart — replacing the
    /// parsed tree does not by itself invalidate an already-cached rasterisation. This
    /// does not affect the case this method exists for: a previously-unseen id becoming
    /// renderable, which is the common one, since nothing can have been cached for an id
    /// that was never in the store to begin with.
    pub fn add_icon(&mut self, id: &str, svg: &str) -> bool {
        self.icons.insert_svg(id, svg)
    }
}

/// Whether a rendered frame is worth writing to the device: always when `force`, otherwise
/// only when its hash differs from the last one actually sent. Split out from
/// [`PanelDriver::refresh`] so the skip/send decision — the entire point of "event-driven,
/// not a continuous stream" — is testable with no `Display`, no USB, no device at all.
fn should_send(last: Option<u64>, next: u64, force: bool) -> bool {
    force || last != Some(next)
}

/// A cheap, process-local hash of a rendered frame's bytes, used only to detect "this frame
/// is byte-identical to the last one sent". Not meant to be stable across runs or resistant
/// to adversarial input — it never leaves this process.
fn hash_frame(bytes: &[u8]) -> u64 {
    let mut hasher = DefaultHasher::new();
    bytes.hash(&mut hasher);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalogue(commands: &[(&str, &str)]) -> Catalogue {
        Catalogue {
            action_set: "Assembly".to_string(),
            commands: commands
                .iter()
                .map(|&(id, label)| Command { id: id.to_string(), label: label.to_string(), group: String::new() })
                .collect(),
        }
    }

    /// Loads and flattens one ActionSet's tree from the real, committed Onshape capture —
    /// the artifact that actually exposed the group-prefix regression this module's
    /// `labelled` tests guard against. A hand-written fixture can assert whatever shape a
    /// test wants it to have; only the real capture proves the structural fact the bug
    /// turned on: `Default`'s tree nests `Sketch`/`Part Studio`/`Assembly` context groups
    /// but has no `"Default"` group of its own, while `Assembly`'s tree does have an
    /// `"Assembly"` group alongside those same two others.
    fn real_catalogue(action_set: &str) -> Catalogue {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../harvest/onshape-capture/commands-tree.json"
        );
        let raw = std::fs::read_to_string(path).expect("read committed capture; is it still there?");
        let doc: serde_json::Value = serde_json::from_str(&raw).expect("parse capture json");
        let tree = doc
            .get(action_set)
            .unwrap_or_else(|| panic!("capture must have a {action_set:?} ActionSet"));
        Catalogue::from_tree(action_set, tree)
    }

    #[test]
    fn no_catalogue_shows_v3dk_names_with_no_icons() {
        let mut b = Bindings::empty();
        b.set("Assembly", "V3DK_1", "extrude"); // even a bound slot falls back with no catalogue
        let model = build_model(None, &b, "Assembly", None);

        assert_eq!(model.slots.len(), SLOTS_KEYS12.len());
        for (slot, v3dk) in model.slots.iter().zip(SLOTS_KEYS12.iter()) {
            assert_eq!(slot.v3dk, *v3dk);
            assert_eq!(slot.label, *v3dk, "label should be the V3DK name with no catalogue");
            assert_eq!(slot.icon, None);
        }
    }

    #[test]
    fn unbound_slot_is_blank() {
        let cat = catalogue(&[("extrude", "Extrude")]);
        let b = Bindings::empty();
        let model = build_model(Some(&cat), &b, "Assembly", None);

        let slot = model.slots.iter().find(|s| s.v3dk == "V3DK_1").expect("slot exists");
        assert_eq!(slot.label, "");
        assert_eq!(slot.icon, None);
    }

    #[test]
    fn bound_id_present_in_catalogue_shows_command_label_and_icon() {
        let cat = catalogue(&[("extrude", "Extrude")]);
        let mut b = Bindings::empty();
        b.set("Assembly", "V3DK_1", "extrude");
        let model = build_model(Some(&cat), &b, "Assembly", None);

        let slot = model.slots.iter().find(|s| s.v3dk == "V3DK_1").expect("slot exists");
        assert_eq!(slot.label, "Extrude");
        assert_eq!(slot.icon.as_deref(), Some("extrude"));
    }

    /// This is the actual bug: the real `Default` ActionSet's catalogue nests every one of
    /// its commands under some other context group (`Sketch`, `Part Studio`, `Assembly`)
    /// and has no `"Default"` group of its own — so under the old, unconditional rule every
    /// single tile mismatched and got prefixed, truncating every label down to its group
    /// name (`"Part Studio: Sk…"` instead of `"Sketch"`). With no native group to contrast
    /// against, a mismatch carries no information, so nothing may be prefixed here.
    #[test]
    fn default_action_set_has_no_self_named_group_so_nothing_is_prefixed() {
        let cat = real_catalogue("Default");
        assert!(
            !cat.groups().contains(&"Default"),
            "test premise: the real Default catalogue must have no self-named group"
        );
        let extrude = cat.commands.iter().find(|c| c.id == "extrude").expect("real capture has extrude");
        assert!(!extrude.group.is_empty(), "test premise: extrude must carry some other group");

        let mut b = Bindings::empty();
        b.set("Default", "V3DK_1", "extrude");
        let model = build_model(Some(&cat), &b, "Default", None);

        let slot = model.slots.iter().find(|s| s.v3dk == "V3DK_1").expect("slot exists");
        assert_eq!(slot.label, extrude.label, "no native group exists, so nothing is out of place");
    }

    /// The exact footgun that motivated tracking `group`, still guarded now that a native
    /// group must exist for the mismatch to mean anything: the real `Assembly` catalogue
    /// does have a self-named `"Assembly"` group, so a command found under `Sketch` instead
    /// does nothing when pressed and must say so on the tile. The same catalogue's own
    /// `mate_FASTENED`, filed directly under `"Assembly"`, is the normal working case and
    /// must show its plain label with no noisy prefix eating into the ~100px tile.
    #[test]
    fn assembly_action_set_prefixes_a_foreign_group_but_not_its_own() {
        let cat = real_catalogue("Assembly");
        assert!(
            cat.groups().contains(&"Assembly"),
            "test premise: the real Assembly catalogue must have a self-named group"
        );

        let mut b = Bindings::empty();
        b.set("Assembly", "V3DK_1", "Sketch-extrude");
        b.set("Assembly", "V3DK_2", "mate_FASTENED");
        let model = build_model(Some(&cat), &b, "Assembly", None);

        let foreign = model.slots.iter().find(|s| s.v3dk == "V3DK_1").expect("slot exists");
        assert_eq!(foreign.label, "Sketch: Extrude", "a Sketch command bound while in Assembly must say so");

        let native = model.slots.iter().find(|s| s.v3dk == "V3DK_2").expect("slot exists");
        assert_eq!(native.label, "Fastened mate", "a command native to Assembly must not be prefixed");
    }

    /// A command with no group at all — every top-level heading itself, plus anything
    /// loaded from a pre-`group` on-disk catalogue — carries no information about where it
    /// applies, so it must never be prefixed either, even in an ActionSet (like the real
    /// `Assembly`) that does have a self-named group to contrast against.
    #[test]
    fn command_with_empty_group_is_never_prefixed() {
        let cat = real_catalogue("Assembly");
        let heading = cat.commands.iter().find(|c| c.id == "Sketch").expect("real capture has a Sketch heading");
        assert_eq!(heading.group, "", "test premise: a top-level heading carries no group");

        let mut b = Bindings::empty();
        b.set("Assembly", "V3DK_1", "Sketch");
        let model = build_model(Some(&cat), &b, "Assembly", None);

        let slot = model.slots.iter().find(|s| s.v3dk == "V3DK_1").expect("slot exists");
        assert_eq!(slot.label, heading.label, "an empty group must never be prefixed");
    }

    /// `PanelDriver::add_icon` is a one-line forward to `IconStore::insert_svg`, and
    /// `PanelDriver::open` needs a real display, so this exercises the same mechanism
    /// directly on an `IconStore` — device-free — rather than through a constructed
    /// `PanelDriver`. Proves the case `add_icon` exists for: a slot's model already
    /// references an icon id (per `build_model`'s rule that `icon` is `Some(id)` whenever
    /// the bound id is in the catalogue, whether or not artwork has arrived yet), the
    /// store doesn't have it yet, and adding it makes it renderable with no restart.
    #[test]
    fn add_icon_makes_a_previously_unknown_id_renderable() {
        let cat = catalogue(&[("extrude", "Extrude")]);
        let mut b = Bindings::empty();
        b.set("Assembly", "V3DK_1", "extrude");
        let model = build_model(Some(&cat), &b, "Assembly", None);
        let slot = model.slots.iter().find(|s| s.v3dk == "V3DK_1").expect("slot exists");
        assert_eq!(slot.icon.as_deref(), Some("extrude"), "the model already references the icon by id");

        let mut icons = IconStore::new();
        assert!(!icons.has("extrude"), "nothing has been pushed to the store yet");

        let svg_path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../harvest/onshape-capture/icons/extrude.svg"
        );
        let svg = std::fs::read_to_string(svg_path).expect("read a real committed icon");
        assert!(icons.insert_svg("extrude", &svg), "a real, committed SVG must parse");
        assert!(icons.has("extrude"), "the id must be renderable immediately, no restart needed");
    }

    #[test]
    fn bound_id_absent_from_catalogue_shows_raw_id_with_no_icon() {
        let cat = catalogue(&[("revolve", "Revolve")]); // "extrude" is not in this catalogue
        let mut b = Bindings::empty();
        b.set("Assembly", "V3DK_1", "extrude");
        let model = build_model(Some(&cat), &b, "Assembly", None);

        let slot = model.slots.iter().find(|s| s.v3dk == "V3DK_1").expect("slot exists");
        assert_eq!(slot.label, "extrude", "a stale binding must stay visible, not blank");
        assert_eq!(slot.icon, None);
    }

    #[test]
    fn pressed_marks_exactly_the_matching_slot() {
        let cat = catalogue(&[]);
        let b = Bindings::empty();
        let model = build_model(Some(&cat), &b, "Assembly", Some("V3DK_5"));

        for slot in &model.slots {
            assert_eq!(slot.pressed, slot.v3dk == "V3DK_5", "slot {} pressed state wrong", slot.v3dk);
        }
    }

    #[test]
    fn info_line_is_app_onshape_and_mode_is_the_action_set() {
        let model = build_model(None, &Bindings::empty(), "Assembly", None);
        assert_eq!(model.info.app, "Onshape");
        assert_eq!(model.info.mode, "Assembly");
    }

    /// The real finding behind `action_set`'s role: `"Default"` uses plain ids while
    /// `"Assembly"` prefixes them, so the same slot can be bound to differently-shaped ids
    /// per ActionSet and `build_model` must never look one up against the other's catalogue.
    #[test]
    fn bindings_and_catalogue_ids_are_never_crossed_between_action_sets() {
        let default_cat = Catalogue {
            action_set: "Default".to_string(),
            commands: vec![Command { id: "extrude".to_string(), label: "Extrude".to_string(), group: String::new() }],
        };
        let assembly_cat = Catalogue {
            action_set: "Assembly".to_string(),
            commands: vec![Command {
                id: "Sketch-extrude".to_string(),
                label: "Sketch Extrude".to_string(),
                group: String::new(),
            }],
        };
        let mut b = Bindings::empty();
        b.set("Default", "V3DK_1", "extrude");
        b.set("Assembly", "V3DK_1", "Sketch-extrude");

        let default_model = build_model(Some(&default_cat), &b, "Default", None);
        let assembly_model = build_model(Some(&assembly_cat), &b, "Assembly", None);

        assert_eq!(default_model.slots[0].label, "Extrude");
        assert_eq!(assembly_model.slots[0].label, "Sketch Extrude");
    }

    #[test]
    fn should_send_skips_unchanged_frames_unless_forced() {
        assert!(should_send(None, 42, false), "the very first frame must always send");
        assert!(!should_send(Some(42), 42, false), "an identical frame must be skipped");
        assert!(should_send(Some(42), 42, true), "force must send even when unchanged");
        assert!(should_send(Some(42), 43, false), "a changed frame must send");
    }

    #[test]
    #[ignore = "requires the real SpaceMouse Enterprise display"]
    fn refresh_skips_unchanged_frames_and_force_resends() {
        let mut driver = PanelDriver::open(Theme::dark(), IconStore::new()).expect("open display");
        let model = build_model(None, &Bindings::empty(), "Default", None);

        assert!(driver.refresh(&model, false).expect("first send"));
        assert!(!driver.refresh(&model, false).expect("unchanged, skip"));
        assert!(driver.refresh(&model, true).expect("forced resend"));
    }
}
