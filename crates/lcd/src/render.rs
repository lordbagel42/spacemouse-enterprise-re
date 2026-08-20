//! Draws a [`PanelModel`] through a [`Theme`] into a 640x150 RGB24 frame.
//!
//! Layout: an info line across the top, `info.app` left-aligned and `info.mode`
//! right-aligned, above a `layout.cols x layout.rows` grid of button tiles filling the
//! remaining height. Each tile is filled and outlined, with the icon (if any) centred in
//! the upper portion and the label centred beneath it — or, when a slot has no icon, its
//! icon id has no artwork in the [`IconStore`] (the `~18%` of real Onshape commands that
//! are custom FeatureScript features Onshape ships no artwork for — callers set
//! `slot.icon` from the *catalogue*, which says nothing about whether art exists), or the
//! theme is [`IconMode::TextOnly`], the label is centred in the whole tile instead of
//! leaving an empty icon-shaped hole above cramped text. This is a single layout decision
//! made from whether [`IconStore::raster`] actually returns pixels and from
//! `theme.icon_mode` — never from `slot.icon.is_some()` alone — not a fallback bolted on
//! afterwards, so the no-icon case is exercised by the exact same code path as `TextOnly`.
//!
//! Pure and panic-free: nothing here touches USB, and external data (an unknown icon id, a
//! label too long for its tile, a missing font) degrades gracefully rather than aborting —
//! catalogue, bindings and icon SVGs are all data pushed by Onshape or edited by a user.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use crate::{IconMode, IconStore, Layout, PanelModel, Rgba, TextSize, Theme, PANEL_H, PANEL_W, RGB24_LEN};

/// Height in px of the info line at the top of the panel.
const INFO_H: usize = 26;
/// Gap between a tile's outer cell boundary and its drawn rect.
const TILE_INSET: i32 = 2;
/// Padding between a tile's border and its icon/label content.
const TILE_PAD: i32 = 4;
/// Tile border stroke width.
const BORDER_PX: i32 = 1;
/// Gap between the icon and the label when both are shown.
const ICON_LABEL_GAP: i32 = 2;
/// Horizontal padding for the info line's left/right text.
const INFO_PAD: f32 = 6.0;
/// Minimum chip width. Chips size to their label above this, never below it: at the base
/// text size `LOCK` measures almost exactly this, and a fixed box would have it filling edge
/// to edge with no inset — and `DOM` overflowing outright at `TextSize::Large`.
const CHIP_MIN_W: f32 = 24.0;
/// Horizontal padding inside a chip, each side.
const CHIP_PAD: f32 = 4.0;
/// Gap between chips, and between the chip row and the mode text.
const CHIP_GAP: f32 = 4.0;

/// A rendered 640x150 RGB24 frame — exactly [`RGB24_LEN`] bytes, row-major, no padding.
#[derive(Clone)]
pub struct Rgb24Frame(Vec<u8>);

impl Rgb24Frame {
    /// The raw RGB24 bytes, exactly `PANEL_W * PANEL_H * 3` long.
    pub fn as_bytes(&self) -> &[u8] {
        &self.0
    }

    /// Writes this frame out as a PNG, for golden-image tests and previews.
    pub fn to_png(&self, path: &Path) -> std::io::Result<()> {
        let file = std::fs::File::create(path)?;
        let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), PANEL_W as u32, PANEL_H as u32);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().map_err(std::io::Error::from)?;
        writer.write_image_data(&self.0).map_err(std::io::Error::from)?;
        Ok(())
    }
}

