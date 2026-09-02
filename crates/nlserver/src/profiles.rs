//! Per-application configuration: what the SpaceMouse should do in whatever application
//! currently has focus.
//!
//! `profiles.toml` has one `[default]` table plus one `[app.<class>]` table per known
//! application, keyed by the window class `focus` reports:
//!
//! ```toml
//! [default]
//! motion = "spnav"        # generic 6-DoF default: any libspnav app just works
//!
//! [app.Blender]
//! motion = "spnav"
//!
//! [app.BambuStudio]
//! motion = "none"          # it opens the device itself; driving it too would double input
//! V3DK_1 = "key:ctrl+z"
//! ```
//!
//! `motion` picks which one of exactly four sinks receives motion while that application is
//! focused (see [`MotionSink`]); everything else in the table is a button slot (`V3DK_1`,
//! `V3DK_2`, ...) mapped to a [`ButtonAction`] via [`parse_button_action`].
//!
//! Parsed as a generic [`toml::Value`] tree rather than deriving `serde::Deserialize`
//! directly onto `Profile`/`Profiles`: a profile table mixes one fixed field (`motion`) with
//! an open-ended set of button-slot keys in the *same* table, and walking the value tree by
//! hand keeps every error message specific ("`motion` must be a string", "unknown motion sink
//! ...") instead of leaning on `serde`'s much more generic flatten diagnostics.

use std::collections::BTreeMap;
use std::path::PathBuf;

use crate::error::{Error, Result};
use crate::shaping::{Axis, AxisScales, AxisSet, DriverAction, DriverState, ShapingSettings, AXIS_ORDER};
use crate::focus::FocusedApp;

/// Which motion sink — if any — receives the device's translation/rotation reports while an
/// application is focused. Exactly one is active at a time; the router (not this module) is
/// what enforces that.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotionSink {
    /// The WAMP session driving `cad.onshape.com`.
    Onshape,
    /// The spnav protocol socket, for Blender/FreeCAD.
    Spnav,
    /// Synthetic keyboard input via `/dev/uinput`: button slots bound to `key:` combos are
    /// typed as keystrokes. No motion mapping exists, so motion is dropped for this sink.
    Uinput,
    /// No motion is routed anywhere. This is not "unconfigured" — it is a deliberate,
    /// load-bearing choice for applications (BambuStudio, OrcaSlicer) that already read the
    /// device themselves; sending them motion too would double every input the user makes.
    None,
}

impl MotionSink {
    /// The exact string this sink is spelled as in `profiles.toml`.
    pub fn as_toml_str(self) -> &'static str {
        match self {
            MotionSink::Onshape => "onshape",
            MotionSink::Spnav => "spnav",
            MotionSink::Uinput => "uinput",
            MotionSink::None => "none",
        }
    }

    /// The inverse of [`Self::as_toml_str`]. `Err` for anything else, so a typo in the file
    /// (`"onshpae"`) is reported rather than silently falling back to some default sink.
    fn from_toml_str(s: &str) -> Result<MotionSink> {
        match s {
            "onshape" => Ok(MotionSink::Onshape),
            "spnav" => Ok(MotionSink::Spnav),
            "uinput" => Ok(MotionSink::Uinput),
            "none" => Ok(MotionSink::None),
            other => Err(Error::Protocol(format!(
                "profiles.toml: unknown motion sink \"{other}\" (expected onshape, spnav, uinput, or none)"
            ))),
        }
    }
}

/// What a single V3DK button slot does, independent of whatever the current `MotionSink` is —
/// button actions (keystrokes, Onshape commands, navlib codes) are dispatched by the router
/// regardless of where motion is going, which is exactly how Slack (`motion = "none"`) still
/// gets working ctrl+c/ctrl+v bindings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ButtonAction {
    /// Runs an Onshape command by id, via the WAMP session (existing behaviour).
    Command(String),
    /// Types a keyboard combination (e.g. `"ctrl+c"`, `"alt+Tab"`) via `uinput`.
    Key(String),
    /// Types a sequence of keyboard combinations in order, each a full press-and-release
    /// "tap", firing once when the button goes down — the Linux equivalent of a Windows
    /// `<MacroTable>` `KeyStroke` sequence. Written `macro:ctrl+c; ctrl+v`.
    Macro(Vec<String>),
    /// Sends a navlib `events.keyPress` code — the physical button semantics Onshape (and the
    /// real 3Dconnexion driver) know about, independent of any keyboard.
    V3dk(u16),
    /// Changes driver state — the rotation lock, dominant-axis mode, or the speed trim.
    /// Dispatched by the router and by nothing else; see `smnld.rs`'s `route_button`.
    Driver(DriverAction),
    /// The slot does nothing.
    None,
}

impl ButtonAction {
    /// The canonical `profiles.toml` spelling for this action. Always uses the explicit
    /// `cmd:`/`key:`/`v3dk:`/`none` forms — never the bare-string shorthand — so a value this
    /// module writes out always round-trips through [`parse_button_action`] to the same
    /// variant, even though a bare string was also an accepted *input* spelling for
    /// `Command`.
    fn to_toml_str(&self) -> String {
        match self {
            ButtonAction::Command(id) => format!("cmd:{id}"),
            ButtonAction::Key(combo) => format!("key:{combo}"),
            ButtonAction::Macro(combos) => format!("macro:{}", combos.join("; ")),
            ButtonAction::V3dk(n) => format!("v3dk:{n}"),
            ButtonAction::Driver(a) => format!("driver:{}", a.as_toml_str()),
            ButtonAction::None => "none".to_string(),
        }
    }
}

