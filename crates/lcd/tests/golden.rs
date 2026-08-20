//! Golden-image regression tests for `crates/lcd`'s renderer.
//!
//! Six fixed `PanelModel`/`Theme` pairs are rendered and compared byte-for-byte against
//! committed PNGs in `tests/golden/`. Discipline, per the plan:
//!
//! - A golden is generated exactly once with `Rgb24Frame::to_png`, visually inspected by a
//!   human, and only then committed.
//! - If a golden file is missing, this test FAILS with instructions — it never silently
//!   creates the file and passes, because a self-creating golden test asserts nothing.
//! - Because glyph rasterisation depends on the resolved system font, the test prints the
//!   resolved font path and SKIPs (does not fail) if it isn't the NotoSans-Bold path the
//!   committed goldens were rendered against.
//!
//! To (re)generate the goldens after a deliberate layout change:
//! `cargo test -p lcd --test golden -- --ignored generate_goldens --nocapture`, then look at
//! every PNG under `tests/golden/` before committing.

use lcd::render::{font_path, render, Rgb24Frame};
use lcd::{IconMode, IconStore, InfoLine, Layout, PanelModel, Slot, Theme};

/// The exact font path the committed goldens were rendered against, per the LCD plan's
/// finding that `fc-match -f %{file} sans:bold` resolves to this on the dev machine.
const EXPECTED_FONT: &str = "/usr/share/fonts/noto/NotoSans-Bold.ttf";

fn golden_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
}

fn icons_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../harvest/onshape-capture/icons")
}

fn slot(v3dk: &str, label: &str, icon: Option<&str>) -> Slot {
    Slot { v3dk: v3dk.to_string(), label: label.to_string(), icon: icon.map(str::to_string), pressed: false }
}

/// Twelve labels paired with real, committed Onshape icon ids (verified present in
/// `harvest/onshape-capture/icons/`), so the goldens exercise the true SVG pipeline rather
/// than synthetic placeholder art.
const BOUND: [(&str, &str); 12] = [
    ("Extrude", "extrude"),
    ("Chamfer", "chamfer"),
    ("Circular Pattern", "circularPattern"),
    ("Center Arc", "CENTER_ARC"),
    ("Plane", "cPlane"),
    ("Boundary Surface", "boundarySurface"),
    ("Bridging Curve", "bridgingCurve"),
    ("Mirror", "assemblyMirror"),
    ("Linear Pattern", "assemblyLinearPattern"),
    ("Boolean", "booleanBodies"),
    ("Composite Curve", "compositeCurve"),
    ("Concentric", "CONCENTRIC"),
];

fn model_empty() -> PanelModel {
    PanelModel::default()
}

fn model_bound_icons() -> PanelModel {
    let slots = lcd::SLOTS_KEYS12
        .iter()
        .zip(BOUND.iter())
        .map(|(v3dk, (label, icon))| slot(v3dk, label, Some(icon)))
        .collect();
    PanelModel {
        info: InfoLine {
            app: "Onshape".to_string(),
            mode: "Part Studio".to_string(),
            ..Default::default()
        },
        slots,
    }
}

fn model_pressed() -> PanelModel {
    let mut model = model_bound_icons();
    model.slots[4].pressed = true;
    model
}

/// The routine case the real capture forces us to handle well: ~18% of commands per
/// ActionSet are custom FeatureScript features Onshape ships no icon for. Two of the twelve
/// slots here have `icon: None` and must read as deliberately laid out, not as a bound icon
/// tile missing its picture.
fn model_label_no_icon() -> PanelModel {
    let mut model = model_bound_icons();
    model.slots[2] = slot("V3DK_3", "My Custom Feature", None);
    model.slots[9] = slot("V3DK_10", "Team Macro", None);
    model
}

/// The daemon's exact failure mode, per the whole-branch review: `nlserver::panel::build_model`
/// sets `icon: Some(id)` whenever `id` exists in Onshape's *catalogue*, without checking
/// whether the `IconStore` actually holds *artwork* for it — unlike `smconf`'s model
/// builder, which gates on `icons.has(id)` and so never exercised this path. The id below is
/// deliberately absent from the 296-icon harvest, standing in for one of the ~18% of real
/// commands (custom FeatureScript features) Onshape ships no icon for. The renderer must lay
/// this tile out exactly like `label_no_icon`'s `icon: None` slots: label centred in the
/// whole tile, no empty icon-shaped void above it.
fn model_daemon_missing_icon() -> PanelModel {
    let mut model = model_bound_icons();
    model.slots[2] = slot("V3DK_3", "My Custom Feature", Some("definitely-not-in-the-store"));
    model
}