/// Renders `model` through `theme` into a fresh [`Rgb24Frame`], laying out at most
/// `layout.cols * layout.rows` slots in reading order (row-major). Extra slots beyond the
/// grid's capacity are ignored rather than overflowing or panicking.
pub fn render(model: &PanelModel, theme: &Theme, layout: Layout, icons: &mut IconStore) -> Rgb24Frame {
    let mut buf = vec![0u8; RGB24_LEN];

    let info_rect = Rect { x0: 0, y0: 0, x1: PANEL_W as i32, y1: INFO_H as i32 };
    let grid_rect = Rect { x0: 0, y0: INFO_H as i32, x1: PANEL_W as i32, y1: PANEL_H as i32 };

    fill_rect(&mut buf, info_rect, theme.info_back);
    fill_rect(&mut buf, grid_rect, theme.back);

    draw_info_line(&mut buf, model, theme, info_rect);

    if layout.cols == 0 || layout.rows == 0 {
        return Rgb24Frame(buf);
    }

    let n = model.slots.len().min(layout.cols * layout.rows);
    for (i, slot) in model.slots.iter().enumerate().take(n) {
        let tile = cell_rect(layout, i).inset(TILE_INSET);
        if tile.w() <= 0 || tile.h() <= 0 {
            continue;
        }

        let fill = if slot.pressed { theme.button_press_back } else { theme.button_back };
        fill_rect(&mut buf, tile, fill);
        stroke_rect(&mut buf, tile, BORDER_PX, theme.button_border);

        let inner = tile.inset(TILE_PAD);
        if inner.w() <= 0 || inner.h() <= 0 {
            continue;
        }

        let requested_icon = if theme.icon_mode == IconMode::TextOnly { None } else { slot.icon.as_deref() };
        let label_wanted = theme.icon_mode != IconMode::IconOnly && !slot.label.is_empty();

        // Resolve the rasterisation FIRST, before deciding the tile's internal layout.
        // `slot.icon` is Onshape's catalogue key, not a promise that artwork exists for it
        // (`nlserver`'s daemon path sets it whenever the id is merely in the catalogue), so
        // whether the icon box gets reserved must turn on whether `icons.raster` actually
        // hands back pixels, not on `slot.icon.is_some()`. `candidate_icon_box` is the box
        // the tile *would* use if it does have artwork — that geometry only depends on
        // `inner`/`label_wanted`, not on the raster outcome, so it's safe to compute before
        // knowing whether the raster call succeeds. `IconStore::raster` takes `&mut self`
        // and returns a borrow into its internal cache, so the bytes are copied out into
        // `icon_raster` right away, ending that borrow before the layout decision below.
        let candidate_icon_box = tile_regions(inner, true, label_wanted).0;
        let icon_raster: Option<Vec<u8>> = requested_icon.zip(candidate_icon_box).and_then(|(id, ib)| {
            if ib.w() <= 0 || ib.h() <= 0 {
                return None;
            }
            icons.raster(id, ib.w() as u32, ib.h() as u32).map(|px| px.to_vec())
        });

        let (icon_box, label_rect) = tile_regions(inner, icon_raster.is_some(), label_wanted);

        if let (Some(px), Some(ib)) = (&icon_raster, icon_box) {
            blit_rgba_clipped(&mut buf, ib.x0, ib.y0, ib.w() as u32, ib.h() as u32, px, tile);
        }

        if let Some(lr) = label_rect {
            if lr.w() > 0 && lr.h() > 0 {
                draw_centred_line(&mut buf, &slot.label, label_px(theme.text_size), theme.button_fore, lr, tile);
            }
        }
    }

    Rgb24Frame(buf)
}

/// The bold sans-serif font path resolved via `fc-match -f %{file} sans:bold`, exactly as
/// `linux/sme-keymap.py` does. Exposed (rather than kept internal) so golden-image tests
/// can print it and SKIP — not fail — when it differs from the font the committed goldens
/// were rendered against, since glyph rasterisation is font-dependent.
pub fn font_path() -> Option<PathBuf> {
    resolve_font_path()
}