/// Parses one button-slot value.
///
/// - `"cmd:<id>"` — an Onshape command id.
/// - `"key:<combo>"` — a keyboard combination through `uinput` (e.g. `"key:ctrl+c"`).
/// - `"v3dk:<n>"` — a navlib button code (e.g. `"v3dk:31"`, FIT).
/// - `"driver:<name>"` — changes driver state: `rotation-lock`, `dominant`, `speed-up`,
///   `speed-down`.
/// - `"none"` or `""` — the slot does nothing.
/// - anything else (a bare string with none of the above prefixes) — an Onshape command id,
///   because every value in the pre-existing `bindings.toml` format was a bare command id
///   with no prefix at all, and that file's values must keep meaning exactly what they always
///   meant.
///
/// **Compatibility trap, read carefully before touching this function**: an older,
/// pre-rename format used `"key:<number>"` to mean a navlib button code — what this module
/// now spells `"v3dk:<n>"` — because at the time `key:` was the *only* prefix and had not yet
/// been repurposed to mean "keyboard combination". A user's existing config may still say
/// `key:31` meaning "FIT". If `key:` were now taken at face value, that config would silently
/// start trying to type the literal digits `"31"` on every press instead of fitting the view —
/// a config that used to work would quietly break. So: whenever a `key:` value's remainder
/// parses as an integer, it is treated as `V3dk`, not `Key`, full stop. Only a remainder that
/// is *not* purely numeric (`"ctrl+c"`, `"alt+Tab"`, even `"F5"`) is a real keyboard combo.
pub fn parse_button_action(s: &str) -> ButtonAction {
    let s = s.trim();

    if s.is_empty() || s == "none" {
        return ButtonAction::None;
    }
    if let Some(id) = s.strip_prefix("cmd:") {
        return ButtonAction::Command(id.to_string());
    }
    if let Some(n) = s.strip_prefix("v3dk:") {
        return match n.parse::<u16>() {
            Ok(n) => ButtonAction::V3dk(n),
            // Not a real navlib code; there is no sane numeric fallback, so keep the value
            // visible (as a command id) rather than silently discarding it as `None`.
            Err(_) => ButtonAction::Command(s.to_string()),
        };
    }
    if let Some(rest) = s.strip_prefix("key:") {
        // COMPATIBILITY: see this function's doc comment. `key:<integer>` is the old spelling
        // of a navlib code and MUST keep meaning that, not "type these digits".
        return match rest.parse::<u16>() {
            Ok(n) => ButtonAction::V3dk(n),
            Err(_) => ButtonAction::Key(rest.to_string()),
        };
    }
    if let Some(rest) = s.strip_prefix("macro:") {
        // A `;`-separated sequence of combos, each tapped in order on press. Empty entries
        // (a stray or trailing `;`) are dropped; a macro with no combos at all is nothing.
        let combos: Vec<String> =
            rest.split(';').map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect();
        return if combos.is_empty() { ButtonAction::None } else { ButtonAction::Macro(combos) };
    }
    if let Some(name) = s.strip_prefix("driver:") {
        return match DriverAction::from_toml_str(name) {
            Some(a) => ButtonAction::Driver(a),
            // No sane fallback exists, so keep the value visible as a command id rather than
            // silently discarding it. `validate_button_action` is what turns this into a
            // reported error when the value came from a file.
            None => ButtonAction::Command(s.to_string()),
        };
    }
    // Bare string, no recognised prefix: the existing bindings.toml shape.
    ButtonAction::Command(s.to_string())
}


/// Reserved key inside a `[default]` or `[app.<class>]` table: the per-application shaping
/// override, a table rather than a button-slot string. It is spelled `shaping` and not
/// `motion` because `motion` is already that table's *sink name* key — one key cannot hold
/// both a string and a sub-table.
const SHAPING_KEY: &str = "shaping";

/// One `[shaping]`, `[shaping.<sink>]` or `[app.<class>.shaping]` table: every field
/// optional, because resolution is per field. A `None` means "say nothing about this one",
/// which is what lets an app override `speed` without discarding a sink's `curve`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct ShapingOverride {
    pub speed: Option<f64>,
    pub curve: Option<f64>,
    pub deadzone: Option<f64>,
    pub invert: Option<AxisSet>,
    pub disabled: Option<AxisSet>,
    pub scale: Option<AxisScales>,
}

impl ShapingOverride {
    pub fn is_empty(&self) -> bool {
        *self == ShapingOverride::default()
    }

    /// Overlays this override's set fields onto `s`. Callers apply overrides
    /// lowest-precedence first, so the last one applied wins per field.
    fn apply_to(&self, s: &mut ShapingSettings) {
        if let Some(v) = self.speed {
            s.speed = v;
        }
        if let Some(v) = self.curve {
            s.curve = v;
        }
        if let Some(v) = self.deadzone {
            s.deadzone = v;
        }
        if let Some(v) = self.invert {
            s.invert = v;
        }
        if let Some(v) = self.disabled {
            s.disabled = v;
        }
        if let Some(v) = self.scale {
            s.scale = v;
        }
    }

    /// Reads one number, range-checking it. `NaN` and infinities are rejected along with
    /// out-of-range values: a non-finite gain would propagate straight through the pipeline
    /// into the camera matrix, and `Axes::is_finite` exists precisely because that has to be
    /// stopped somewhere.
    fn number(
        table: &toml::value::Table,
        key: &str,
        context: &str,
        lo: f64,
        lo_inclusive: bool,
        hi: f64,
        hi_inclusive: bool,
    ) -> Result<Option<f64>> {
        let Some(v) = table.get(key) else {
            return Ok(None);
        };
        let n = v.as_float().or_else(|| v.as_integer().map(|i| i as f64)).ok_or_else(|| {
            Error::Protocol(format!("profiles.toml: {context}.{key} must be a number"))
        })?;
        let low_ok = if lo_inclusive { n >= lo } else { n > lo };
        let high_ok = if hi_inclusive { n <= hi } else { n < hi };
        if !n.is_finite() || !low_ok || !high_ok {
            let l = if lo_inclusive { '[' } else { '(' };
            let r = if hi_inclusive { ']' } else { ')' };
            return Err(Error::Protocol(format!(
                "profiles.toml: {context}.{key} is {n}, which is outside {l}{lo}, {hi}{r}"
            )));
        }
        Ok(Some(n))
    }

    fn axis_set(table: &toml::value::Table, key: &str, context: &str) -> Result<Option<AxisSet>> {
        let Some(v) = table.get(key) else {
            return Ok(None);
        };
        let arr = v.as_array().ok_or_else(|| {
            Error::Protocol(format!(
                "profiles.toml: {context}.{key} must be an array of axis names"
            ))
        })?;
        let mut names = Vec::with_capacity(arr.len());
        for item in arr {
            let s = item.as_str().ok_or_else(|| {
                Error::Protocol(format!("profiles.toml: {context}.{key} must contain only strings"))
            })?;
            names.push(s.to_string());
        }
        Ok(Some(AxisSet::from_names(&names, &format!("{context}.{key}"))?))
    }

    /// Parses a `scale = { rz = 1.68, ... }` sub-table into per-axis multipliers, defaulting
    /// any axis it does not mention to 1.0. Unknown axis names, non-numbers, and values
    /// outside `(0, 10]` are errors, not silent skips — the same strictness `number` and
    /// `axis_set` use. Normalised to `None` when every axis ends up 1.0, so a round trip
    /// through `to_toml_table` is byte-stable.
    fn scales(table: &toml::value::Table, key: &str, context: &str) -> Result<Option<AxisScales>> {
        let Some(v) = table.get(key) else {
            return Ok(None);
        };
        let sub = v.as_table().ok_or_else(|| {
            Error::Protocol(format!(
                "profiles.toml: {context}.{key} must be a table of axis = multiplier"
            ))
        })?;
        let mut scales = AxisScales::default();
        for (name, val) in sub {
            let ax = Axis::from_name(name).ok_or_else(|| {
                Error::Protocol(format!(
                    "profiles.toml: {context}.{key}: unknown axis \"{name}\" (expected tx, ty, tz, rx, ry, or rz)"
                ))
            })?;
            let n = val.as_float().or_else(|| val.as_integer().map(|i| i as f64)).ok_or_else(|| {
                Error::Protocol(format!("profiles.toml: {context}.{key}.{name} must be a number"))
            })?;
            if !n.is_finite() || n <= 0.0 || n > 10.0 {
                return Err(Error::Protocol(format!(
                    "profiles.toml: {context}.{key}.{name} is {n}, which is outside (0, 10]"
                )));
            }
            scales.set(ax, n);
        }
        Ok((!scales.is_default()).then_some(scales))
    }

