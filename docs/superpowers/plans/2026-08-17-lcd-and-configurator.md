# LCD, Dispatch and Configurator — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Put Onshape's own labels and icons on the SpaceMouse Enterprise's 640×150 LCD, make the twelve function keys run those commands, and ship `smconf`, a native configurator for binding them.

**Architecture:** A new pure crate `crates/lcd` renders `PanelModel + Theme -> 640×150 RGB24` with no I/O. `crates/nlserver` (the `smnld` daemon) persists the catalogue Onshape pushes, loads bindings, drives the real panel, and dispatches commands. A new `crates/smconf` is an `eframe` app whose live preview calls the same renderer, so it is byte-accurate by construction.

**Tech Stack:** Rust 2021. `resvg` 0.48 + `tiny-skia` 0.12 (SVG rasterisation), `fontdue` 0.9 (glyphs), `eframe`/`egui` **0.32**, `toml` 1, `serde` 1.

**Spec:** [`docs/superpowers/specs/2026-08-17-lcd-and-configurator-design.md`](../specs/2026-08-17-lcd-and-configurator-design.md)

## Verified before planning

These were compiled and run against real data, not assumed:

- **All 296 captured Onshape icons rasterise, zero blanks**, via `usvg::Tree::from_str` +
  `resvg::render` into a `tiny_skia::Pixmap`. A malformed SVG returns `None` rather than
  panicking.
- **`fc-match -f %{file} sans:bold`** returns `/usr/share/fonts/noto/NotoSans-Bold.ttf` on
  this machine; `fontdue` parses it and rasterises `'E'` at 18px to 9×13 with 94 inked pixels.
- **`eframe` 0.36 does NOT build here** — it requires rustc 1.95 and this machine has
  **rustc 1.89.0**. `eframe` **0.32** resolves, compiles and links. Pin 0.32. Do not bump it.
- `spacemouse::Framebuffer::from_rgb24` requires exactly `640*150*3` bytes and errors otherwise.

## Global Constraints

- **Panel is 640×150.** `PANEL_W`/`PANEL_H` come from `spacemouse`; never hardcode.
- **RGB24 out.** `crates/lcd` emits `640*150*3` bytes and never touches USB, deflate or the device.
- **Event-driven frames only.** A frame goes out on change (mode, binding, key press/release) plus a 30 s insurance resend. Never a continuous stream: saturating this full-speed device starves other USB devices on the same controller.
- **Icons are SVG**, base64 in the wire frames, joined to commands by `id`.
- **Bindings are per-ActionSet**, keyed by V3DK slot name, valued with an Onshape command `id`.
- **Never panic on catalogue, binding or SVG input.** All three are external data.
- **Pin `eframe = "0.32"`** — 0.36 needs a newer rustc than is installed.
- **Do not run `git add`/`git commit`** — the controller commits. Do not dispatch subagents.
- **A `smnld` daemon may be running on 8181/8182.** Do not kill it, do not bind those ports.
- **A real SpaceMouse is at /dev/hidraw4.** No test may depend on it; hardware tests are `#[ignore]`.

## File Structure

```
crates/lcd/
  src/lib.rs        re-exports; Rgb24Frame; PANEL constants re-exported from spacemouse
  src/theme.rs      Theme, colour parsing, built-in dark/light
  src/model.rs      Slot, InfoLine, PanelModel, Layout, SLOTS_KEYS12
  src/icons.rs      IconStore: id -> usvg::Tree, cache keyed by (id, w, h)
  src/render.rs     draw info line + tile grid -> Rgb24Frame
  tests/golden/     committed PNGs for layout regression
crates/nlserver/
  src/catalogue.rs  persist + load what Onshape pushes (atomic writes)
  src/bindings.rs   bindings.toml parse + mtime reload
  src/panel.rs      owns Display, builds PanelModel, decides when to redraw
  (session.rs)      gains: catalogue capture hooks, activeCommand dispatch
crates/smconf/
  src/main.rs       eframe app: slot grid, command browser, live preview
  src/app.rs        state + layout
```

---

### Task 1: `crates/lcd` — model and theme

**Files:** create `crates/lcd/Cargo.toml`, `src/lib.rs`, `src/model.rs`, `src/theme.rs`.

