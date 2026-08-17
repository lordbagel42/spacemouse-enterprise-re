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
use crate::catalogue::Catalogue;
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
                        Some(cmd) => (cmd.label.clone(), Some(id.to_string())),
                        None => (id.to_string(), None),
                    },
                },
            };
            Slot { v3dk: v3dk.to_string(), label, icon, pressed: pressed == Some(v3dk) }
        })
        .collect();

    PanelModel {
        info: InfoLine { app: "Onshape".to_string(), mode: action_set.to_string() },
        slots,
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
    use crate::catalogue::Command;

    fn catalogue(commands: &[(&str, &str)]) -> Catalogue {
        Catalogue {
            action_set: "Assembly".to_string(),
            commands: commands.iter().map(|&(id, label)| Command { id: id.to_string(), label: label.to_string() }).collect(),
        }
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
        let default_cat =
            Catalogue { action_set: "Default".to_string(), commands: vec![Command { id: "extrude".to_string(), label: "Extrude".to_string() }] };
        let assembly_cat = Catalogue {
            action_set: "Assembly".to_string(),
            commands: vec![Command { id: "Sketch-extrude".to_string(), label: "Sketch Extrude".to_string() }],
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