    /// Parses the shaping fields out of `table`. Nested tables are ignored here: in
    /// `[shaping]` they are the per-sink overrides, handled by `Profiles::parse`.
    fn parse(table: &toml::value::Table, context: &str) -> Result<ShapingOverride> {
        Ok(ShapingOverride {
            speed: Self::number(table, "speed", context, 0.0, false, 10.0, true)?,
            curve: Self::number(table, "curve", context, 0.1, true, 5.0, true)?,
            deadzone: Self::number(table, "deadzone", context, 0.0, true, 1.0, false)?,
            invert: Self::axis_set(table, "invert", context)?,
            disabled: Self::axis_set(table, "disabled", context)?,
            scale: Self::scales(table, "scale", context)?,
        })
    }

    // By value, not by reference: `ShapingOverride` is `Copy`, and clippy's
    // `wrong_self_convention` is right that a `to_*` on a Copy type should take `self`.
    fn to_toml_table(self) -> toml::value::Table {
        let mut t = toml::value::Table::new();
        if let Some(v) = self.speed {
            t.insert("speed".to_string(), toml::Value::Float(v));
        }
        if let Some(v) = self.curve {
            t.insert("curve".to_string(), toml::Value::Float(v));
        }
        if let Some(v) = self.deadzone {
            t.insert("deadzone".to_string(), toml::Value::Float(v));
        }
        for (key, set) in [("invert", self.invert), ("disabled", self.disabled)] {
            if let Some(set) = set {
                let arr =
                    set.names().into_iter().map(|n| toml::Value::String(n.to_string())).collect();
                t.insert(key.to_string(), toml::Value::Array(arr));
            }
        }
        if let Some(scale) = self.scale {
            if !scale.is_default() {
                let mut st = toml::value::Table::new();
                for ax in AXIS_ORDER {
                    let v = scale.get(ax);
                    if v != 1.0 {
                        st.insert(ax.name().to_string(), toml::Value::Float(v));
                    }
                }
                t.insert("scale".to_string(), toml::Value::Table(st));
            }
        }
        t
    }
}

/// Reads an optional boolean, erroring rather than silently treating a non-boolean as false.
fn bool_field(table: &toml::value::Table, key: &str, context: &str) -> Result<Option<bool>> {
    match table.get(key) {
        None => Ok(None),
        Some(toml::Value::Boolean(b)) => Ok(Some(*b)),
        Some(_) => {
            Err(Error::Protocol(format!("profiles.toml: {context}.{key} must be true or false")))
        }
    }
}

/// Rejects a button value that names a `driver:` action which does not exist. This exists
/// separately from [`parse_button_action`] because that function is infallible by design —
/// it has to be, since it also parses values that predate every prefix — while a *file*
/// containing `driver:frobnicate` is a mistake the user needs told about.
fn validate_button_action(s: &str, context: &str, key: &str) -> Result<()> {
    if let Some(name) = s.trim().strip_prefix("driver:") {
        if DriverAction::from_toml_str(name).is_none() {
            let known: Vec<_> = DriverAction::ALL.iter().map(|a| a.as_toml_str()).collect();
            return Err(Error::Protocol(format!(
                "profiles.toml: {context}.{key}: unknown driver action \"{name}\" (expected {})",
                known.join(", ")
            )));
        }
    }
    Ok(())
}

/// The hardware keys that move driver state by default. **One entry, and that is not an
/// oversight** — see below.
///
/// The Rotation Toggle is a real, dedicated key on the Enterprise: the manual places it "in
/// the center between the QuickView Buttons" and says "pressing it once locks the rotation
/// around all axes". It reports HID usage 27 / V3DK 40, confirmed on hardware.
///
/// `V3DK_DOM_AXIS` (29), `V3DK_PLUS` (30) and `V3DK_MINUS` (31) are **deliberately absent**.
/// They are names in 3Dconnexion's generic V3DK namespace, not keys this device has: the
/// manual puts *Dominant* in the Advanced Settings panel and *Speed* on a slider, with no key
/// for either, and a full sweep of every non-function button on a real unit — all five
/// QuickView, all three CustomView, all eight Keyboard Modifiers, Menu and Fit — never once
/// reported usage 28, 29, 30 or 31. Binding an action to a key that cannot fire is a default
/// that silently does nothing, which is worse than no default: it makes the feature look
/// broken rather than unbound. [`DriverAction`] still carries all four, and any of them can
/// be bound to any slot in `profiles.toml`; `[shaping] dominant = true` is the equivalent of
/// Windows' checkbox, and `[shaping] speed` of its slider.
///
/// This entry is **built-in**, deliberately not written into `profiles.toml`.
/// [`Profiles::for_app`] returns an `[app.<class>]` table *instead of* `[default]`, not merged
/// with it, so a driver key placed in `[default]` would work on the desktop and then silently
/// stop working the moment an app with its own table took focus — and the starter config ships
/// `[app.Slack]`. A key that works in some applications and not others, for reasons nothing in
/// the file explains, is worse than one that does nothing.
///
/// This is the same shape as `defaults::FIXED_KEY_DEFAULTS`: a slot outside
/// `lcd::SLOTS_KEYS12`, given a built-in value, applied only where nothing else has spoken.
/// An explicit profile entry — including `"none"` — always wins, because that is an existing
/// entry and `resolve_button_action` stops there.
pub const DRIVER_KEY_DEFAULTS: [(&str, DriverAction); 1] =
    [("V3DK_ROTATE", DriverAction::RotationLock)];

/// `slot`'s built-in driver action, if it has one.
///
/// `V3DK_PAN_ZOOM` is absent for the same reason as the three in [`DRIVER_KEY_DEFAULTS`]'s
/// doc comment: it never fired on real hardware, so nothing is known about what — if
/// anything — sends it.
pub fn builtin_driver_action(slot: &str) -> Option<DriverAction> {
    DRIVER_KEY_DEFAULTS.iter().find(|(s, _)| *s == slot).map(|(_, a)| *a)
}