/// The two driver-state chips, over a realistic bound panel with a non-unity speed trim in
/// the mode text — the layout that has to survive all three at once.
fn model_chips(lock: bool, dominant: bool) -> PanelModel {
    let slots = lcd::SLOTS_KEYS12
        .iter()
        .zip(BOUND.iter())
        .map(|(v3dk, (label, icon))| slot(v3dk, label, Some(icon)))
        .collect();
    PanelModel {
        info: InfoLine {
            app: "Blender".to_string(),
            mode: "spnav ×1.3".to_string(),
            lock,
            dominant,
        },
        slots,
    }
}

fn theme_text_only() -> Theme {
    let mut theme = Theme::dark();
    theme.icon_mode = IconMode::TextOnly;
    theme
}

fn assert_golden(name: &str, frame: &Rgb24Frame) {
    let path = golden_dir().join(format!("{name}.png"));
    if !path.exists() {
        panic!(
            "golden image {path:?} does not exist.\n\
             This test never creates goldens automatically — generate it with:\n  \
             cargo test -p lcd --test golden -- --ignored generate_goldens --nocapture\n\
             then VISUALLY INSPECT tests/golden/{name}.png before committing it."
        );
    }

    let tmp = std::env::temp_dir().join(format!("lcd-golden-{name}-{}.png", std::process::id()));
    frame.to_png(&tmp).expect("failed to encode rendered frame to PNG");
    let got = std::fs::read(&tmp).expect("failed to read back the just-written PNG");
    let _ = std::fs::remove_file(&tmp);

    let want = std::fs::read(&path).unwrap_or_else(|e| panic!("failed to read {path:?}: {e}"));
    assert_eq!(
        got, want,
        "{name}: rendered frame no longer matches tests/golden/{name}.png byte-for-byte.\n\
         If this is an intentional layout change, regenerate with `generate_goldens`, \
         inspect the new PNG, and commit it."
    );
}

#[test]
fn goldens_match_committed_pngs() {
    let resolved = font_path();
    println!("resolved font (fc-match -f %{{file}} sans:bold): {resolved:?}");

    if resolved.as_deref() != Some(std::path::Path::new(EXPECTED_FONT)) {
        eprintln!(
            "SKIP goldens_match_committed_pngs: committed goldens were rendered against \
             {EXPECTED_FONT}, but this machine resolves sans:bold to {resolved:?}. Glyph \
             rasterisation is font-dependent, so a byte comparison would be meaningless here."
        );
        return;
    }

    let mut icons = IconStore::from_dir(&icons_dir());
    let layout = Layout::keys12();
    let dark = Theme::dark();

    assert_golden("empty", &render(&model_empty(), &dark, layout, &mut icons));
    assert_golden("bound_icons", &render(&model_bound_icons(), &dark, layout, &mut icons));
    assert_golden("pressed", &render(&model_pressed(), &dark, layout, &mut icons));
    assert_golden("label_no_icon", &render(&model_label_no_icon(), &dark, layout, &mut icons));
    assert_golden("daemon_missing_icon", &render(&model_daemon_missing_icon(), &dark, layout, &mut icons));
    assert_golden("text_only", &render(&model_bound_icons(), &theme_text_only(), layout, &mut icons));
    assert_golden("chips_lock", &render(&model_chips(true, false), &dark, layout, &mut icons));
    assert_golden("chips_dom", &render(&model_chips(false, true), &dark, layout, &mut icons));
    assert_golden("chips_both", &render(&model_chips(true, true), &dark, layout, &mut icons));
}

/// Not run by default. Regenerates every golden PNG unconditionally, so the developer can
/// look at each one before committing. Run with:
/// `cargo test -p lcd --test golden -- --ignored generate_goldens --nocapture`
#[test]
#[ignore]
fn generate_goldens() {
    let resolved = font_path();
    println!("resolved font (fc-match -f %{{file}} sans:bold): {resolved:?}");
    assert_eq!(
        resolved.as_deref(),
        Some(std::path::Path::new(EXPECTED_FONT)),
        "refusing to generate goldens against an unexpected font — they would not match \
         what ships in the repo"
    );

    std::fs::create_dir_all(golden_dir()).expect("create tests/golden");

    let mut icons = IconStore::from_dir(&icons_dir());
    let layout = Layout::keys12();
    let dark = Theme::dark();

    let cases: [(&str, PanelModel, Theme); 9] = [
        ("empty", model_empty(), dark),
        ("bound_icons", model_bound_icons(), dark),
        ("pressed", model_pressed(), dark),
        ("label_no_icon", model_label_no_icon(), dark),
        ("daemon_missing_icon", model_daemon_missing_icon(), dark),
        ("text_only", model_bound_icons(), theme_text_only()),
        ("chips_lock", model_chips(true, false), dark),
        ("chips_dom", model_chips(false, true), dark),
        ("chips_both", model_chips(true, true), dark),
    ];

    for (name, model, theme) in &cases {
        let frame = render(model, theme, layout, &mut icons);
        let path = golden_dir().join(format!("{name}.png"));
        frame.to_png(&path).unwrap_or_else(|e| panic!("write {path:?}: {e}"));
        println!("wrote {path:?} — inspect it before committing");
    }
}
