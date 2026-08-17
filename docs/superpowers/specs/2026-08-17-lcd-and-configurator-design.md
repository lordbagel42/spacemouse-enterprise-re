# LCD rendering and the binding configurator — design

**Date:** 2026-08-17
**Status:** approved, ready for implementation planning
**Scope:** Stage 2 (the LCD driven by Onshape's own labels and icons), Stage 3 (button →
Onshape command dispatch), and the `smconf` configurator. Stage 1 — the session and
navigation — is built and verified; see
[`2026-08-17-onshape-nlserver-design.md`](2026-08-17-onshape-nlserver-design.md).

## Goal

Put Onshape's own command labels and icons on the SpaceMouse Enterprise's 640×150 LCD, make
the twelve function keys run those commands, and give the user a native application for
deciding which key does what.

This reproduces on Linux what `tools/SmeShim.cs` does on Windows — but where the shim
*re-renders* content 3DxService describes in `LCDCfg.xml`, we render content **Onshape
pushes to us directly**. There is no 3DxService in the loop.

## What the live capture established

Verified 2026-08-17 against a real `cad.onshape.com` Assembly tab. Full capture in
[`harvest/onshape-capture/`](../../../harvest/onshape-capture/).

Onshape pushes its catalogue as an ordinary `3dx_rpc:update` on the controller:

```json
{"commands": {"activeSet": "Assembly",
              "tree": {"nodes": [{"id": "Sketch", "label": "Sketch",
                                  "nodes": [{"id": "extrude", "label": "Extrude"}, …]}]}}}
{"images":   [{"id": "extrude", "index": 0, "type": 3, "data": "<base64 SVG>"}]}
```

- **351 commands** across two ActionSets (`Default`, `Assembly`), 200 nodes per tree.
- **296 icons**, base64 **SVG** — not PNG. A rasteriser is required; there is no bitmap path.
- **`images[].id` joins to a `commands.tree` node `id`**, with zero misses in the capture.
  That join is label + icon per command, which is exactly one button tile.
- **`activeSet` is the mode.** It arrives inside a full tree push and again on its own when
  the mode changes. Bindings are therefore per-ActionSet, and the panel's contents change
  when the user moves between a Part Studio and an Assembly.

## Architecture: one renderer, two consumers

```
crates/lcd                pure rendering: PanelModel + Theme -> 640x150 RGB24
   |                      no I/O, no device, no USB
   ├── crates/nlserver     smnld  — drives the real panel, persists the catalogue, dispatches
   └── crates/smconf       smconf — egui app; its preview is a real render, not a mockup
```

The shared renderer is the point. A configurator whose preview is drawn by separate code
drifts from the hardware and quietly lies; sharing `crates/lcd` means a layout bug appears
on screen before it reaches the panel, and the preview is byte-accurate by construction.

### `crates/lcd`

Three modules, no I/O:

- **`theme`** — the colour and style keys from `tools/theme.ini` (`BackColor`, `ForeColor`,
  `ButtonBackColor`, `ButtonForeColor`, `ButtonBorderColor`, `ButtonPressBackColor`,
  `InfoLineBackColor`, `AccentColor`, `TextSize`, `IconMode`, `Posterize`, `Intensity`),
  parsed from the same ini shape so the shim's existing tuning transfers unchanged. Ships
  `dark` and `light` built in.
- **`icons`** — an `IconStore` mapping icon id to a parsed `usvg::Tree`, with a cache of
  rasterisations keyed by `(id, width, height)`. Parsing 296 SVGs on every frame, or even
  re-rasterising the twelve visible ones, would be wasted work on a panel that redraws only
  on change.
- **`render`** — draws the info line and the tile grid onto a `tiny-skia` pixmap and
  converts to RGB24. Text through `fontdue`; the face is located with `fc-match`, exactly as
  `linux/sme-keymap.py` already does, so no font is shipped and no font licence is inherited.

Public surface:

```rust
pub struct Slot { pub v3dk: &'static str, pub label: String,
                  pub icon: Option<String>, pub pressed: bool }
pub struct InfoLine { pub app: String, pub mode: String }
pub struct PanelModel { pub info: InfoLine, pub slots: Vec<Slot> }
pub struct Layout { pub cols: usize, pub rows: usize }

pub fn render(model: &PanelModel, theme: &Theme, layout: Layout,
              icons: &mut IconStore) -> Rgb24Frame   // 640*150*3 bytes
```

`Rgb24Frame` converts into `spacemouse::Framebuffer` via the existing `from_rgb24`, so the
LCD crate never touches USB and never depends on the device.

### The daemon's three additions

**Catalogue persistence.** On a `commands.tree` push, write
`$XDG_DATA_HOME/smnld/catalogue/<ActionSet>.json`; on an `images` push, write
`catalogue/icons/<id>.svg`. Writes are atomic (temp file + rename) so a configurator reading
concurrently never sees a half-written file. This makes the configurator work with the
daemon stopped and with whatever catalogue Onshape actually pushed, rather than a snapshot
committed months ago.