/// Comment header prepended to a freshly written `profiles.toml`.
///
/// The four driver keys are built-in and deliberately absent from the file (see
/// [`DRIVER_KEY_DEFAULTS`] for why putting them in `[default]` would break them), so this
/// header is the only place a reader can discover they exist and how to change them.
/// [`Profiles::to_toml`] is a pure serialiser and cannot carry comments, which is why this is
/// prepended at write time rather than emitted from it.
pub const STARTER_HEADER: &str = "\
# smnld per-application profiles.
#
# `motion` picks where a focused application's 6-DoF samples go: onshape, spnav, uinput or
# none. `none` is load-bearing for BambuStudio and OrcaSlicer, which open the device
# themselves -- routing motion to them too would double every input.
#
# [shaping] tunes how the cap feels. Fields resolve per field, most specific first:
#   [app.<class>.shaping]  ->  [shaping.<sink>]  ->  [shaping]  ->  built-in
#   speed     0 < n <= 10     overall gain                             (default 1.0)
#   curve     0.1 <= n <= 5   response exponent; 1.0 is linear         (default 1.5)
#   deadzone  0 <= n < 1      fraction of full scale treated as centre (default 0.08)
#   invert    list of tx ty tz rx ry rz  -- axes to negate
#   disabled  list of tx ty tz rx ry rz  -- axes to zero
#   scale     { rz = 1.68, ... }         per-axis multiplier on top of speed (default 1.0);
#                                         the Windows profile's per-axis Output Scale
#   rotation_lock / dominant  startup state of the two toggles below
#
# The Rot key is bound by the driver itself and does NOT appear below:
#   Rot (V3DK_ROTATE)   driver:rotation-lock   pan and zoom only
# Disable or repurpose it with an entry in a profile -- `V3DK_ROTATE = \"none\"`.
#
# Three more driver actions exist but have NO default key, because this device has no button
# that sends one (verified on hardware; 3Dconnexion put both in their settings panel):
#   driver:dominant     one axis at a time      -- or [shaping] dominant = true
#   driver:speed-up     speed trim x1.25 to 4.0 -- or [shaping] speed
#   driver:speed-down   speed trim /1.25 to 0.1
# Bind them to any slot you like, e.g. `V3DK_5 = \"driver:dominant\"`. The trim is not
# persisted; it resets to 1.0 on restart.
#
# A button slot (V3DK_1 ... V3DK_12, V3DK_FIT, V3DK_MENU, ...) takes one value:
#   cmd:<id>            run an Onshape command (bare <id> also works, the old shape)
#   key:<combo>         hold a keyboard combo while the button is down, e.g. key:ctrl+z
#   macro:<a>; <b>      tap a sequence of combos once on press, e.g. macro:g; g
#   v3dk:<n>            send a raw navlib button code (e.g. v3dk:31 = Fit)
#   driver:<action>     move driver state (see above)
#   none                do nothing
";

/// One application's (or the default's) configuration: where motion goes, and what each
/// button slot does.
///
/// `buttons` is a `BTreeMap` so [`Profiles::to_toml`]'s output is always in sorted slot order,
/// keeping the file diffable and repeated saves of unchanged content byte-identical — the
/// same reasoning `bindings.rs`'s `Bindings` documents for the same choice.
///
/// `PartialEq` but not `Eq`: `shaping` carries `f64` gains, so there is no total equality to
/// derive. Nothing needs one — the profiles ticker only ever asks whether the file changed.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub motion: MotionSink,
    pub buttons: BTreeMap<String, ButtonAction>,
    pub shaping: ShapingOverride,
}

impl Profile {
    fn to_toml_table(&self) -> toml::value::Table {
        let mut table = toml::value::Table::new();
        table.insert(
            "motion".to_string(),
            toml::Value::String(self.motion.as_toml_str().to_string()),
        );
        for (slot, action) in &self.buttons {
            table.insert(slot.clone(), toml::Value::String(action.to_toml_str()));
        }
        // Last, so the button slots keep their sorted order above it.
        if !self.shaping.is_empty() {
            table.insert(SHAPING_KEY.to_string(), toml::Value::Table(self.shaping.to_toml_table()));
        }
        table
    }

    /// Parses one `[default]` or `[app.<class>]` table. `context` names the table in error
    /// messages (`"[default]"`, `"[app.Slack]"`) so a malformed file points at the right
    /// place rather than a generic "profiles.toml" error.
    fn from_toml_value(value: &toml::Value, context: &str) -> Result<Profile> {
        let table = value
            .as_table()
            .ok_or_else(|| Error::Protocol(format!("profiles.toml: {context} must be a table")))?;

        let motion = match table.get("motion") {
            Some(toml::Value::String(s)) => MotionSink::from_toml_str(s)?,
            Some(_) => {
                return Err(Error::Protocol(format!(
                    "profiles.toml: {context}.motion must be a string"
                )))
            }
            // Omitting `motion` entirely is allowed for an app table (it inherits nothing
            // automatically — see `Profiles::for_app`) and falls back to the same generic
            // built-in as a missing `[default]`: `spnav`, so any 6-DoF app is driven without
            // per-app configuration. Set `motion = "none"` explicitly for a non-3D app.
            None => MotionSink::Spnav,
        };

        let shaping = match table.get(SHAPING_KEY) {
            Some(toml::Value::Table(t)) => {
                ShapingOverride::parse(t, &format!("{context}.{SHAPING_KEY}"))?
            }
            Some(_) => {
                return Err(Error::Protocol(format!(
                    "profiles.toml: {context}.{SHAPING_KEY} must be a table"
                )))
            }
            None => ShapingOverride::default(),
        };

        let mut buttons = BTreeMap::new();
        for (key, val) in table {
            // `motion` is the sink name and `shaping` is the override table; neither is a
            // button slot, and the string check below would reject the latter outright.
            if key == "motion" || key == SHAPING_KEY {
                continue;
            }
            let s = val.as_str().ok_or_else(|| {
                Error::Protocol(format!("profiles.toml: {context}.{key} must be a string"))
            })?;
            validate_button_action(s, context, key)?;
            buttons.insert(key.clone(), parse_button_action(s));
        }

        Ok(Profile { motion, buttons, shaping })
    }
}

/// The full set of per-application profiles: a `[default]` plus zero or more `[app.<class>]`
/// entries, matched by [`Profiles::for_app`].
///
/// `PartialEq` but not `Eq`, for the same reason as [`Profile`]: shaping settings are `f64`.
#[derive(Debug, Clone, PartialEq)]
pub struct Profiles {
    default: Profile,
    apps: BTreeMap<String, Profile>,
    shaping: ShapingOverride,
    shaping_by_sink: BTreeMap<String, ShapingOverride>,
    driver_defaults: DriverState,
}

impl Profiles {
    /// Parses the documented shape (see the module docs). A missing `[default]` table is not
    /// an error — it is filled in with the generic built-in default (`motion = "spnav"`, no
    /// buttons) — but anything actually malformed (invalid TOML syntax, a `motion` value that
    /// isn't one of the four known sinks, a button value that isn't a string, an `[app.*]`
    /// entry that isn't a table) is rejected with `Err` rather than silently producing
    /// something wrong. This never panics on untrusted input.
    pub fn parse(toml_str: &str) -> Result<Profiles> {
        let value: toml::Value =
            toml::from_str(toml_str).map_err(|e| Error::Protocol(format!("profiles.toml: {e}")))?;
        let table = value
            .as_table()
            .ok_or_else(|| Error::Protocol("profiles.toml: expected a table at the top level".to_string()))?;

        let default = match table.get("default") {
            Some(v) => Profile::from_toml_value(v, "[default]")?,
            None => Profile {
                motion: MotionSink::Spnav,
                buttons: BTreeMap::new(),
                shaping: ShapingOverride::default(),
            },
        };

        let mut apps = BTreeMap::new();
        if let Some(app_section) = table.get("app") {
            let app_table = app_section
                .as_table()
                .ok_or_else(|| Error::Protocol("profiles.toml: [app] must be a table of tables".to_string()))?;
            for (class, v) in app_table {
                let profile = Profile::from_toml_value(v, &format!("[app.{class}]"))?;
                apps.insert(class.clone(), profile);
            }
        }

        let mut shaping = ShapingOverride::default();
        let mut shaping_by_sink = BTreeMap::new();
        let mut driver_defaults = DriverState::default();

        if let Some(section) = table.get("shaping") {
            let t = section.as_table().ok_or_else(|| {
                Error::Protocol("profiles.toml: [shaping] must be a table".to_string())
            })?;
            shaping = ShapingOverride::parse(t, "[shaping]")?;

            driver_defaults.rotation_lock =
                bool_field(t, "rotation_lock", "[shaping]")?.unwrap_or(false);
            driver_defaults.dominant = bool_field(t, "dominant", "[shaping]")?.unwrap_or(false);

            // Nested tables are per-sink overrides. Validating the name here means a typo'd
            // sink is reported rather than silently never applying to anything. `scale` is a
            // reserved field name (the per-axis multiplier table), not a sink — skip it.
            for (name, v) in t {
                let Some(sub) = v.as_table() else { continue };
                if name == "scale" {
                    continue;
                }
                MotionSink::from_toml_str(name)?;
                shaping_by_sink.insert(
                    name.clone(),
                    ShapingOverride::parse(sub, &format!("[shaping.{name}]"))?,
                );
            }
        }

        Ok(Profiles { default, apps, shaping, shaping_by_sink, driver_defaults })
    }

