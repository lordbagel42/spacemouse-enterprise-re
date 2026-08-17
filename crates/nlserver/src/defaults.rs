//! Automatic default key bindings, so a SpaceMouse panel is useful in any Onshape mode
//! without the user hand-binding a single tile first.
//!
//! 3Dconnexion's own Windows driver ships a populated button bank per application out of
//! the box; opening a new mode there gives you working tiles immediately. Before this
//! module existed, switching Onshape tabs here showed empty tiles until a human bound
//! every slot by hand, ActionSet by ActionSet.
//!
//! The subtlety this module exists to get right: an Onshape ActionSet's catalogue is not
//! a flat list of commands valid in that mode. It is the *whole* catalogue, split into
//! top-level context groups (`Sketch`, `Part Studio`, `Assembly`, ...) — only the group
//! whose name matches the ActionSet actually does anything while that ActionSet is active.
//! Picking blindly from the unfiltered catalogue is how nine of twelve keys end up dead:
//! see [`crate::catalogue::Catalogue::in_group`] for the full story.

use crate::bindings::Bindings;
use crate::catalogue::{Catalogue, Command};
use std::collections::HashSet;

/// The only two navlib key codes Onshape's own client names by constant —
/// `V3DK_FIT = 31` and `V3DK_MENU = 30` (`harvest/3DconnexionJS-0.6.0.js` lines 29-30; see
/// also `Onshape-3DxWare-Protocol.md` §3.4 and this repo's `SpaceMouse-Enterprise-Protocol.md`
/// §2.5, which notes the `Buttons.strings` index — 14/15 for these same two keys — is a
/// *different* numbering space and must not be used here). Neither key has a matching entry
/// anywhere in Onshape's pushed command catalogue (there is no "fit view" or "open menu"
/// command to bind), so `commands.activeCommand` has nothing to point at; their only
/// possible dispatch path is `events.keyPress`/`events.keyRelease`, via the `key:<n>`
/// binding form `Session::press`/`Session::release` understand.
///
/// Every other physical key past the twelve numbered ones — `TOP`, `LEFT`, `RIGHT`,
/// `FRONT`, `BOTTOM`, `BACK`, `ISO1`, `ISO2`, `ROLL_CW`, `ROLL_CCW`, and the rest — is
/// deliberately left out of this table: its navlib code is not known, and guessing one
/// would produce a silent no-op the user could not tell apart from a bug. See
/// `crates/nlserver/README.md` for how to bind those anyway, once their code is known.
pub const FIXED_KEY_DEFAULTS: [(&str, &str); 2] = [("V3DK_FIT", "key:31"), ("V3DK_MENU", "key:30")];

/// True for an entry that is an actual, potentially bindable command rather than a
/// heading. Headings — a top-level context group (`"Sketch"`) or the intermediate
/// `"Commands"` wrapper Onshape nests under it (`"Action_Id_Sketch"`) — always carry
/// `group == ""` (see [`Command`]'s docs), so that alone is nearly always sufficient. The
/// id-prefix check is kept as a second, independent signal: it costs nothing here and
/// keeps this predicate correct even if a future catalogue shape ever left a heading's
/// `group` non-empty.
fn is_bindable(c: &Command) -> bool {
    !c.group.is_empty() && !c.id.starts_with("Action_Id_")
}

/// The ordered list of candidate commands `default_bindings_for` should choose slots
/// from, before icon preference is applied — rule 1 of its selection order.
///
/// Prefers the group whose name matches `cat.action_set` (the commands that actually do
/// something while this ActionSet is active). Falls back to the largest non-empty group
/// when no group matches the ActionSet's own name — this is the normal case for the
/// `Default` ActionSet, whose commands all sit nested under other groups' names, never
/// its own. Falls back to every bindable command in the catalogue, group notwithstanding,
/// only if every group turns out to be empty of bindable commands too.
fn source_commands(cat: &Catalogue) -> Vec<&Command> {
    let matching: Vec<&Command> = cat
        .in_group(cat.action_set.as_str())
        .filter(|c| is_bindable(c))
        .collect();
    if !matching.is_empty() {
        return matching;
    }

    let mut best: Option<(&str, usize)> = None;
    for group in cat.groups().into_iter().filter(|g| !g.is_empty()) {
        let count = cat.in_group(group).filter(|c| is_bindable(c)).count();
        if count == 0 {
            continue;
        }
        if best.is_none_or(|(_, best_count)| count > best_count) {
            best = Some((group, count));
        }
    }
    if let Some((group, _)) = best {
        return cat.in_group(group).filter(|c| is_bindable(c)).collect();
    }

    cat.commands.iter().filter(|c| is_bindable(c)).collect()
}