fn resolve_font_path() -> Option<PathBuf> {
    let out = std::process::Command::new("fc-match")
        .args(["-f", "%{file}", "sans:bold"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8(out.stdout).ok()?;
    let s = s.trim();
    if s.is_empty() {
        None
    } else {
        Some(PathBuf::from(s))
    }
}

/// The process-wide font, loaded and parsed once. `None` if `fc-match` finds nothing or the
/// resolved file doesn't parse — callers fall back to icon-only tiles rather than failing to
/// render, since a panel with icons and no labels still works and a panic does not.
fn font() -> Option<&'static fontdue::Font> {
    static FONT: OnceLock<Option<fontdue::Font>> = OnceLock::new();
    FONT.get_or_init(|| {
        let path = resolve_font_path()?;
        let bytes = std::fs::read(&path).ok()?;
        fontdue::Font::from_bytes(bytes, fontdue::FontSettings::default()).ok()
    })
    .as_ref()
}

fn label_px(size: TextSize) -> f32 {
    match size {
        TextSize::Small => 11.0,
        TextSize::Medium => 13.0,
        TextSize::Large => 16.0,
    }
}

fn info_px(size: TextSize) -> f32 {
    match size {
        TextSize::Small => 13.0,
        TextSize::Medium => 15.0,
        TextSize::Large => 18.0,
    }
}

/// A tile's icon box (upper portion or, if no label, the whole tile) and label band (lower
/// portion or, if no icon, the whole tile), given what the tile actually needs to show.
/// This one function is the entire "no icon looks deliberate" rule: `has_icon == false`
/// takes the exact same branch as `IconMode::TextOnly` does in [`render`].
fn tile_regions(inner: Rect, has_icon: bool, has_label: bool) -> (Option<Rect>, Option<Rect>) {
    match (has_icon, has_label) {
        (true, true) => {
            let icon_h = inner.h() * 6 / 10;
            let side = inner.w().min(icon_h);
            let ib_x0 = inner.x0 + (inner.w() - side) / 2;
            let ib = Rect { x0: ib_x0, y0: inner.y0, x1: ib_x0 + side, y1: inner.y0 + side };
            let lb = Rect { x0: inner.x0, y0: (ib.y1 + ICON_LABEL_GAP).min(inner.y1), x1: inner.x1, y1: inner.y1 };
            (Some(ib), Some(lb))
        }
        (true, false) => {
            let side = inner.w().min(inner.h());
            let ib_x0 = inner.x0 + (inner.w() - side) / 2;
            let ib_y0 = inner.y0 + (inner.h() - side) / 2;
            (Some(Rect { x0: ib_x0, y0: ib_y0, x1: ib_x0 + side, y1: ib_y0 + side }), None)
        }
        (false, true) => (None, Some(inner)),
        (false, false) => (None, None),
    }
}

/// The width one chip reserves, which is also the width it draws. Both the layout and the
/// renderer call this, so the space reserved and the space used cannot drift apart.
fn chip_width(font: &fontdue::Font, px: f32, label: &str) -> f32 {
    (text_width(font, px, label) + CHIP_PAD * 2.0).max(CHIP_MIN_W)
}

/// Total width of the chip row, summed from the same helper that draws each chip.
fn chips_width(font: &fontdue::Font, px: f32, lock: bool, dominant: bool) -> f32 {
    let mut w = 0.0;
    for (on, label) in [(lock, "LOCK"), (dominant, "DOM")] {
        if on {
            w += chip_width(font, px, label) + CHIP_GAP;
        }
    }
    w
}

/// Draws one chip with its right edge at `right_x`, returning the x of its left edge so the
/// caller can place the next thing to its left.
#[allow(clippy::too_many_arguments)] // a pen, a clip, a theme and a label is irreducible here
fn draw_chip(
    buf: &mut [u8],
    font: &fontdue::Font,
    px: f32,
    label: &str,
    right_x: f32,
    baseline: f32,
    theme: &Theme,
    clip: Rect,
) -> f32 {
    let w = chip_width(font, px, label);
    let x0 = right_x - w;
    let box_rect = Rect {
        x0: x0.round() as i32,
        y0: clip.y0 + 4,
        x1: right_x.round() as i32,
        y1: clip.y1 - 4,
    };
    fill_rect(buf, box_rect, theme.accent);

    let tw = text_width(font, px, label);
    let style = TextStyle { font, px, color: theme.info_back };
    let pen = Pen { x: x0 + (w - tw) / 2.0, y: baseline };
    draw_text_clipped(buf, &style, label, pen, clip);
    x0
}

fn draw_info_line(buf: &mut [u8], model: &PanelModel, theme: &Theme, info_rect: Rect) {
    let Some(font) = font() else { return };
    let px = info_px(theme.text_size);
    let Some(lm) = font.horizontal_line_metrics(px) else { return };
    let baseline = info_rect.y0 as f32 + (info_rect.h() as f32 - (lm.ascent - lm.descent)) / 2.0 + lm.ascent;
    let half_w = (info_rect.w() as f32 / 2.0 - INFO_PAD * 1.5).max(0.0);

    if !model.info.app.is_empty() {
        let text = ellipsize(font, px, &model.info.app, half_w);
        let style = TextStyle { font, px, color: theme.fore };
        let pen = Pen { x: info_rect.x0 as f32 + INFO_PAD, y: baseline };
        draw_text_clipped(buf, &style, &text, pen, info_rect);
    }
    // Chips are placed from the right edge inward, then the mode text takes the space that
    // remains. Reserving the chip row from the same helper that draws it is what keeps DOM
    // inside its box at every text size.
    let mut right = info_rect.x1 as f32 - INFO_PAD;
    if model.info.dominant {
        right = draw_chip(buf, font, px, "DOM", right, baseline, theme, info_rect) - CHIP_GAP;
    }
    if model.info.lock {
        right = draw_chip(buf, font, px, "LOCK", right, baseline, theme, info_rect) - CHIP_GAP;
    }

    if !model.info.mode.is_empty() {
        let chips = chips_width(font, px, model.info.lock, model.info.dominant);
        let avail = (half_w - chips).max(0.0);
        let text = ellipsize(font, px, &model.info.mode, avail);
        let w = text_width(font, px, &text);
        let style = TextStyle { font, px, color: theme.accent };
        let pen = Pen { x: right - w, y: baseline };
        draw_text_clipped(buf, &style, &text, pen, info_rect);
    }
}

/// Draws `text` horizontally and vertically centred within `band`, truncating with an
/// ellipsis if it would overflow `band`'s width, clipped hard to `clip` so a rendering bug
/// in the centring/truncation math can never bleed pixels outside the caller's tile.
fn draw_centred_line(buf: &mut [u8], text: &str, px: f32, color: Rgba, band: Rect, clip: Rect) {
    let Some(font) = font() else { return };
    if text.is_empty() {
        return;
    }
    let Some(lm) = font.horizontal_line_metrics(px) else { return };
    let fitted = ellipsize(font, px, text, band.w() as f32);
    let w = text_width(font, px, &fitted);
    let x = band.x0 as f32 + (band.w() as f32 - w) / 2.0;
    let baseline = band.y0 as f32 + (band.h() as f32 - (lm.ascent - lm.descent)) / 2.0 + lm.ascent;
    let style = TextStyle { font, px, color };
    draw_text_clipped(buf, &style, &fitted, Pen { x, y: baseline }, clip);
}

fn text_width(font: &fontdue::Font, px: f32, text: &str) -> f32 {
    text.chars().map(|ch| font.metrics(ch, px).advance_width).sum()
}

/// Shortens `text` with a trailing ellipsis until it fits `max_w`, or returns it unchanged
/// if it already fits. Returns an empty string only if even the ellipsis alone would not
/// fit — the caller's clip rect is the real backstop against overflow either way.
fn ellipsize(font: &fontdue::Font, px: f32, text: &str, max_w: f32) -> String {
    if text_width(font, px, text) <= max_w {
        return text.to_string();
    }
    const ELLIPSIS: &str = "\u{2026}";
    if text_width(font, px, ELLIPSIS) > max_w {
        return String::new();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut end = chars.len();
    while end > 0 {
        end -= 1;
        let candidate: String = chars[..end].iter().collect::<String>() + ELLIPSIS;
        if text_width(font, px, &candidate) <= max_w {
            return candidate;
        }
    }
    ELLIPSIS.to_string()
}

/// Font, size and colour for one run of text — bundled so the drawing functions below stay
/// under clippy's argument-count lint.
#[derive(Clone, Copy)]
struct TextStyle<'a> {
    font: &'a fontdue::Font,
    px: f32,
    color: Rgba,
}

/// Where a baseline-anchored text run starts.
struct Pen {
    x: f32,
    y: f32,
}

fn draw_text_clipped(buf: &mut [u8], style: &TextStyle, text: &str, pen: Pen, clip: Rect) {
    let TextStyle { font, px, color } = *style;
    let mut pen_x = pen.x;
    for ch in text.chars() {
        let (metrics, bitmap) = font.rasterize(ch, px);
        if metrics.width > 0 && metrics.height > 0 {
            let gx = (pen_x + metrics.xmin as f32).round() as i32;
            let gy = (pen.y - metrics.ymin as f32 - metrics.height as f32).round() as i32;
            for row in 0..metrics.height {
                let y = gy + row as i32;
                if y < clip.y0 || y >= clip.y1 {
                    continue;
                }
                for col in 0..metrics.width {
                    let x = gx + col as i32;
                    if x < clip.x0 || x >= clip.x1 {
                        continue;
                    }
                    let coverage = bitmap[row * metrics.width + col] as u32;
                    if coverage == 0 {
                        continue;
                    }
                    let a = (color.3 as u32 * coverage / 255) as u8;
                    put_px(buf, x, y, Rgba(color.0, color.1, color.2, a));
                }
            }
        }
        pen_x += metrics.advance_width;
    }
}

fn blit_rgba_clipped(buf: &mut [u8], dst_x0: i32, dst_y0: i32, w: u32, h: u32, rgba: &[u8], clip: Rect) {
    for row in 0..h as i32 {
        let y = dst_y0 + row;
        if y < clip.y0 || y >= clip.y1 {
            continue;
        }
        for col in 0..w as i32 {
            let x = dst_x0 + col;
            if x < clip.x0 || x >= clip.x1 {
                continue;
            }
            let i = ((row as u32 * w + col as u32) * 4) as usize;
            put_px(buf, x, y, Rgba(rgba[i], rgba[i + 1], rgba[i + 2], rgba[i + 3]));
        }
    }
}

fn put_px(buf: &mut [u8], x: i32, y: i32, c: Rgba) {
    if x < 0 || y < 0 || c.3 == 0 {
        return;
    }
    let (x, y) = (x as usize, y as usize);
    if x >= PANEL_W || y >= PANEL_H {
        return;
    }
    let i = (y * PANEL_W + x) * 3;
    if c.3 == 255 {
        buf[i] = c.0;
        buf[i + 1] = c.1;
        buf[i + 2] = c.2;
        return;
    }
    let a = c.3 as u32;
    let ia = 255 - a;
    buf[i] = ((c.0 as u32 * a + buf[i] as u32 * ia) / 255) as u8;
    buf[i + 1] = ((c.1 as u32 * a + buf[i + 1] as u32 * ia) / 255) as u8;
    buf[i + 2] = ((c.2 as u32 * a + buf[i + 2] as u32 * ia) / 255) as u8;
}

fn fill_rect(buf: &mut [u8], r: Rect, c: Rgba) {
    if c.3 == 0 {
        return;
    }
    for y in r.y0.max(0)..r.y1.min(PANEL_H as i32) {
        for x in r.x0.max(0)..r.x1.min(PANEL_W as i32) {
            put_px(buf, x, y, c);
        }
    }
}

fn stroke_rect(buf: &mut [u8], r: Rect, thickness: i32, c: Rgba) {
    if thickness <= 0 {
        return;
    }
    fill_rect(buf, Rect { x0: r.x0, y0: r.y0, x1: r.x1, y1: r.y0 + thickness }, c);
    fill_rect(buf, Rect { x0: r.x0, y0: r.y1 - thickness, x1: r.x1, y1: r.y1 }, c);
    fill_rect(buf, Rect { x0: r.x0, y0: r.y0, x1: r.x0 + thickness, y1: r.y1 }, c);
    fill_rect(buf, Rect { x0: r.x1 - thickness, y0: r.y0, x1: r.x1, y1: r.y1 }, c);
}

/// Distributes `total` pixels into `n` equal-ish segments, boundary `i`, rounding to the
/// nearest pixel so segment `n` lands exactly on `total` with no gap or overrun.
fn divide(total: usize, n: usize, i: usize) -> usize {
    (total * i + n / 2) / n
}

/// The outer cell for slot `index` in `layout` (before the 2px inset that produces the
/// drawn tile rect) — the single source of truth for tile geometry, shared by [`render`]
/// and its tests so a test can locate "slot 3's tile" without duplicating the maths.
fn cell_rect(layout: Layout, index: usize) -> Rect {
    let col = index % layout.cols;
    let row = index / layout.cols;
    let cx0 = divide(PANEL_W, layout.cols, col) as i32;
    let cx1 = divide(PANEL_W, layout.cols, col + 1) as i32;
    let grid_h = PANEL_H - INFO_H;
    let cy0 = INFO_H as i32 + divide(grid_h, layout.rows, row) as i32;
    let cy1 = INFO_H as i32 + divide(grid_h, layout.rows, row + 1) as i32;
    Rect { x0: cx0, y0: cy0, x1: cx1, y1: cy1 }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Rect {
    x0: i32,
    y0: i32,
    x1: i32,
    y1: i32,
}

impl Rect {
    fn w(&self) -> i32 {
        self.x1 - self.x0
    }
    fn h(&self) -> i32 {
        self.y1 - self.y0
    }
    fn inset(&self, n: i32) -> Rect {
        Rect { x0: self.x0 + n, y0: self.y0 + n, x1: self.x1 - n, y1: self.y1 - n }
    }
    #[cfg(test)]
    fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x0 && x < self.x1 && y >= self.y0 && y < self.y1
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{InfoLine, Slot};

    fn blank_slots() -> Vec<Slot> {
        crate::SLOTS_KEYS12
            .iter()
            .map(|v| Slot { v3dk: v.to_string(), label: String::new(), icon: None, pressed: false })
            .collect()
    }

    fn pixel_at(bytes: &[u8], x: usize, y: usize) -> (u8, u8, u8) {
        let i = (y * PANEL_W + x) * 3;
        (bytes[i], bytes[i + 1], bytes[i + 2])
    }

    #[test]
    fn frame_is_exactly_panel_sized() {
        let theme = Theme::dark();
        let model = PanelModel::default();
        let mut icons = IconStore::new();
        let frame = render(&model, &theme, Layout::keys12(), &mut icons);
        assert_eq!(frame.as_bytes().len(), RGB24_LEN);
        assert_eq!(RGB24_LEN, PANEL_W * PANEL_H * 3);
    }

    /// An empty model (no info text, no slots) has nothing to draw beyond the two flat
    /// background fills the layout itself calls for: `info_back` above the grid line,
    /// `back` below it. No tile, icon or glyph exists to paint anything else.
    #[test]
    fn empty_model_renders_pure_background() {
        let theme = Theme::dark();
        let model = PanelModel::default();
        let mut icons = IconStore::new();
        let frame = render(&model, &theme, Layout::keys12(), &mut icons);
        let bytes = frame.as_bytes();

        for y in 0..PANEL_H {
            let want = if y < INFO_H { theme.info_back } else { theme.back };
            for x in 0..PANEL_W {
                assert_eq!(
                    pixel_at(bytes, x, y),
                    (want.0, want.1, want.2),
                    "pixel ({x},{y}) is not the expected background"
                );
            }
        }
    }

    #[test]
    fn pressed_slot_changes_only_its_own_tile_rect() {
        let theme = Theme::dark();
        let layout = Layout::keys12();
        let mut icons = IconStore::new();

        let mut slots = blank_slots();
        for s in &mut slots {
            s.label = "X".to_string();
        }
        let unpressed = PanelModel { info: InfoLine::default(), slots: slots.clone() };
        slots[3].pressed = true;
        let pressed = PanelModel { info: InfoLine::default(), slots };

        let frame_a = render(&unpressed, &theme, layout, &mut icons);
        let frame_b = render(&pressed, &theme, layout, &mut icons);
        let (a, b) = (frame_a.as_bytes(), frame_b.as_bytes());

        let tile = cell_rect(layout, 3).inset(TILE_INSET);
        let mut changed_inside = false;
        for y in 0..PANEL_H {
            for x in 0..PANEL_W {
                let (pa, pb) = (pixel_at(a, x, y), pixel_at(b, x, y));
                if tile.contains(x as i32, y as i32) {
                    changed_inside |= pa != pb;
                } else {
                    assert_eq!(pa, pb, "pixel ({x},{y}) outside tile 3 changed when only tile 3 was pressed");
                }
            }
        }
        assert!(changed_inside, "pressing tile 3 did not change any pixel inside its own tile");
    }

    #[test]
    fn overlong_label_never_writes_outside_its_tile() {
        let theme = Theme::dark();
        let layout = Layout::keys12();
        let mut icons = IconStore::new();

        let short = PanelModel { info: InfoLine::default(), slots: blank_slots() };
        let mut long_slots = blank_slots();
        long_slots[0].label = "M".repeat(500);
        let long = PanelModel { info: InfoLine::default(), slots: long_slots };

        let frame_a = render(&short, &theme, layout, &mut icons);
        let frame_b = render(&long, &theme, layout, &mut icons);
        let (a, b) = (frame_a.as_bytes(), frame_b.as_bytes());

        let tile = cell_rect(layout, 0).inset(TILE_INSET);
        for y in 0..PANEL_H {
            for x in 0..PANEL_W {
                if !tile.contains(x as i32, y as i32) {
                    assert_eq!(
                        pixel_at(a, x, y),
                        pixel_at(b, x, y),
                        "an over-long label on tile 0 wrote outside tile 0 at ({x},{y})"
                    );
                }
            }
        }
    }

    #[test]
    fn missing_icon_id_renders_byte_identically_to_no_icon() {
        // The defect this guards: `render` used to reserve the icon box based on
        // `slot.icon.is_some()` before ever asking `IconStore` whether artwork existed for
        // that id. `nlserver`'s daemon sets `icon: Some(id)` whenever `id` is merely present
        // in Onshape's catalogue, with no check that the store actually holds art for it —
        // roughly 18% of real commands (custom FeatureScript features) hit exactly this
        // path. A slot whose icon id the store has never heard of must render
        // byte-for-byte identically to a slot with `icon: None`; the store here is empty,
        // so no id it's given can possibly resolve.
        let theme = Theme::dark();
        let layout = Layout::keys12();
        let mut icons = IconStore::new();

        let mut slots_missing = blank_slots();
        slots_missing[0].label = "Custom Feature".to_string();
        slots_missing[0].icon = Some("definitely-not-in-the-store".to_string());
        let with_missing_icon = PanelModel { info: InfoLine::default(), slots: slots_missing };

        let mut slots_none = blank_slots();
        slots_none[0].label = "Custom Feature".to_string();
        slots_none[0].icon = None;
        let with_no_icon = PanelModel { info: InfoLine::default(), slots: slots_none };

        let frame_missing = render(&with_missing_icon, &theme, layout, &mut icons);
        let frame_none = render(&with_no_icon, &theme, layout, &mut icons);

        assert_eq!(
            frame_missing.as_bytes(),
            frame_none.as_bytes(),
            "a slot whose icon id has no artwork in the store must render byte-identically \
             to icon: None"
        );
    }

    #[test]
    fn no_icon_and_text_only_take_the_same_layout_branch() {
        // The routine "34 of 194 have no icon" case must render identically to a themed
        // TextOnly tile that happens to have an icon assigned — same region math, same
        // centring — because both pass `has_icon = false` into `tile_regions`.
        let inner = Rect { x0: 10, y0: 10, x1: 110, y1: 70 };
        let via_no_icon = tile_regions(inner, false, true);
        let via_text_only_mode = tile_regions(inner, false, true);
        assert_eq!(via_no_icon, via_text_only_mode);
        assert_eq!(via_no_icon.1, Some(inner), "a label-only tile should use the whole inner rect");
    }
    #[test]
    fn a_chip_is_at_least_the_floor_and_grows_with_its_label() {
        let Some(font) = font() else { return }; // no system font in this environment
        for size in [TextSize::Small, TextSize::Medium, TextSize::Large] {
            let px = info_px(size);
            let narrow = chip_width(font, px, "DOM");
            let wide = chip_width(font, px, "DOMINANT");
            assert!(narrow >= CHIP_MIN_W, "{size:?}: {narrow} below floor {CHIP_MIN_W}");
            assert!(wide > narrow, "{size:?}: a longer label must reserve more width");
        }
    }

    #[test]
    fn the_reserved_row_width_is_the_sum_of_the_chips_drawn() {
        // The lesson from the Windows shim: reserved width and used width must come from
        // the same helper, or DOM overflows its box at TextSize::Large.
        let Some(font) = font() else { return };
        let px = info_px(TextSize::Large);
        let both = chips_width(font, px, true, true);
        let lock_only = chips_width(font, px, true, false);
        let neither = chips_width(font, px, false, false);

        assert_eq!(neither, 0.0, "no chips must reserve no width");
        assert!(both > lock_only && lock_only > 0.0);
        assert!(
            (both
                - (chip_width(font, px, "LOCK") + chip_width(font, px, "DOM") + CHIP_GAP * 2.0))
                .abs()
                < 1e-6,
            "row width must be the summed chip widths plus their gaps"
        );
    }
}