    /// Serialises back to the shape [`Self::parse`] accepts. `[app.*]` entries are emitted in
    /// sorted class order (a property of the underlying `BTreeMap`), and each profile's
    /// button slots are sorted the same way, so a round trip through `parse` -> `to_toml` of
    /// unchanged content is byte-for-byte stable — though not necessarily byte-identical to a
    /// hand-written original, since e.g. a bare command id is always written back out as the
    /// explicit `cmd:` form (see [`ButtonAction::to_toml_str`]).
    pub fn to_toml(&self) -> String {
        let mut root = toml::value::Table::new();
        root.insert("default".to_string(), toml::Value::Table(self.default.to_toml_table()));

        if !self.apps.is_empty() {
            let mut app_table = toml::value::Table::new();
            for (class, profile) in &self.apps {
                app_table.insert(class.clone(), toml::Value::Table(profile.to_toml_table()));
            }
            root.insert("app".to_string(), toml::Value::Table(app_table));
        }

        let mut shaping_table = self.shaping.to_toml_table();
        for (sink, ov) in &self.shaping_by_sink {
            if !ov.is_empty() {
                shaping_table.insert(sink.clone(), toml::Value::Table(ov.to_toml_table()));
            }
        }
        if self.driver_defaults.rotation_lock {
            shaping_table.insert("rotation_lock".to_string(), toml::Value::Boolean(true));
        }
        if self.driver_defaults.dominant {
            shaping_table.insert("dominant".to_string(), toml::Value::Boolean(true));
        }
        if !shaping_table.is_empty() {
            root.insert("shaping".to_string(), toml::Value::Table(shaping_table));
        }

        toml::to_string_pretty(&toml::Value::Table(root)).unwrap_or_default()
    }

    /// The profile for `app`: an exact match on window class, falling back to `[default]` for
    /// any class this file has no entry for. `app.title` is not currently used for matching —
    /// callers naturally have a full `FocusedApp` on hand from `focus::spawn`, so this takes
    /// one rather than a bare `&str`, but only `class` is consulted.
    pub fn for_app(&self, app: &FocusedApp) -> &Profile {
        self.apps.get(&app.class).unwrap_or(&self.default)
    }

    /// The fully resolved shaping settings for one (application, sink) pair.
    ///
    /// Overrides are applied lowest-precedence first — built-in, then `[shaping]`, then
    /// `[shaping.<sink>]`, then `[app.<class>.shaping]` — and each one only touches the
    /// fields it actually sets. That is what makes resolution per *field* rather than per
    /// *table*, so an app override of `speed` leaves a sink override of `curve` in force.
    pub fn shaping_for(&self, app: &FocusedApp, sink: MotionSink) -> ShapingSettings {
        let mut s = ShapingSettings::default();
        self.shaping.apply_to(&mut s);
        if let Some(ov) = self.shaping_by_sink.get(sink.as_toml_str()) {
            ov.apply_to(&mut s);
        }
        self.for_app(app).shaping.apply_to(&mut s);
        s
    }

    /// The startup value of the runtime driver toggles. `speed_trim` is never configured —
    /// it only ever moves via the `+`/`-` keys, and resets to 1.0 on restart.
    pub fn driver_defaults(&self) -> DriverState {
        self.driver_defaults
    }

    /// The exact bytes a freshly created `profiles.toml` should contain: the header comment
    /// followed by the starter configuration.
    pub fn starter_file_contents() -> String {
        format!("{STARTER_HEADER}\n{}", Profiles::starter().to_toml())
    }