**Produces:**
```rust
// model.rs
pub struct Slot { pub v3dk: String, pub label: String, pub icon: Option<String>, pub pressed: bool }
pub struct InfoLine { pub app: String, pub mode: String }
pub struct PanelModel { pub info: InfoLine, pub slots: Vec<Slot> }
pub struct Layout { pub cols: usize, pub rows: usize }
impl Layout { pub fn keys12() -> Layout }               // 6 cols x 2 rows
pub const SLOTS_KEYS12: [&str; 12];                      // V3DK_1 ..= V3DK_12
// theme.rs
pub struct Rgba(pub u8, pub u8, pub u8, pub u8);
pub struct Theme { pub back: Rgba, pub fore: Rgba, pub button_back: Rgba,
                   pub button_fore: Rgba, pub button_border: Rgba,
                   pub button_press_back: Rgba, pub info_back: Rgba, pub accent: Rgba,
                   pub text_size: TextSize, pub icon_mode: IconMode, pub posterize: bool }
pub enum TextSize { Small, Medium, Large }
pub enum IconMode { IconsAndText, TextOnly, IconOnly }
impl Theme { pub fn dark() -> Theme; pub fn light() -> Theme;
             pub fn from_ini(s: &str, section: &str) -> Result<Theme, ThemeError>; }
pub fn parse_argb(s: &str) -> Option<Rgba>   // "#ff1b1f27" -> Rgba(0x1b,0x1f,0x27,0xff)
```

Colour strings are `#aarrggbb`, matching `tools/theme.ini`. Note the **alpha comes first**;
getting the channel order wrong is the obvious bug here and the tests below pin it.

**Tests (write these first, verbatim):**
```rust
#[test]
fn parses_argb_with_alpha_first() {
    let c = parse_argb("#ff1b1f27").unwrap();
    assert_eq!((c.0, c.1, c.2, c.3), (0x1b, 0x1f, 0x27, 0xff), "channel order wrong");
    assert_eq!(parse_argb("#cb484848").unwrap().3, 0xcb, "alpha not read");
}
#[test]
fn rejects_malformed_colours_without_panicking() {
    for s in ["", "#", "#fff", "ff1b1f27", "#gg1b1f27", "#ff1b1f2"] {
        assert!(parse_argb(s).is_none(), "accepted {s:?}");
    }
}
#[test]
fn the_shipped_themes_differ_and_dark_is_dark() {
    let d = Theme::dark(); let l = Theme::light();
    assert_ne!((d.back.0, d.back.1, d.back.2), (l.back.0, l.back.1, l.back.2));
    let lum = |c: &Rgba| c.0 as u32 + c.1 as u32 + c.2 as u32;
    assert!(lum(&d.back) < lum(&l.back), "dark theme is not darker than light");
    assert!(lum(&d.fore) > lum(&d.back), "dark theme text would be invisible");
}
#[test]
fn parses_the_shims_own_theme_ini_section() {
    let ini = "[dark]\nBackColor = #ff0d1017\nForeColor = #ffe6eaf2\n\
               ButtonBackColor = #ff1b1f27\nButtonPressBackColor = #ff248dcf\n\
               TextSize = Small\nIconMode = IconsAndText\nPosterize = 1\n";
    let t = Theme::from_ini(ini, "dark").expect("parse");
    assert_eq!((t.back.0, t.back.1, t.back.2), (0x0d, 0x10, 0x17));
    assert_eq!((t.button_press_back.0, t.button_press_back.1, t.button_press_back.2),
               (0x24, 0x8d, 0xcf));
    assert!(matches!(t.icon_mode, IconMode::IconsAndText));
    assert!(t.posterize);
}
#[test]
fn an_unknown_key_is_ignored_not_fatal() {
    let ini = "[dark]\nBackColor = #ff000000\nWhatIsThis = 42\n";
    assert!(Theme::from_ini(ini, "dark").is_ok(), "unknown key should not be fatal");
}
#[test]
fn a_missing_section_is_an_error() {
    assert!(Theme::from_ini("[dark]\nBackColor = #ff000000\n", "amber").is_err());
}
#[test]
fn keys12_is_twelve_slots_in_a_six_by_two_grid() {
    assert_eq!(SLOTS_KEYS12.len(), 12);
    let l = Layout::keys12();
    assert_eq!((l.cols, l.rows), (6, 2));
    assert_eq!(l.cols * l.rows, SLOTS_KEYS12.len());
}
```
Unspecified theme keys fall back to `Theme::dark()`'s value. Verify with
`cargo test -p lcd` and `cargo clippy -p lcd --all-targets -- -D warnings`.