/// Choose sensible default bindings for one ActionSet from what Onshape pushed.
///
/// Returns at most 12 `(v3dk slot name, command id)` pairs, in [`lcd::SLOTS_KEYS12`]
/// order — fewer only when the catalogue does not have 12 usable commands to offer, never
/// a panic. See the module docs and [`source_commands`] for how the source command list
/// is chosen; within that list, commands with icon artwork are preferred (a tile with an
/// icon reads at a glance; one without still works, so icon-less commands fill any slots
/// left over rather than leaving a tile blank) while the catalogue's own relative order is
/// preserved throughout, and a command id is never bound to two slots.
pub fn default_bindings_for(
    cat: &Catalogue,
    icons_available: &dyn Fn(&str) -> bool,
) -> Vec<(String, String)> {
    let source = source_commands(cat);

    let mut with_icon = Vec::new();
    let mut without_icon = Vec::new();
    for c in source {
        if icons_available(&c.id) {
            with_icon.push(c);
        } else {
            without_icon.push(c);
        }
    }

    let mut seen_ids = HashSet::new();
    let mut chosen: Vec<&Command> = Vec::new();
    for c in with_icon.into_iter().chain(without_icon) {
        if chosen.len() >= lcd::SLOTS_KEYS12.len() {
            break;
        }
        if seen_ids.insert(c.id.as_str()) {
            chosen.push(c);
        }
    }

    chosen
        .into_iter()
        .zip(lcd::SLOTS_KEYS12.iter())
        .map(|(c, slot)| (slot.to_string(), c.id.clone()))
        .collect()
}

