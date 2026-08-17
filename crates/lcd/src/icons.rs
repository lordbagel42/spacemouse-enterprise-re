//! Rasterises Onshape's SVG command icons into cached RGBA8 bitmaps.
//!
//! Onshape pushes all 296 command icons over the wire as base64-encoded SVG —
//! there is no bitmap path, so rasterisation into pixels the panel can show is
//! mandatory. The panel only redraws on change, but re-parsing SVG on every
//! redraw would still be wasted work, so this store caches both the parsed
//! [`usvg::Tree`](resvg::usvg::Tree) and the rasterisations it produces,
//! keyed by `(id, width, height)`.
//!
//! Icon SVGs are external, untrusted-ish data pushed by Onshape: a malformed
//! one must never take a panel down, so parsing failures are reported as
//! `false`/`None` rather than panics or errors.

use std::collections::HashMap;
use std::path::Path;

/// Cache and rasteriser for Onshape command icon SVGs.
///
/// Holds two caches: the parsed [`usvg::Tree`](resvg::usvg::Tree) per icon
/// `id`, and the rasterised RGBA8 pixels per `(id, w, h)`.
pub struct IconStore {
    trees: HashMap<String, resvg::usvg::Tree>,
    cache: HashMap<(String, u32, u32), Vec<u8>>,
}

impl IconStore {
    /// An empty store.
    pub fn new() -> IconStore {
        IconStore {
            trees: HashMap::new(),
            cache: HashMap::new(),
        }
    }

    /// Loads every `*.svg` file in `dir`, using the file stem as the icon id
    /// (e.g. `extrude.svg` -> `"extrude"`).
    ///
    /// Never panics: a missing or unreadable directory yields an empty
    /// store, and individual files that fail to parse are silently skipped
    /// (mirroring [`insert_svg`](IconStore::insert_svg)'s policy that one bad
    /// icon can never take a panel down).
    pub fn from_dir(dir: &Path) -> IconStore {
        let mut store = IconStore::new();
        let entries = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(_) => return store,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("svg") {
                continue;
            }
            let Some(id) = path.file_stem().and_then(|s| s.to_str()) else {
                continue;
            };
            if let Ok(svg) = std::fs::read_to_string(&path) {
                store.insert_svg(id, &svg);
            }
        }
        store
    }

    /// Parses `svg` and stores it under `id`, replacing any previous icon
    /// with that id. Returns `false` (inserting nothing) if the SVG cannot
    /// be parsed.
    ///
    /// Any rasterisations already cached under `id` (for any `w`/`h`) are
    /// dropped, since they were rendered from the tree being replaced and
    /// would otherwise keep serving stale pixels for the rest of the
    /// session. Only `id`'s entries are dropped — every other icon's cache
    /// is left untouched.
    pub fn insert_svg(&mut self, id: &str, svg: &str) -> bool {
        let opt = resvg::usvg::Options::default();
        match resvg::usvg::Tree::from_str(svg, &opt) {
            Ok(tree) => {
                self.trees.insert(id.to_string(), tree);
                self.cache.retain(|(cached_id, _, _), _| cached_id != id);
                true
            }
            Err(_) => false,
        }
    }

    /// Number of icons (parsed trees) held by the store.
    pub fn len(&self) -> usize {
        self.trees.len()
    }

    /// True if no icons have been loaded.
    pub fn is_empty(&self) -> bool {
        self.trees.is_empty()
    }

    /// True if an icon with this id has been loaded.
    pub fn has(&self, id: &str) -> bool {
        self.trees.contains_key(id)
    }

    /// Rasterises icon `id` to `w`x`h` RGBA8 pixels (`w * h * 4` bytes),
    /// aspect-ratio preserved and centred within the target box. Results are
    /// cached by `(id, w, h)`.
    ///
    /// Returns `None` if `id` is unknown, `w`/`h` is zero, or rasterisation
    /// otherwise fails.
    pub fn raster(&mut self, id: &str, w: u32, h: u32) -> Option<&[u8]> {
        let key = (id.to_string(), w, h);
        if !self.cache.contains_key(&key) {
            let tree = self.trees.get(id)?;
            let pixels = Self::rasterise(tree, w, h)?;
            self.cache.insert(key.clone(), pixels);
        }
        self.cache.get(&key).map(Vec::as_slice)
    }

    /// Number of distinct `(id, w, h)` rasterisations currently cached.
    pub fn cache_len(&self) -> usize {
        self.cache.len()
    }

    /// Rasterises `tree` into a `w`x`h` RGBA8 buffer, scaling to fit while
    /// preserving aspect ratio and centring the result — icons are
    /// square-ish but tiles are not.
    fn rasterise(tree: &resvg::usvg::Tree, w: u32, h: u32) -> Option<Vec<u8>> {
        let size = tree.size();
        if size.width() <= 0.0 || size.height() <= 0.0 {
            return None;
        }
        let s = (w as f32 / size.width()).min(h as f32 / size.height());
        let mut pm = tiny_skia::Pixmap::new(w, h)?;
        let tx = (w as f32 - size.width() * s) / 2.0;
        let ty = (h as f32 - size.height() * s) / 2.0;
        resvg::render(
            tree,
            tiny_skia::Transform::from_translate(tx, ty).pre_scale(s, s),
            &mut pm.as_mut(),
        );
        Some(pm.data().to_vec())
    }
}