    /// `$XDG_CONFIG_HOME/smnld/profiles.toml`, falling back to `~/.config/smnld/profiles.toml`
    /// — the same convention `bindings::BindingsFile::default_path` uses, so both
    /// configuration files live side by side.
    pub fn default_path() -> PathBuf {
        let config_home = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| {
                let home = std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."));
                home.join(".config")
            });
        config_home.join("smnld").join("profiles.toml")
    }

    /// Sensible starting content, encoding exactly what the design doc verified about real
    /// applications (see `docs/superpowers/specs/2026-08-17-per-application-driver-design.md`):
    ///
    /// - `[default]` routes motion through `uinput` — harmless with no buttons bound.
    /// - `Blender` gets the spnav socket, since that's the protocol it actually speaks.
    /// - `BambuStudio` and `OrcaSlicer` get `motion = None` — **the single most important
    ///   line in this file**. Both open the SpaceMouse Enterprise's HID device themselves via
    ///   hidapi (verified against the real AppImage binaries, not just their FUSE wrappers).
    ///   Routing motion to them too would double every input the user makes; staying off
    ///   their cap entirely is the only correct behaviour.
    /// - `Slack` also gets `motion = None` (it has no 6-DoF concept at all) plus the three
    ///   keystrokes 3Dconnexion's own driver would bind for it: copy, paste, and switch app.
    /// - `Google-chrome` routes motion through the `Onshape` sink, since that's how an
    ///   Onshape tab is actually driven — over the WAMP session, not a native protocol.
    pub fn starter() -> Profiles {
        let mut apps = BTreeMap::new();

        apps.insert(
            "Blender".to_string(),
            Profile { motion: MotionSink::Spnav, buttons: BTreeMap::new(), shaping: ShapingOverride::default() },
        );

        // See the doc comment above: this MUST stay `MotionSink::None`. Do not "fix" this to
        // route motion somewhere — that would double every input BambuStudio's own hidapi
        // connection to the device already delivers.
        apps.insert(
            "BambuStudio".to_string(),
            Profile { motion: MotionSink::None, buttons: BTreeMap::new(), shaping: ShapingOverride::default() },
        );
        // OrcaSlicer is a BambuStudio fork sharing the same hidapi behaviour — same reasoning,
        // same setting.
        apps.insert(
            "OrcaSlicer".to_string(),
            Profile { motion: MotionSink::None, buttons: BTreeMap::new(), shaping: ShapingOverride::default() },
        );

        let mut slack_buttons = BTreeMap::new();
        slack_buttons.insert("V3DK_1".to_string(), ButtonAction::Key("ctrl+c".to_string()));
        slack_buttons.insert("V3DK_2".to_string(), ButtonAction::Key("ctrl+v".to_string()));
        slack_buttons.insert("V3DK_3".to_string(), ButtonAction::Key("alt+Tab".to_string()));
        apps.insert(
            "Slack".to_string(),
            Profile { motion: MotionSink::None, buttons: slack_buttons, shaping: ShapingOverride::default() },
        );

        apps.insert(
            "Google-chrome".to_string(),
            Profile { motion: MotionSink::Onshape, buttons: BTreeMap::new(), shaping: ShapingOverride::default() },
        );

        // spacenavd applies sensitivity but is otherwise linear, and Blender scales on top
        // of whatever the socket sends. Shipping the expo curve here would make Blender feel
        // different from the daemon we are impersonating, so the starter file says so
        // explicitly rather than hiding a per-sink default in the code.
        let mut shaping_by_sink = BTreeMap::new();
        shaping_by_sink.insert(
            MotionSink::Spnav.as_toml_str().to_string(),
            ShapingOverride { curve: Some(1.0), ..ShapingOverride::default() },
        );

        Profiles {
            default: Profile {
                motion: MotionSink::Spnav,
                buttons: BTreeMap::new(),
                shaping: ShapingOverride::default(),
            },
            apps,
            shaping: ShapingOverride::default(),
            shaping_by_sink,
            driver_defaults: DriverState::default(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaping::{Axis, DriverAction};

    fn app(class: &str) -> FocusedApp {
        FocusedApp { class: class.to_string(), title: String::new() }
    }

    // -- parse_button_action -------------------------------------------------------------

    #[test]
    fn parses_cmd_prefix() {
        assert_eq!(parse_button_action("cmd:extrude"), ButtonAction::Command("extrude".to_string()));
    }

    #[test]
    fn parses_key_combo() {
        assert_eq!(parse_button_action("key:ctrl+c"), ButtonAction::Key("ctrl+c".to_string()));
        assert_eq!(parse_button_action("key:alt+Tab"), ButtonAction::Key("alt+Tab".to_string()));
    }

    #[test]
    fn parses_v3dk_code() {
        assert_eq!(parse_button_action("v3dk:31"), ButtonAction::V3dk(31));
    }

    #[test]
    fn parses_macro_sequence() {
        assert_eq!(
            parse_button_action("macro:ctrl+c; ctrl+v"),
            ButtonAction::Macro(vec!["ctrl+c".to_string(), "ctrl+v".to_string()]),
        );
        // A single-combo macro is still a macro (a one-tap sequence), distinct from `key:`
        // which holds until release.
        assert_eq!(parse_button_action("macro:g"), ButtonAction::Macro(vec!["g".to_string()]));
        // Stray and trailing separators drop empty entries; an all-empty macro is nothing.
        assert_eq!(parse_button_action("macro: a ;; b ;"), ButtonAction::Macro(vec!["a".to_string(), "b".to_string()]));
        assert_eq!(parse_button_action("macro:"), ButtonAction::None);
        assert_eq!(parse_button_action("macro: ; "), ButtonAction::None);
    }

    #[test]
    fn a_macro_round_trips_through_to_toml_str() {
        let action = parse_button_action("macro:ctrl+c; ctrl+v");
        assert_eq!(parse_button_action(&action.to_toml_str()), action);
    }

    #[test]
    fn parses_none_and_empty() {
        assert_eq!(parse_button_action("none"), ButtonAction::None);
        assert_eq!(parse_button_action(""), ButtonAction::None);
    }

    #[test]
    fn a_bare_string_is_a_command_id() {
        // The existing bindings.toml shape: every value was a bare Onshape command id.
        assert_eq!(parse_button_action("extrude"), ButtonAction::Command("extrude".to_string()));
    }

    /// The compatibility trap, spelled out exactly as the spec demands: `key:<number>` is the
    /// old way to say "navlib code", and MUST keep meaning that — not "type these digits" —
    /// or a user's existing `key:31` (FIT) would silently start typing "31" instead.
    #[test]
    fn key_with_a_purely_numeric_value_means_v3dk_not_a_literal_keystroke() {
        assert_eq!(parse_button_action("key:31"), ButtonAction::V3dk(31));
        assert_eq!(parse_button_action("key:0"), ButtonAction::V3dk(0));
        // But a combo that merely contains digits alongside real key names is still a combo.
        assert_eq!(parse_button_action("key:super+shift+4"), ButtonAction::Key("super+shift+4".to_string()));
        assert_eq!(parse_button_action("key:F5"), ButtonAction::Key("F5".to_string()));
    }

    // -- Profiles::parse / to_toml --------------------------------------------------------

    const GOOD: &str = r#"
        [default]
        motion = "uinput"

        [app.Blender]
        motion = "spnav"

        [app.BambuStudio]
        motion = "none"
        V3DK_1 = "key:ctrl+z"
    "#;

    #[test]
    fn parses_the_documented_shape() {
        let p = Profiles::parse(GOOD).expect("parse");
        assert_eq!(p.default.motion, MotionSink::Uinput);
        assert_eq!(p.for_app(&app("Blender")).motion, MotionSink::Spnav);
        let bambu = p.for_app(&app("BambuStudio"));
        assert_eq!(bambu.motion, MotionSink::None);
        assert_eq!(bambu.buttons.get("V3DK_1"), Some(&ButtonAction::Key("ctrl+z".to_string())));
    }

    #[test]
    fn to_toml_round_trips_through_parse() {
        let p = Profiles::parse(GOOD).expect("parse");
        let s = p.to_toml();
        let p2 = Profiles::parse(&s).expect("reparse");
        assert_eq!(p, p2, "round trip through to_toml changed the profiles");
    }

    #[test]
    fn class_match_beats_default() {
        let p = Profiles::parse(GOOD).expect("parse");
        assert_eq!(p.for_app(&app("Blender")).motion, MotionSink::Spnav);
        assert_ne!(p.for_app(&app("Blender")).motion, p.default.motion);
    }

    #[test]
    fn unknown_app_gets_default() {
        let p = Profiles::parse(GOOD).expect("parse");
        assert_eq!(p.for_app(&app("SomeRandomApp")), &p.default);
    }

    #[test]
    fn malformed_file_errors_rather_than_panicking() {
        assert!(Profiles::parse("[default\nmotion = \"uinput\"").is_err(), "bad TOML syntax");
        assert!(
            Profiles::parse("[default]\nmotion = \"not-a-real-sink\"").is_err(),
            "unknown motion sink"
        );
        assert!(
            Profiles::parse("[default]\nmotion = 5").is_err(),
            "motion must be a string"
        );
        assert!(
            Profiles::parse("[app]\nBlender = \"not-a-table\"").is_err(),
            "an [app.*] entry must be a table"
        );
        assert!(Profiles::parse("").is_ok(), "an empty file just means all-default");
    }

    #[test]
    fn missing_default_table_falls_back_to_the_built_in_default() {
        let p = Profiles::parse(r#"[app.Blender]
motion = "spnav"
"#)
        .expect("parse");
        assert_eq!(p.default.motion, MotionSink::Spnav);
        assert!(p.default.buttons.is_empty());
    }

    #[test]
    fn an_app_table_may_omit_motion_and_still_get_the_harmless_default() {
        let p = Profiles::parse(r#"[app.Slack]
V3DK_1 = "key:ctrl+c"
"#)
        .expect("parse");
        assert_eq!(p.for_app(&app("Slack")).motion, MotionSink::Spnav);
    }

    // -- starter() -------------------------------------------------------------------------

    #[test]
    fn starter_sets_bambustudio_and_orcaslicer_to_none() {
        let p = Profiles::starter();
        assert_eq!(
            p.for_app(&app("BambuStudio")).motion,
            MotionSink::None,
            "BambuStudio opens the device itself via hidapi; routing motion to it doubles every input"
        );
        assert_eq!(
            p.for_app(&app("OrcaSlicer")).motion,
            MotionSink::None,
            "OrcaSlicer is a BambuStudio fork with the same hidapi behaviour"
        );
    }

    #[test]
    fn starter_covers_the_rest_of_the_verified_applications() {
        let p = Profiles::starter();
        assert_eq!(p.default.motion, MotionSink::Spnav);
        assert_eq!(p.for_app(&app("Blender")).motion, MotionSink::Spnav);
        assert_eq!(p.for_app(&app("Slack")).motion, MotionSink::None);
        assert_eq!(p.for_app(&app("Google-chrome")).motion, MotionSink::Onshape);

        let slack = p.for_app(&app("Slack"));
        assert_eq!(slack.buttons.get("V3DK_1"), Some(&ButtonAction::Key("ctrl+c".to_string())));
        assert_eq!(slack.buttons.get("V3DK_2"), Some(&ButtonAction::Key("ctrl+v".to_string())));
        assert_eq!(slack.buttons.get("V3DK_3"), Some(&ButtonAction::Key("alt+Tab".to_string())));
    }

    #[test]
    fn starter_round_trips_through_to_toml() {
        let p = Profiles::starter();
        let s = p.to_toml();
        let p2 = Profiles::parse(&s).expect("starter() output must itself be valid profiles.toml");
        assert_eq!(p, p2);
    }

    #[test]
    fn default_path_honours_xdg_config_home() {
        let dir = std::env::temp_dir().join(format!("nlserver-profiles-test-xdg-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        let previous = std::env::var_os("XDG_CONFIG_HOME");
        std::env::set_var("XDG_CONFIG_HOME", &dir);

        let p = Profiles::default_path();

        match previous {
            Some(v) => std::env::set_var("XDG_CONFIG_HOME", v),
            None => std::env::remove_var("XDG_CONFIG_HOME"),
        }

        assert_eq!(p, dir.join("smnld").join("profiles.toml"));
        std::fs::remove_dir_all(&dir).ok();
    }
    // -- [shaping] tables ----------------------------------------------------------------

    #[test]
    fn shaping_defaults_when_the_file_says_nothing() {
        let p = Profiles::parse("").unwrap();
        let s = p.shaping_for(&app("Whatever"), MotionSink::Uinput);
        assert_eq!(s, ShapingSettings::default());
        assert_eq!(p.driver_defaults(), DriverState::default());
    }

    #[test]
    fn a_global_shaping_table_applies_everywhere() {
        let p = Profiles::parse("[shaping]\nspeed = 2.0\n").unwrap();
        assert_eq!(p.shaping_for(&app("A"), MotionSink::Spnav).speed, 2.0);
        assert_eq!(p.shaping_for(&app("B"), MotionSink::Onshape).speed, 2.0);
    }

    #[test]
    fn a_sink_override_beats_the_global() {
        let p =
            Profiles::parse("[shaping]\ncurve = 1.5\n\n[shaping.spnav]\ncurve = 1.0\n").unwrap();
        assert_eq!(p.shaping_for(&app("A"), MotionSink::Spnav).curve, 1.0);
        assert_eq!(p.shaping_for(&app("A"), MotionSink::Onshape).curve, 1.5);
    }

    #[test]
    fn resolution_is_per_field_not_per_table() {
        // The trap: an app override must not discard the sink override for other fields.
        let toml = r#"
[shaping]
speed = 1.0
curve = 1.5

[shaping.spnav]
curve = 1.0

[app.Blender]
motion = "spnav"

[app.Blender.shaping]
speed = 0.7
"#;
        let p = Profiles::parse(toml).unwrap();
        let s = p.shaping_for(&app("Blender"), MotionSink::Spnav);
        assert_eq!(s.speed, 0.7, "app override should apply");
        assert_eq!(s.curve, 1.0, "sink override must survive the app override");
    }

    #[test]
    fn driver_defaults_come_from_the_global_table() {
        let p = Profiles::parse("[shaping]\nrotation_lock = true\ndominant = true\n").unwrap();
        let d = p.driver_defaults();
        assert!(d.rotation_lock && d.dominant);
        assert_eq!(d.speed_trim, 1.0, "trim is never configured, only stepped at runtime");
    }

    #[test]
    fn axis_lists_parse_into_sets() {
        let p = Profiles::parse("[shaping]\ninvert = [\"ty\"]\ndisabled = [\"rz\", \"tz\"]\n")
            .unwrap();
        let s = p.shaping_for(&app("A"), MotionSink::Uinput);
        assert!(s.invert.has(Axis::Ty) && !s.invert.has(Axis::Tx));
        assert!(s.disabled.has(Axis::Rz) && s.disabled.has(Axis::Tz));
    }

    #[test]
    fn per_axis_scale_parses_and_defaults_unlisted_axes_to_one() {
        let p = Profiles::parse("[shaping]\nscale = { rz = 1.68, tx = 0.5 }\n").unwrap();
        let s = p.shaping_for(&app("A"), MotionSink::Uinput);
        assert_eq!(s.scale.get(Axis::Rz), 1.68);
        assert_eq!(s.scale.get(Axis::Tx), 0.5);
        assert_eq!(s.scale.get(Axis::Ry), 1.0, "an unlisted axis stays 1.0");
    }

    #[test]
    fn a_scale_table_is_not_mistaken_for_a_sink_override() {
        // `scale` is a table under [shaping], the same shape as a `[shaping.<sink>]` section,
        // so the sink loop must skip it rather than reject it as an unknown motion sink.
        assert!(
            Profiles::parse("[shaping]\nscale = { rz = 1.68 }\n").is_ok(),
            "scale must not be read as a sink name"
        );
    }

    #[test]
    fn scale_round_trips_and_an_all_one_scale_normalises_away() {
        let p = Profiles::parse("[shaping]\nscale = { rz = 1.68 }\n").unwrap();
        let reparsed = Profiles::parse(&p.to_toml()).expect("scale must round-trip");
        assert_eq!(p, reparsed);
        // An explicit all-1.0 scale means "no scaling" and must not survive as a set field,
        // or a round trip through to_toml (which omits it) would not be byte-stable.
        let none = Profiles::parse("[shaping]\nscale = { tx = 1.0 }\n").unwrap();
        assert!(none.shaping_for(&app("A"), MotionSink::Uinput).scale.is_default());
    }

    #[test]
    fn a_bad_scale_value_is_an_error_naming_the_axis() {
        assert!(Profiles::parse("[shaping]\nscale = { rz = 0.0 }\n").is_err(), "0 is out of range");
        assert!(Profiles::parse("[shaping]\nscale = { nope = 2.0 }\n").is_err(), "unknown axis");
    }

    #[test]
    fn out_of_range_values_are_errors_naming_the_value() {
        for (toml, needle) in [
            ("[shaping]\nspeed = 0.0\n", "0"),
            ("[shaping]\nspeed = -1.0\n", "-1"),
            ("[shaping]\ncurve = 0.0\n", "0"),
            ("[shaping]\ndeadzone = 1.0\n", "1"),
            ("[shaping]\ndeadzone = -0.5\n", "-0.5"),
        ] {
            let err = Profiles::parse(toml).unwrap_err().to_string();
            assert!(err.contains(needle), "{toml:?} -> {err}");
        }
    }

    #[test]
    fn an_unknown_sink_table_is_an_error() {
        let err = Profiles::parse("[shaping.onshpae]\nspeed = 1.0\n").unwrap_err().to_string();
        assert!(err.contains("onshpae"), "{err}");
    }

    #[test]
    fn an_unknown_axis_name_in_the_file_is_an_error() {
        let err =
            Profiles::parse("[shaping]\ninvert = [\"wobble\"]\n").unwrap_err().to_string();
        assert!(err.contains("wobble"), "{err}");
    }

    #[test]
    fn a_shaping_key_is_not_mistaken_for_a_button() {
        // `Profile::from_toml_value` treats every non-`motion` key as a button slot; the
        // shaping table is a table, not a string, and must be skipped explicitly.
        let p = Profiles::parse(
            "[app.Blender]\nmotion = \"spnav\"\n\n[app.Blender.shaping]\nspeed = 0.5\n",
        )
        .unwrap();
        let profile = p.for_app(&app("Blender"));
        assert!(
            profile.buttons.is_empty(),
            "shaping must not become a button: {:?}",
            profile.buttons
        );
        assert_eq!(p.shaping_for(&app("Blender"), MotionSink::Spnav).speed, 0.5);
    }

    #[test]
    fn shaping_survives_a_to_toml_round_trip() {
        let toml = r#"
[shaping]
speed = 2.0
invert = ["ty"]

[shaping.spnav]
curve = 1.0

[app.Blender]
motion = "spnav"

[app.Blender.shaping]
speed = 0.7
"#;
        let a = Profiles::parse(toml).unwrap();
        let b = Profiles::parse(&a.to_toml()).unwrap();
        assert_eq!(a, b, "round trip must be lossless");
        assert_eq!(b.to_toml(), a.to_toml(), "and byte-stable");
    }

    #[test]
    fn the_starter_config_pins_spnav_to_a_linear_curve() {
        let s = Profiles::starter();
        assert_eq!(s.shaping_for(&app("Blender"), MotionSink::Spnav).curve, 1.0);
        assert_eq!(
            s.shaping_for(&app("Google-chrome"), MotionSink::Onshape).curve,
            crate::nav::shape::RESPONSE_EXP
        );
    }
    // -- driver actions ------------------------------------------------------------------

    #[test]
    fn driver_actions_parse_and_round_trip() {
        for a in DriverAction::ALL {
            let spelling = format!("driver:{}", a.as_toml_str());
            assert_eq!(parse_button_action(&spelling), ButtonAction::Driver(a));
            assert_eq!(ButtonAction::Driver(a).to_toml_str(), spelling);
        }
    }

    #[test]
    fn an_unknown_driver_name_is_an_error_in_a_file() {
        let err = Profiles::parse("[default]\nV3DK_1 = \"driver:frobnicate\"\n")
            .unwrap_err()
            .to_string();
        assert!(err.contains("frobnicate"), "{err}");
    }

    #[test]
    fn the_rotation_toggle_is_bound_by_default() {
        // The one dedicated hardware key for this: usage 27 / V3DK 40, confirmed firing on a
        // real unit.
        assert_eq!(builtin_driver_action("V3DK_ROTATE"), Some(DriverAction::RotationLock));
    }

    #[test]
    fn slots_this_device_has_no_key_for_are_not_bound_by_default() {
        // A sweep of every non-function button on real hardware — five QuickView, three
        // CustomView, eight Keyboard Modifiers, Menu and Fit — never reported usage 28, 29,
        // 30 or 31. The manual agrees: Dominant is an Advanced Settings checkbox and Speed is
        // a slider, neither has a key. A default bound to a key that cannot fire looks like a
        // broken feature rather than an unbound one, so there is none.
        for slot in ["V3DK_DOM_AXIS", "V3DK_PLUS", "V3DK_MINUS", "V3DK_PAN_ZOOM"] {
            assert_eq!(builtin_driver_action(slot), None, "{slot} must have no default");
        }
        // ...and an ordinary function key obviously has none either.
        assert_eq!(builtin_driver_action("V3DK_1"), None);
    }

    #[test]
    fn every_driver_action_is_still_bindable_by_hand() {
        // Dropping the dead defaults must not drop the actions: dominant and the speed trim
        // are still reachable, just on a key the user picks.
        for a in DriverAction::ALL {
            let toml = format!("[app.Blender]\nV3DK_5 = \"driver:{}\"\n", a.as_toml_str());
            let p = Profiles::parse(&toml).unwrap();
            assert_eq!(
                p.for_app(&app("Blender")).buttons.get("V3DK_5"),
                Some(&ButtonAction::Driver(a)),
                "{} must still be bindable",
                a.as_toml_str()
            );
        }
    }

    #[test]
    fn the_built_ins_are_not_written_into_the_starter_file() {
        // They must NOT live in [default]: `for_app` replaces rather than merges, so a
        // driver key in [default] would stop working the moment an [app.*] table has focus.
        let s = Profiles::starter();
        let toml = s.to_toml();
        for (slot, _) in DRIVER_KEY_DEFAULTS {
            assert!(!toml.contains(slot), "{slot} must not be written to the file:\n{toml}");
        }
    }

    #[test]
    fn a_built_in_driver_key_is_not_a_button_in_any_profile() {
        // Sanity: the starter config's own app tables must not shadow them either.
        let s = Profiles::starter();
        for class in ["Blender", "BambuStudio", "Slack", "Google-chrome", "Unknown"] {
            let p = s.for_app(&app(class));
            for (slot, _) in DRIVER_KEY_DEFAULTS {
                assert!(!p.buttons.contains_key(slot), "{class} shadows {slot}");
            }
        }
    }

    #[test]
    fn the_starter_file_parses_with_its_header() {
        let text = Profiles::starter_file_contents();
        let parsed = Profiles::parse(&text).expect("the header must not break parsing");
        assert_eq!(parsed, Profiles::starter(), "the header must not change the config");
    }

    #[test]
    fn the_header_documents_every_driver_key_and_action() {
        let h = STARTER_HEADER;
        for (slot, action) in DRIVER_KEY_DEFAULTS {
            assert!(h.contains(slot), "header must name {slot}");
            assert!(h.contains(action.as_toml_str()), "header must name {}", action.as_toml_str());
        }
    }
}