---

### Task 2: `crates/lcd` — the icon store

**Files:** create `crates/lcd/src/icons.rs`.

**Produces:**
```rust
pub struct IconStore { /* private */ }
impl IconStore {
    pub fn new() -> IconStore;
    pub fn from_dir(dir: &std::path::Path) -> IconStore;   // loads *.svg, id = file stem
    pub fn insert_svg(&mut self, id: &str, svg: &str) -> bool;  // false if unparseable
    pub fn len(&self) -> usize;
    pub fn is_empty(&self) -> bool;
    pub fn has(&self, id: &str) -> bool;
    /// Rasterise to w*h RGBA8, cached. None if the id is unknown or rasterisation failed.
    pub fn raster(&mut self, id: &str, w: u32, h: u32) -> Option<&[u8]>;
    pub fn cache_len(&self) -> usize;
}
```

Rasterisation, verified working in a spike — use this shape:
```rust
let opt = resvg::usvg::Options::default();
let tree = resvg::usvg::Tree::from_str(svg, &opt).ok()?;
let size = tree.size();
let s = (w as f32 / size.width()).min(h as f32 / size.height());
let mut pm = tiny_skia::Pixmap::new(w, h)?;
let tx = (w as f32 - size.width() * s) / 2.0;
let ty = (h as f32 - size.height() * s) / 2.0;
resvg::render(&tree, tiny_skia::Transform::from_translate(tx, ty).pre_scale(s, s), &mut pm.as_mut());
```
Aspect ratio is preserved and the glyph centred — icons are square-ish but tiles are not.

**Tests:** parse+rasterise a real icon from `harvest/onshape-capture/icons/extrude.svg` and
assert >20 non-transparent pixels; assert `raster` twice returns identical bytes and
`cache_len()` grows by exactly 1; assert a different size is a separate cache entry;
assert `insert_svg("x", "not an svg")` returns false and `raster("x", …)` is `None`;
assert `raster("never-inserted", …)` is `None`; assert `from_dir` on the committed icon
directory loads 296 and every one rasterises at 40×40 (this is the regression guard for the
whole icon pipeline). Mark the 296-icon test `#[ignore]` **only** if the directory is absent;
it exists in this repo, so it should run.

---

### Task 3: `crates/lcd` — the renderer

**Files:** create `crates/lcd/src/render.rs`, `crates/lcd/tests/golden.rs`, `crates/lcd/tests/golden/*.png`.

**Consumes:** Tasks 1 and 2. **Produces:**
```rust
pub struct Rgb24Frame(Vec<u8>);           // exactly PANEL_W*PANEL_H*3
impl Rgb24Frame { pub fn as_bytes(&self) -> &[u8]; pub fn to_png(&self, path: &Path) -> std::io::Result<()>; }
pub fn render(model: &PanelModel, theme: &Theme, layout: Layout, icons: &mut IconStore) -> Rgb24Frame;
```

Layout: an info line across the top (height ≈ 26 px) drawn in `info_back`, showing
`info.app` left-aligned and `info.mode` right-aligned in `accent`. Below it, a
`layout.cols × layout.rows` grid of tiles filling the remaining height, each inset by 2 px,
filled `button_back` (or `button_press_back` when `slot.pressed`), outlined
`button_border`, with the icon centred in the upper portion and the label centred beneath in
`button_fore`. `IconMode::TextOnly` skips the icon and centres the label; `IconOnly` skips
the label. A label too wide for its tile is truncated with an ellipsis rather than overflowing.

**Tests:** assert the frame is exactly `PANEL_W*PANEL_H*3` bytes; assert an all-empty model
renders every pixel as the theme background; assert a pressed slot changes pixels inside
that tile's rect and leaves other tiles byte-identical (this is the press-highlight
regression test and it must compare tile sub-rects, not the whole frame); assert a label
longer than the tile does not write outside the tile's bounds.

**Golden images:** render five fixed models — empty, twelve bound tiles with icons, one
pressed, a stale binding (label present, icon missing), and `TextOnly` — and compare against
committed PNGs byte-for-byte. Generate them once with `to_png`, eyeball them, commit them,
then assert equality thereafter. If a golden file is absent, the test must FAIL with a
message telling the developer to generate and inspect it — never silently create and pass.

---

### Task 4: `crates/nlserver` — catalogue persistence

**Files:** create `crates/nlserver/src/catalogue.rs`.