impl Default for IconStore {
    fn default() -> IconStore {
        IconStore::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Path to the committed 296-icon harvest, resolved relative to this
    /// crate's manifest so tests don't depend on the test runner's cwd.
    fn icons_dir() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../harvest/onshape-capture/icons")
    }

    fn non_transparent_pixels(rgba: &[u8]) -> usize {
        rgba.chunks_exact(4).filter(|px| px[3] != 0).count()
    }

    #[test]
    fn new_store_is_empty() {
        let store = IconStore::new();
        assert!(store.is_empty());
        assert_eq!(store.len(), 0);
        assert_eq!(store.cache_len(), 0);
    }

    #[test]
    fn rasterises_a_real_icon_with_visible_pixels() {
        let svg = std::fs::read_to_string(icons_dir().join("extrude.svg"))
            .expect("harvest/onshape-capture/icons/extrude.svg must exist");
        let mut store = IconStore::new();
        assert!(store.insert_svg("extrude", &svg));
        assert!(store.has("extrude"));

        let bytes = store.raster("extrude", 40, 40).expect("should rasterise");
        assert_eq!(bytes.len(), 40 * 40 * 4);
        assert!(
            non_transparent_pixels(bytes) > 20,
            "expected >20 non-transparent pixels, got {}",
            non_transparent_pixels(bytes)
        );
    }

    #[test]
    fn raster_is_cached_and_idempotent() {
        let svg = std::fs::read_to_string(icons_dir().join("extrude.svg")).unwrap();
        let mut store = IconStore::new();
        store.insert_svg("extrude", &svg);

        let first = store.raster("extrude", 40, 40).unwrap().to_vec();
        assert_eq!(store.cache_len(), 1);

        let second = store.raster("extrude", 40, 40).unwrap().to_vec();
        assert_eq!(store.cache_len(), 1, "same (id, w, h) must not grow the cache");
        assert_eq!(first, second, "cached rasterisation must be identical");
    }

    #[test]
    fn different_size_is_a_separate_cache_entry() {
        let svg = std::fs::read_to_string(icons_dir().join("extrude.svg")).unwrap();
        let mut store = IconStore::new();
        store.insert_svg("extrude", &svg);

        store.raster("extrude", 40, 40).unwrap();
        assert_eq!(store.cache_len(), 1);
        store.raster("extrude", 20, 20).unwrap();
        assert_eq!(store.cache_len(), 2, "a different (w, h) must be a separate entry");
    }

    #[test]
    fn insert_svg_rejects_unparseable_input() {
        let mut store = IconStore::new();
        assert!(!store.insert_svg("x", "not an svg"));
        assert!(!store.has("x"));
        assert!(store.raster("x", 40, 40).is_none());
    }

    #[test]
    fn raster_of_unknown_id_is_none() {
        let mut store = IconStore::new();
        assert!(store.raster("never-inserted", 40, 40).is_none());
    }