/// Fill in defaults for any ActionSet that has NO bindings at all, leaving every existing
/// binding untouched. Returns the names of the ActionSets it actually populated (an
/// ActionSet whose catalogue yields zero usable commands is left out of the list, since
/// nothing was written for it).
///
/// CRITICAL SAFETY RULE: an ActionSet with even a single existing binding is the user's
/// hand-tuned configuration and is never modified — only an ActionSet with no bindings at
/// all is eligible. This is checked per-catalogue via [`lcd::SLOTS_KEYS12`], the complete
/// set of slot names this whole system binds, so an ActionSet section that exists in
/// `bindings` but happens to hold zero slots (e.g. every slot was cleared by hand) is
/// still treated as having no bindings, and thus still eligible.
///
/// An ActionSet that gets the twelve numbered keys filled in this way also gets
/// [`FIXED_KEY_DEFAULTS`] filled alongside them — `V3DK_FIT`/`V3DK_MENU` are not part of
/// [`lcd::SLOTS_KEYS12`] and so are not what the eligibility check above looks at, but each
/// is still only ever set when that *specific* slot is empty, never when it already holds
/// anything (a prior default or a hand-picked override survives untouched either way). An
/// ActionSet whose numbered keys yield no defaults at all (`defaults.is_empty()`) gets
/// neither — nothing is written for it, exactly as before this table existed.
pub fn populate_missing(
    bindings: &mut Bindings,
    catalogues: &[&Catalogue],
    icons_available: &dyn Fn(&str) -> bool,
) -> Vec<String> {
    let mut populated = Vec::new();
    for cat in catalogues {
        let action_set = cat.action_set.as_str();
        let has_any_binding = lcd::SLOTS_KEYS12
            .iter()
            .any(|slot| bindings.get(action_set, slot).is_some());
        if has_any_binding {
            continue;
        }

        let defaults = default_bindings_for(cat, icons_available);
        if defaults.is_empty() {
            continue;
        }
        for (slot, command_id) in &defaults {
            bindings.set(action_set, slot, command_id);
        }
        for (slot, value) in FIXED_KEY_DEFAULTS {
            if bindings.get(action_set, slot).is_none() {
                bindings.set(action_set, slot, value);
            }
        }
        populated.push(cat.action_set.clone());
    }
    populated
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Loads the committed real Onshape capture (two ActionSets: `Default`, `Assembly`),
    /// parsed once per call so tests stay independent. This is the same file
    /// `catalogue.rs`'s own tests use — see it for the real, verified shape (groups
    /// `Sketch`(53), `Part Studio`(107), `Assembly`(33), `Default`(0) inside the
    /// `Assembly` ActionSet's tree).
    fn real_capture() -> serde_json::Value {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../harvest/onshape-capture/commands-tree.json"
        );
        let raw = fs::read_to_string(path).expect("read committed capture; is it still there?");
        serde_json::from_str(&raw).expect("parse capture json")
    }

    fn assembly_catalogue() -> Catalogue {
        let doc = real_capture();
        let tree = doc.get("Assembly").expect("capture must have an \"Assembly\" ActionSet");
        Catalogue::from_tree("Assembly", tree)
    }

    /// Every icon exists — isolates ordering/grouping behaviour from icon preference.
    fn all_icons(_id: &str) -> bool {
        true
    }

    fn no_icons(_id: &str) -> bool {
        false
    }

    #[test]
    fn assembly_defaults_are_all_from_the_assembly_group() {
        let cat = assembly_catalogue();
        let picks = default_bindings_for(&cat, &all_icons);

        assert_eq!(picks.len(), 12, "expected a full panel of 12 defaults");

        let assembly_ids: HashSet<&str> = cat.in_group("Assembly").map(|c| c.id.as_str()).collect();
        for (_, id) in &picks {
            assert!(
                assembly_ids.contains(id.as_str()),
                "{id} is not one of the Assembly group's own commands"
            );
        }
        assert!(
            picks.iter().any(|(_, id)| id == "mate_FASTENED"),
            "a real Assembly-group command must be picked"
        );

        let sketch_ids: HashSet<&str> = cat.in_group("Sketch").map(|c| c.id.as_str()).collect();
        let part_studio_ids: HashSet<&str> =
            cat.in_group("Part Studio").map(|c| c.id.as_str()).collect();
        for (_, id) in &picks {
            assert!(!sketch_ids.contains(id.as_str()), "{id} leaked in from Sketch");
            assert!(!part_studio_ids.contains(id.as_str()), "{id} leaked in from Part Studio");
        }
    }

    #[test]
    fn no_heading_ids_are_ever_picked() {
        let cat = assembly_catalogue();
        let picks = default_bindings_for(&cat, &all_icons);
        for (_, id) in &picks {
            assert_ne!(id, "Sketch");
            assert_ne!(id, "Action_Id_Sketch");
            assert_ne!(id, "Part Studio");
            assert!(!id.starts_with("Action_Id_"), "{id} looks like a heading wrapper id");
        }
    }

    #[test]
    fn picks_have_no_duplicate_command_ids() {
        let cat = assembly_catalogue();
        let picks = default_bindings_for(&cat, &all_icons);
        let ids: HashSet<&str> = picks.iter().map(|(_, id)| id.as_str()).collect();
        assert_eq!(ids.len(), picks.len(), "a command id was bound to more than one slot");
    }

    #[test]
    fn slots_come_back_in_slots_keys12_order() {
        let cat = assembly_catalogue();
        let picks = default_bindings_for(&cat, &all_icons);
        let slots: Vec<&str> = picks.iter().map(|(slot, _)| slot.as_str()).collect();
        let expected: Vec<&str> = lcd::SLOTS_KEYS12.iter().take(slots.len()).copied().collect();
        assert_eq!(slots, expected);
    }

    #[test]
    fn fills_all_12_slots_even_with_no_icon_artwork_at_all() {
        let cat = assembly_catalogue();
        let picks = default_bindings_for(&cat, &no_icons);
        assert_eq!(
            picks.len(),
            12,
            "icon-less commands must fill remaining slots rather than leaving them blank"
        );
    }

    #[test]
    fn prefers_commands_with_icon_artwork_over_those_without() {
        let cat = assembly_catalogue();
        let assembly_commands: Vec<&Command> = cat.in_group("Assembly").collect();

        // Onshape's real capture is missing icon artwork for some commands; pick one
        // known-present id per side deterministically instead of depending on that.
        let has_icon = |id: &str| assembly_commands.iter().take(3).any(|c| c.id == id);
        let picks = default_bindings_for(&cat, &has_icon);

        let with_icon_ids: HashSet<&str> = assembly_commands
            .iter()
            .take(3)
            .map(|c| c.id.as_str())
            .collect();
        let picked_ids: Vec<&str> = picks.iter().map(|(_, id)| id.as_str()).collect();

        for id in &with_icon_ids {
            assert!(
                picked_ids.contains(id),
                "a command with icon artwork ({id}) must be included ahead of icon-less ones"
            );
        }
        // The icon-bearing commands must appear before any icon-less command, since
        // catalogue order is preserved within each preference bucket and this catalogue's
        // first three Assembly commands are exactly the icon-bearing ones here.
        let first_non_icon_pos = picked_ids
            .iter()
            .position(|id| !with_icon_ids.contains(id))
            .unwrap_or(picked_ids.len());
        let last_icon_pos = picked_ids
            .iter()
            .rposition(|id| with_icon_ids.contains(id))
            .unwrap_or(0);
        assert!(
            last_icon_pos < first_non_icon_pos,
            "icon-bearing commands must sort ahead of icon-less ones: {picked_ids:?}"
        );
    }

    /// The `Default` ActionSet has no group of its own — every command sits nested under
    /// `Sketch`, `Part Studio`, or `Assembly` instead (see the module docs). This proves
    /// the fallback to the largest non-empty group, `Part Studio` with 107 commands.
    #[test]
    fn default_action_set_falls_back_to_the_largest_group() {
        let doc = real_capture();
        let tree = doc.get("Assembly").expect("capture must have an \"Assembly\" ActionSet");
        let cat = Catalogue::from_tree("Default", tree);
        assert!(
            !cat.groups().contains(&"Default"),
            "sanity check: no leaf command is ever tagged with the group name \"Default\""
        );

        let picks = default_bindings_for(&cat, &all_icons);
        assert_eq!(picks.len(), 12);

        let part_studio_ids: HashSet<&str> =
            cat.in_group("Part Studio").map(|c| c.id.as_str()).collect();
        for (_, id) in &picks {
            assert!(
                part_studio_ids.contains(id.as_str()),
                "{id} should come from the largest group, Part Studio"
            );
        }
    }

    /// What a Part Studio tab's own panel should show: build a catalogue the way `smnld`
    /// would for a `Part Studio` ActionSet push, from the real capture's own tree (the
    /// same underlying command tree Onshape sends regardless of which ActionSet is
    /// active; only the ActionSet name pushed alongside it differs).
    #[test]
    fn part_studio_action_set_picks_from_its_own_group() {
        let doc = real_capture();
        let tree = doc.get("Assembly").expect("capture must have an \"Assembly\" ActionSet");
        let cat = Catalogue::from_tree("Part Studio", tree);

        let picks = default_bindings_for(&cat, &all_icons);
        assert_eq!(picks.len(), 12);

        let part_studio_ids: HashSet<&str> =
            cat.in_group("Part Studio").map(|c| c.id.as_str()).collect();
        for (_, id) in &picks {
            assert!(part_studio_ids.contains(id.as_str()), "{id} is not a Part Studio command");
        }
    }

    #[test]
    fn fewer_than_12_usable_commands_returns_fewer_pairs_not_a_panic() {
        let cat = Catalogue {
            action_set: "Tiny".to_string(),
            commands: vec![
                Command { id: "a".to_string(), label: "A".to_string(), group: "Tiny".to_string() },
                Command { id: "b".to_string(), label: "B".to_string(), group: "Tiny".to_string() },
                Command { id: "c".to_string(), label: "C".to_string(), group: "Tiny".to_string() },
            ],
        };
        let picks = default_bindings_for(&cat, &all_icons);
        assert_eq!(picks.len(), 3);
        assert_eq!(picks[0], ("V3DK_1".to_string(), "a".to_string()));
        assert_eq!(picks[2], ("V3DK_3".to_string(), "c".to_string()));
    }

    #[test]
    fn empty_catalogue_yields_no_defaults_without_panicking() {
        let cat = Catalogue { action_set: "Empty".to_string(), commands: vec![] };
        let picks = default_bindings_for(&cat, &all_icons);
        assert!(picks.is_empty());
    }

    #[test]
    fn populate_missing_never_touches_a_set_with_one_existing_binding() {
        let cat = assembly_catalogue();
        let mut bindings = Bindings::empty();
        bindings.set("Assembly", "V3DK_1", "hand-picked-command");

        let populated = populate_missing(&mut bindings, &[&cat], &all_icons);

        assert!(populated.is_empty(), "an ActionSet with any existing binding must not be touched");
        assert_eq!(bindings.get("Assembly", "V3DK_1"), Some("hand-picked-command"));
        assert_eq!(
            bindings.get("Assembly", "V3DK_2"),
            None,
            "no other slot may have been filled in either — the whole set is left alone"
        );
    }

    #[test]
    fn populate_missing_fills_a_set_with_no_bindings_at_all() {
        let cat = assembly_catalogue();
        let mut bindings = Bindings::empty();
        assert!(bindings.action_sets().is_empty());

        let populated = populate_missing(&mut bindings, &[&cat], &all_icons);

        assert_eq!(populated, vec!["Assembly".to_string()]);
        assert!(bindings.get("Assembly", "V3DK_1").is_some());
        assert!(bindings.get("Assembly", "V3DK_12").is_some());
        let bound_ids: Vec<&str> = lcd::SLOTS_KEYS12
            .iter()
            .filter_map(|slot| bindings.get("Assembly", slot))
            .collect();
        assert!(
            bound_ids.contains(&"mate_FASTENED"),
            "a real Assembly-group command must have been bound"
        );
    }

    #[test]
    fn populate_missing_also_seeds_fit_and_menu_for_a_freshly_populated_set() {
        let cat = assembly_catalogue();
        let mut bindings = Bindings::empty();

        populate_missing(&mut bindings, &[&cat], &all_icons);

        assert_eq!(bindings.get("Assembly", "V3DK_FIT"), Some("key:31"));
        assert_eq!(bindings.get("Assembly", "V3DK_MENU"), Some("key:30"));
    }

    #[test]
    fn populate_missing_preserves_a_hand_set_fit_binding_even_when_the_rest_gets_filled() {
        let cat = assembly_catalogue();
        let mut bindings = Bindings::empty();
        // The 12 numbered keys are still empty, so the set stays eligible — but FIT was
        // already given a value by hand (or a previous run) and must survive untouched.
        bindings.set("Assembly", "V3DK_FIT", "key:999");

        let populated = populate_missing(&mut bindings, &[&cat], &all_icons);

        assert_eq!(populated, vec!["Assembly".to_string()]);
        assert_eq!(
            bindings.get("Assembly", "V3DK_FIT"),
            Some("key:999"),
            "an existing FIT binding must never be overwritten by the default"
        );
        assert_eq!(
            bindings.get("Assembly", "V3DK_MENU"),
            Some("key:30"),
            "MENU still gets its default since it was never set"
        );
        assert!(bindings.get("Assembly", "V3DK_1").is_some(), "numbered keys still get populated");
    }

    #[test]
    fn populate_missing_leaves_other_untouched_sets_alone_while_filling_the_rest() {
        let cat = assembly_catalogue();
        let mut untouched_cat = cat.clone();
        untouched_cat.action_set = "AlreadyBound".to_string();

        let mut bindings = Bindings::empty();
        bindings.set("AlreadyBound", "V3DK_1", "keep-me");

        let populated = populate_missing(&mut bindings, &[&cat, &untouched_cat], &all_icons);

        assert_eq!(populated, vec!["Assembly".to_string()]);
        assert_eq!(bindings.get("AlreadyBound", "V3DK_1"), Some("keep-me"));
        assert_eq!(bindings.get("AlreadyBound", "V3DK_2"), None);
        assert!(bindings.get("Assembly", "V3DK_1").is_some());
    }
}