**Produces:**
```rust
pub struct Command { pub id: String, pub label: String }
pub struct Catalogue { pub action_set: String, pub commands: Vec<Command> }
impl Catalogue { pub fn from_tree(action_set: &str, tree: &serde_json::Value) -> Catalogue; }
pub struct CatalogueStore { /* root dir */ }
impl CatalogueStore {
    pub fn new(root: PathBuf) -> CatalogueStore;
    pub fn default_root() -> PathBuf;                       // $XDG_DATA_HOME/smnld/catalogue
    pub fn save_catalogue(&self, c: &Catalogue) -> Result<()>;
    pub fn load_catalogue(&self, action_set: &str) -> Result<Catalogue>;
    pub fn list_action_sets(&self) -> Vec<String>;
    pub fn save_icon(&self, id: &str, svg_bytes: &[u8]) -> Result<()>;
    pub fn icons_dir(&self) -> PathBuf;
}
```

`from_tree` walks the nested `{id, label, nodes}` structure and flattens every node that has
an `id` and a `label`. Group nodes (those with children) are included — the Windows shim
shows category names too, and excluding them would silently drop assignable entries.

**Writes must be atomic**: write to `<final>.tmp` then `std::fs::rename`. The configurator
reads these files while the daemon writes them, and a half-written JSON would crash it.

Icon ids may contain `/`; sanitise to `_` for filenames, consistently in save and load.

**Tests:** a tree matching the real capture shape flattens to the expected ids and labels
(use a small literal tree with nesting two deep); a round-trip through `save_catalogue`/
`load_catalogue` preserves order; **atomicity** — assert no `.tmp` file survives a successful
save, and that the final path never contains partial content (write a large catalogue and
assert the file parses); `save_icon` with an id containing `/` produces one file and no
subdirectory; `list_action_sets` returns both sets after saving two.

---

### Task 5: `crates/nlserver` — bindings

**Files:** create `crates/nlserver/src/bindings.rs`.

**Produces:**
```rust
pub struct Bindings { /* action_set -> (v3dk -> command_id) */ }
impl Bindings {
    pub fn empty() -> Bindings;
    pub fn parse(toml_str: &str) -> Result<Bindings>;
    pub fn to_toml(&self) -> String;
    pub fn get(&self, action_set: &str, v3dk: &str) -> Option<&str>;
    pub fn set(&mut self, action_set: &str, v3dk: &str, command_id: &str);
    pub fn clear(&mut self, action_set: &str, v3dk: &str);
    pub fn action_sets(&self) -> Vec<&str>;
}
pub struct BindingsFile { /* path + last mtime + last good Bindings */ }
impl BindingsFile {
    pub fn new(path: PathBuf) -> BindingsFile;
    pub fn default_path() -> PathBuf;                  // $XDG_CONFIG_HOME/smnld/bindings.toml
    /// Re-read if mtime changed. Returns true if the bindings changed.
    /// A parse error keeps the previous good bindings and is reported, not fatal.
    pub fn poll(&mut self) -> (bool, Option<String>);
    pub fn current(&self) -> &Bindings;
    pub fn save(&mut self, b: &Bindings) -> Result<()>;
}
```

**Tests:** the documented TOML shape parses and `get("Assembly", "V3DK_1")` returns
`"extrude"`; `to_toml` round-trips through `parse`; **a malformed file leaves the previous
bindings intact and returns an error string** (write good, poll, write garbage, poll, assert
`current()` is unchanged and the error is `Some`); an unknown ActionSet is retained rather
than dropped; `poll` returns `false` when nothing changed; `poll` returns `true` after a real
edit (touch the mtime explicitly — tests must not depend on filesystem timestamp resolution,
so set the mtime forward rather than sleeping).

---

### Task 6: `crates/nlserver` — the panel driver and dispatch

**Files:** create `crates/nlserver/src/panel.rs`; modify `crates/nlserver/src/session.rs`.

**Consumes:** Tasks 1–5. **Produces:**
```rust
pub struct PanelDriver { /* Display, IconStore, Theme, Layout, last frame hash */ }
impl PanelDriver {
    pub fn open(theme: Theme, icons: IconStore) -> Result<PanelDriver>;   // None-safe if no LCD
    pub fn build_model(cat: Option<&Catalogue>, b: &Bindings, action_set: &str,
                       pressed: Option<&str>) -> PanelModel;
    /// Render and send only if the frame differs from the last one sent, or `force`.
    pub fn refresh(&mut self, model: &PanelModel, force: bool) -> Result<bool>;
}
```