    /// Re-pushing different artwork under an id already rasterised this
    /// session must invalidate that id's cached pixels — otherwise `raster`
    /// keeps serving the stale bitmap forever, since nothing else evicts it.
    #[test]
    fn insert_svg_invalidates_stale_raster_for_the_same_id() {
        let svg_a = std::fs::read_to_string(icons_dir().join("extrude.svg"))
            .expect("harvest/onshape-capture/icons/extrude.svg must exist");
        let svg_b = std::fs::read_to_string(icons_dir().join("revolve.svg"))
            .expect("harvest/onshape-capture/icons/revolve.svg must exist");

        let mut store = IconStore::new();
        assert!(store.insert_svg("x", &svg_a));
        let first = store.raster("x", 40, 40).expect("should rasterise").to_vec();

        assert!(store.insert_svg("x", &svg_b));
        let second = store.raster("x", 40, 40).expect("should rasterise").to_vec();

        assert_ne!(
            first, second,
            "re-pushed artwork under the same id must invalidate the stale raster"
        );
    }

    /// Invalidation on replace must be scoped to the replaced id only —
    /// other ids' cached rasterisations must survive untouched.
    #[test]
    fn insert_svg_invalidation_is_scoped_to_its_own_id() {
        let svg_a = std::fs::read_to_string(icons_dir().join("extrude.svg")).unwrap();

        let mut store = IconStore::new();
        assert!(store.insert_svg("x", &svg_a));
        assert!(store.insert_svg("y", &svg_a));
        let y_before = store.raster("y", 40, 40).expect("should rasterise").to_vec();
        store.raster("x", 40, 40).expect("should rasterise");
        assert_eq!(store.cache_len(), 2);

        let svg_b = std::fs::read_to_string(icons_dir().join("revolve.svg")).unwrap();
        assert!(store.insert_svg("x", &svg_b));

        // Only "x"'s single cache entry should have been dropped.
        assert_eq!(
            store.cache_len(),
            1,
            "replacing x must drop only x's cache entries, not y's"
        );

        let y_after = store.raster("y", 40, 40).expect("should rasterise").to_vec();
        assert_eq!(y_after, y_before, "y's cached raster must survive x's replacement");
    }

    /// Re-inserting the identical SVG under an id already cached must not
    /// panic and must still rasterise correctly afterwards.
    #[test]
    fn insert_svg_with_identical_svg_still_rasterises() {
        let svg = std::fs::read_to_string(icons_dir().join("extrude.svg")).unwrap();

        let mut store = IconStore::new();
        assert!(store.insert_svg("x", &svg));
        let first = store.raster("x", 40, 40).expect("should rasterise").to_vec();

        assert!(store.insert_svg("x", &svg));
        let second = store.raster("x", 40, 40).expect("should rasterise").to_vec();

        assert_eq!(first, second, "identical re-insert must rasterise identically");
    }

    #[test]
    fn from_dir_on_a_missing_directory_is_empty_not_panicking() {
        let store = IconStore::from_dir(Path::new("/no/such/directory/at/all"));
        assert!(store.is_empty());
        assert_eq!(store.len(), 0);
    }

    /// Regression guard for the whole icon pipeline: every one of the 296
    /// committed Onshape command icons must load and rasterise. This is not
    /// `#[ignore]`d because `harvest/onshape-capture/icons` is committed to
    /// this repo.
    #[test]
    fn all_committed_icons_load_and_rasterise() {
        let dir = icons_dir();
        assert!(
            dir.is_dir(),
            "expected {dir:?} to exist in this repo; if it was removed, \
             re-ignore this test rather than deleting it"
        );

        let mut store = IconStore::from_dir(&dir);
        assert_eq!(store.len(), 296, "expected all 296 committed icons to parse");

        let ids: Vec<String> = {
            // Re-walk the directory for ids rather than exposing internal
            // iteration from IconStore, keeping the cache API surface small.
            std::fs::read_dir(&dir)
                .unwrap()
                .flatten()
                .filter_map(|e| {
                    let p = e.path();
                    (p.extension().and_then(|e| e.to_str()) == Some("svg"))
                        .then(|| p.file_stem().unwrap().to_string_lossy().into_owned())
                })
                .collect()
        };
        assert_eq!(ids.len(), 296);

        let mut failures = Vec::new();
        for id in &ids {
            match store.raster(id, 40, 40) {
                Some(bytes) if bytes.len() == 40 * 40 * 4 => {}
                _ => failures.push(id.clone()),
            }
        }
        assert!(failures.is_empty(), "icons that failed to rasterise: {failures:?}");
    }
}
