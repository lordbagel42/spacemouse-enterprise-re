# lcd — renders the SpaceMouse Enterprise's 640×150 panel

A pure rendering crate: `PanelModel + Theme -> 640×150 RGB24`. No USB, no device, no
deflate, no filesystem writes. It exists so that **the daemon and the configurator draw the
panel exactly the same way** — see [Why a separate crate](#why-a-separate-crate) below.

## What it renders

```rust
pub struct Slot { pub v3dk: String, pub label: String, pub icon: Option<String>, pub pressed: bool }
pub struct InfoLine { pub app: String, pub mode: String }
pub struct PanelModel { pub info: InfoLine, pub slots: Vec<Slot> }

pub fn render(model: &PanelModel, theme: &Theme, layout: Layout, icons: &mut IconStore) -> Rgb24Frame;
```

A frame is an **info line** across the top (the running app on the left, the mode — the
Onshape ActionSet — on the right, in the theme's accent colour) above a **tile grid**
(`Layout::keys12()`: 6 columns × 2 rows, one tile per [`SLOTS_KEYS12`] entry). Each tile
shows the bound command's icon and label, or just the label if `Slot.icon` is `None` — a
stale binding (an id the current catalogue no longer knows) or a command with no shipped
artwork (about 18% of real Onshape commands, mostly custom FeatureScript features) both look
like this by design, not as a fallback for an error. A pressed tile is drawn in
`button_press_back` instead of `button_back`. `IconMode::TextOnly`/`IconOnly` (part of
`Theme`) drop the icon or the label respectively; a label too long for its tile is
ellipsized rather than overflowing.

`Rgb24Frame::as_bytes()` is exactly `PANEL_W * PANEL_H * 3` bytes — `spacemouse::Framebuffer::from_rgb24`
requires precisely that length — and `Rgb24Frame::to_png(path)` writes it out for
inspection or for `smnld panel --preview` (see the [nlserver README](../nlserver/README.md)).
`PANEL_W`/`PANEL_H` are re-exported from `spacemouse` so nothing downstream hardcodes the
geometry.

## Theme

Colours are `#aarrggbb` strings — **alpha first** — matching `tools/theme.ini`, the Windows
shim's own theme file, so its existing tuning transfers unchanged:

```rust
pub struct Theme {
    pub back: Rgba, pub fore: Rgba,
    pub button_back: Rgba, pub button_fore: Rgba, pub button_border: Rgba, pub button_press_back: Rgba,
    pub info_back: Rgba, pub accent: Rgba,
    pub text_size: TextSize,      // Small | Medium | Large
    pub icon_mode: IconMode,      // IconsAndText | TextOnly | IconOnly
    pub posterize: bool,
}
impl Theme {
    pub fn dark() -> Theme;
    pub fn light() -> Theme;
    pub fn from_ini(s: &str, section: &str) -> Result<Theme, ThemeError>;
}
```

`from_ini` reads one `[section]` out of an `.ini`-shaped string; a key it doesn't recognise
is ignored, not fatal, and any field left unspecified falls back to `Theme::dark()`'s value.
Only a missing section is an error.

## Icons

```rust
pub struct IconStore { /* private */ }
impl IconStore {
    pub fn new() -> IconStore;
    pub fn from_dir(dir: &Path) -> IconStore;              // loads every *.svg, id = file stem
    pub fn insert_svg(&mut self, id: &str, svg: &str) -> bool; // false if unparseable
    pub fn has(&self, id: &str) -> bool;
    pub fn raster(&mut self, id: &str, w: u32, h: u32) -> Option<&[u8]>; // cached RGBA8
}
```

Icons are SVG, rasterised on demand via `resvg`/`tiny-skia`, cached per `(id, w, h)`.
Aspect ratio is preserved and the result centred, since Onshape's icons are square-ish but a
tile's icon box isn't necessarily. A malformed SVG makes `insert_svg` return `false` and
`raster` return `None` for that id — it never panics, because every icon here is external,
untrusted input (either shipped in `harvest/onshape-capture/icons/` or pushed live by
Onshape and saved by `smnld`, see the nlserver README). The 296 icons committed under
`harvest/onshape-capture/icons/` all rasterise; that's a regression test
(`crates/lcd/src/icons.rs`), not a guarantee about arbitrary SVG.

## Golden images

`crates/lcd/tests/golden.rs` renders five fixed `PanelModel`/`Theme` pairs — empty, twelve
bound tiles with icons, one pressed, a stale binding, and `TextOnly` — and compares them
byte-for-byte against PNGs committed under `tests/golden/`. A missing golden **fails the
test with instructions**, never silently creates and passes one — a self-generating golden
test asserts nothing. Glyph rasterisation depends on the system's resolved sans-bold font
(`fc-match -f %{file} sans:bold`), so the test prints the resolved path and **skips** rather
than fails if it isn't the exact font the committed goldens were rendered against.

## Why a separate crate

`smnld` (the daemon, in `crates/nlserver`) and `smconf` (the configurator, in
`crates/smconf`) both need to turn "this ActionSet's bindings and catalogue" into pixels,
and they need to agree byte-for-byte: `smconf`'s live preview is only useful if it shows you
**exactly** what the physical panel will show, not a close approximation that could drift
out of sync as either tool changes independently. Putting the renderer in its own pure
crate, with no I/O and no dependency on either consumer, makes that a structural guarantee
rather than a discipline to remember — both call the same `render()` on the same
`PanelModel`, so there is nothing left for the two to disagree about.

## Testing

```sh
cargo test -p lcd
cargo clippy -p lcd --all-targets -- -D warnings
```