`build_model` is a **free function and pure** — it is where every error-handling rule from
the spec lives, and it must be testable without a device:
- no catalogue → label is the V3DK name, no icon
- bound id absent from the catalogue → label is the raw id (the spec calls for it dimmed;
  represent that by leaving `icon: None` and prefixing nothing — dimming is the renderer's
  concern and is out of scope for this task)
- unbound slot → empty label, no icon
- `pressed` marks exactly the matching slot

`refresh` hashes the rendered bytes and skips the USB write when unchanged, which is what
makes "event-driven" actually hold when several events coalesce.

In `session.rs`: capture `commands.tree` and `images` from inbound `3dx_rpc:update` frames
and hand them to the `CatalogueStore`; on a bound key press, emit
`self:update commands.activeCommand` with the command id.

**Tests:** `build_model` covers each rule above (five cases, no device); a bound press
produces exactly one `commands.activeCommand` frame with the right id; an unbound press
produces none; `refresh` returns `Ok(false)` (nothing sent) when called twice with the same
model and `Ok(true)` with `force`. Device-touching tests are `#[ignore]`.

---

### Task 7: `crates/smconf` — the configurator

**Files:** create `crates/smconf/Cargo.toml`, `src/main.rs`, `src/app.rs`.

Pin `eframe = "0.32"`. Depends on `lcd` and on `nlserver` for `Catalogue`/`Bindings` types.

Three regions: the slot grid (left) with one button per `SLOTS_KEYS12` entry showing its
current binding; a searchable command list (right) grouped by the catalogue order, each row
showing the icon via `IconStore` and the label, filtered by a text box; the live preview
(bottom) — call `lcd::render` on the current model and blit the RGB24 into an
`egui::ColorImage` at 2× scale. An ActionSet selector switches which set is being edited.

Selecting a slot then a command sets the binding and writes `bindings.toml` immediately.
A "Clear" action removes a binding. The window must run with no daemon and no device.

**Tests:** UI is not unit-tested. Add one non-UI test that the app's state reducer — binding
a command then clearing it — round-trips through `Bindings` correctly, so the logic is
covered even though the widgets are not. Verify manually with `cargo run -p smconf`.

---

### Task 8: Integration, docs and wiring

**Files:** modify `crates/nlserver/src/bin/smnld.rs`, `crates/nlserver/README.md`, root `README.md`; create `crates/lcd/README.md`.

Wire the daemon: construct `PanelDriver` at startup (log and continue if no LCD), poll
`BindingsFile` once a second in the existing select loop, rebuild and `refresh` the model on
mode change / binding change / key press or release, and force a resend every 30 s.

Add `smnld panel --once` (render the current model and exit — proves the panel path without
a browser) and `smnld panel --preview <path.png>` (render to PNG, no USB at all).

Document the whole flow in the READMEs.

**Tests:** `cargo test` across the workspace stays green; `cargo clippy --workspace --all-targets -- -D warnings` clean; `smnld panel --preview /tmp/x.png` produces a 640×150 PNG with no device attached.

---

## Self-Review

**Spec coverage:** theme/model → 1; icons → 2; render + golden images → 3; catalogue
persistence + atomic writes → 4; bindings + hot reload → 5; panel driving, `build_model`
error rules, dispatch → 6; configurator → 7; wiring, `--preview`, docs → 8. Every row of the
spec's error table maps to a `build_model` or `BindingsFile` test except "display desyncs"
(handled by `Display::reset()` inside `crates/spacemouse`, already tested there) and "panel
absent" (Task 8's startup path).

**Type consistency:** `Slot.icon` is `Option<String>` in Task 1 and consumed as such in 3
and 6. `IconStore::raster` returns `Option<&[u8]>` in Task 2 and is used that way in 3 and 7.
`Catalogue`/`Bindings` are defined in 4/5 and consumed in 6/7. `Rgb24Frame::as_bytes` feeds
`spacemouse::Framebuffer::from_rgb24`, which requires exactly `640*150*3`.

**Known risk, stated rather than hidden:** golden-image tests are sensitive to font
availability. `fc-match` resolves to NotoSans-Bold on this machine; on a machine with a
different default sans the goldens would differ. Task 3 must therefore record the resolved
font path in the test output, and the golden test must skip with a clear message — not fail —
if the resolved font is not the one the goldens were generated with.