**Bindings.** `$XDG_CONFIG_HOME/smnld/bindings.toml`:

```toml
[Assembly]
V3DK_1 = "extrude"
V3DK_2 = "revolve"

[Default]
V3DK_1 = "extrude"
```

Keyed by ActionSet, then by V3DK slot name, valued with an Onshape command `id`. Re-read
when the file's mtime changes, checked once a second. An mtime poll rather than a filesystem
watcher: `notify` is only at a `9.0.0-rc` prerelease, and one file polled once a second is
adequate and one dependency lighter.

**Panel driving.** Event-driven, never streamed. A frame goes out on a mode change, a
binding change, or a key press or release, plus a 30-second resend as insurance against a
lost frame. This is not an optimisation: the protocol reference records that saturating this
full-speed device starves other USB devices on the same controller, which is why
3Dconnexion caps their own driver at 2 fps. An idle panel must use no bus at all.

### Button dispatch

On press of a bound slot, publish `self:update commands.activeCommand` with the bound
command id. Unbound slots send nothing — guessing an action for an unassigned key is worse
than doing nothing. Press and release both re-render so the highlight tracks.

### `smconf`

An `eframe`/`egui` window in three regions: the slot grid on the left showing each slot's
current binding; a searchable, tree-grouped command list on the right rendered with the same
`IconStore`; and the live 640×150 preview along the bottom at 2× scale. Editing a binding
writes `bindings.toml`; the daemon notices within a second and the real panel follows.

`smconf` never opens USB and never needs the daemon running. It reads the persisted
catalogue and writes one TOML file. That isolation is deliberate — a configurator that
requires a live CAD session to be useful is a configurator nobody opens.

## Hardware constraints that shape this

- **Both interfaces can be held at once.** The LCD is libusb on interface 0; input is hidraw
  on interface 1. `crates/spacemouse` already opens both, so the daemon holding input does
  not preclude it holding the panel.
- **The frame stream is stateful.** Killing a writer mid-payload desyncs the panel until
  re-enumeration. The daemon must use `Display`'s existing poisoning and `reset()` recovery
  rather than writing to the endpoint directly.
- **Only fixed-Huffman deflate survives.** Handled inside `crates/spacemouse`; the LCD crate
  emits RGB24 and never encodes.

## Error handling

| Failure | Response |
|---|---|
| No catalogue persisted yet | Render the slot's V3DK name as its label, no icon. The panel is useful before Onshape has ever connected. |
| Bound id absent from the catalogue | Render the raw id, dimmed. Do not silently blank the tile — a stale binding should be visible, not invisible. |
| An SVG fails to parse | Render text-only for that tile, log once. One bad icon never blanks the panel. |
| `bindings.toml` malformed | Keep the last good bindings, log the parse error. A typo mid-edit must not clear the panel. |
| Display desyncs | `Display::reset()`, then re-send the current frame. |
| Panel absent (no LCD) | The daemon serves navigation normally and logs once that the panel is unavailable. |
| `fc-match` finds no font | Fall back to icon-only tiles rather than failing to render. |

## Testing

`crates/lcd` is pure, which makes it testable in the way that matters for a renderer:
**golden-image tests**. Fixed `PanelModel`s render to PNGs committed under
`crates/lcd/tests/golden/`, and the tests compare pixel-for-pixel. Layout regressions —
a tile shifted four pixels, a label clipped — are invisible to unit assertions and obvious
to a golden image.

| Layer | Test |
|---|---|
| `theme` | Every documented key parses; unknown keys are ignored rather than fatal; `dark` and `light` differ |
| `icons` | An SVG parses and rasterises to the requested size; the cache returns the same pixels twice; a malformed SVG errors rather than panics |
| `render` | Golden images for: empty panel, twelve bound tiles with icons, one pressed, a stale binding, text-only fallback |
| catalogue store | A tree round-trips; writes are atomic (no partial file is ever observable); icons land at the right ids |
| bindings | The documented TOML parses; a malformed file leaves the previous bindings intact; unknown ActionSets are retained, not dropped |
| dispatch | A bound press produces exactly one `commands.activeCommand`; an unbound press produces nothing |

Hardware checks — that the panel physically shows the frame, and that a real key press
highlights the right tile — need the device and a human looking at it, and are marked
`#[ignore]` as the existing crates do.

## Out of scope

- The ROT / PAN / DOM filter chips. `PLAN-display-shim.md` §9 flags their semantics as
  unverified, and guessing them would put wrong information on the panel.
- Per-mode custom layouts and slot sets beyond `keys12`. The layout is configurable in code;
  exposing it in the configurator is additive later.
- Onshape Drawings, a separate application identity.
- Driving the panel for anything other than Onshape.
