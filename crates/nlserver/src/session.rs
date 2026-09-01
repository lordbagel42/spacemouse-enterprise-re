use crate::bindings::Bindings;
use crate::device::DeviceEvent;
use crate::shaping::{DriverState, Shaper, ShapingSettings};
use crate::nav::{Axes, Examine, Mat4, Vec3};
use crate::objects::{ConnexionId, InstanceId, ObjectStore};
use crate::protolog::ProtoLog;
use crate::reverse::{event_for, read_call, update_call, Correlator};
use crate::wamp::{Message, Prefixes};
use serde_json::{json, Value};
use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

/// Axes must be at rest this long before a motion burst is closed.
pub const IDLE_TIMEOUT: Duration = Duration::from_millis(250);

/// Minimum time between emitted `view.affine` updates — the fix for the measured
/// 20 ms/49.5 Hz clamp on the outgoing motion pipeline (`crates/nlserver/src/device.rs`
/// used to sleep 20 ms after every poll iteration, event or not). Every sample is
/// still integrated into the camera the moment it arrives, with nothing ever lost —
/// `Examine::step` is cumulative — but only one `view.affine` frame is sent per
/// interval, since emitting one per sample at the device's real rate (up to ~1 kHz,
/// see `crates/nlserver/README.md`) would flood Onshape. Coalescing costs nothing:
/// the matrix already contains every skipped increment by the time it is finally
/// sent. Defaults to 8 ms (~125 Hz) — comfortably above the 50 Hz users were
/// complaining about, far below the flood ceiling — and is overridable via
/// `Session::set_min_emit_interval` (wired to `smnld serve --motion-hz`).
pub const DEFAULT_MIN_EMIT_INTERVAL: Duration = Duration::from_millis(8);

/// Floor on the view-relative motion scale, so translation never collapses to zero speed when
/// the camera sits exactly on the pivot (perspective) or the view box reads degenerate. A
/// small positive value keeps the puck responsive without materially affecting normal scales.
const MIN_MOTION_SCALE: f64 = 1e-3;

/// Ceiling on the elapsed time between two motion samples that `on_motion` will ever treat
/// as real elapsed time when integrating `Examine::step`.
///
/// The device reports at roughly 62 Hz — about 16 ms between samples, per
/// `SpaceMouse-Enterprise-Protocol.md` §2.1 — so a gap of much more than a couple of sample
/// intervals is not the user moving the puck in slow motion; it is `smnld`'s own async task
/// having been blocked by something else (a scheduler hiccup, or — before the catalogue/icon
/// persistence fix in `bin/smnld.rs` — synchronous disk I/O sharing the same task that pumps
/// motion). Measured against real Onshape sessions, that blocking produced `dt` gaps up to
/// 221.7 ms, 20% of steps over 4x the median and one 25x outlier.
///
/// Feeding a raw 221 ms `dt` into `Examine::step` integrates as though the user moved the
/// puck roughly 14x farther in that one sample than they actually did in 16 ms — a stall,
/// then a violent lurch once the delayed sample finally lands. The user did not move the
/// puck 10x further during a scheduler hiccup, so integrating as if they had is simply wrong.
/// Clamping `dt` at three sample intervals (50 ms) instead caps the resulting step at what 50
/// ms of real, continuous motion would have produced: a stall now yields a slightly
/// undershot step rather than an overshoot, which is far less noticeable and — because it can
/// only ever be too small, never too large — can never itself become a visible jump.
const MAX_INTEGRATION_DT: f64 = 0.05;

/// Ray thickness for the auto-pivot hit test (`hit.aperture`), as a fraction of the
/// Orthographic zoom gain: e-folds of view-box size per second at full deflection. At 1.5,
/// a full second of full push scales the frame by e^±1.5 (~4.5×), which matches the pace of
/// the perspective dolly closely enough that switching projection modes does not feel like a
/// different control. Applied as `exp(-ZOOM_RATE * zoom * dt)` — see `apply_ortho_zoom`.
const ZOOM_RATE: f64 = 1.5;

/// scene's diagonal (`Scene::diagonal`) — "a small value, a few percent of view
/// extent" per `Onshape-3DxWare-Protocol.md` §3.4. Scaling off the diagonal keeps the
/// ray sensible whether the model is a bracket or a full assembly, the same reasoning
/// `Examine::K_T` uses for translation speed.
const HIT_APERTURE_FRACTION: f64 = 0.02;

/// How many tunnelled `self:read` calls may sit unanswered at once. A client
/// that goes quiet mid-session must not grow `Session::reads` or `Correlator`
/// without bound; past this many, the oldest is evicted.
///
/// `self:update` is fire-and-forget and deliberately does not use this ring —
/// see `issue_update`.
const MAX_PENDING_CALLS: usize = 256;

/// How long an issued `self:read` may go unanswered before it is evicted as
/// though it had failed. The spec requires navigation to continue on the last
/// known camera rather than wait forever for a browser that has gone quiet
/// (e.g. a large model still parsing its JS).
pub const READ_TIMEOUT: Duration = Duration::from_secs(10);

/// Serialise a camera matrix in the convention the controller asked for.
///
/// `nav` is column-major throughout; this is the only place the flag is honoured.
pub fn matrix_to_value(m: &Mat4, row_major: bool) -> Value {
    let s = m.as_slice();
    if !row_major {
        return json!(s.to_vec());
    }
    let mut out = vec![0.0f64; 16];
    for c in 0..4 {
        for r in 0..4 {
            out[r * 4 + c] = s[c * 4 + r];
        }
    }
    json!(out)
}

/// Parse a camera matrix, undoing the convention. `None` for anything malformed or
/// non-finite — a NaN reaching the camera would corrupt the view with no way back.
pub fn matrix_from_value(v: &Value, row_major: bool) -> Option<Mat4> {
    let a = v.as_array()?;
    if a.len() != 16 {
        return None;
    }
    let mut vals = [0.0f64; 16];
    for (i, x) in a.iter().enumerate() {
        let f = x.as_f64()?;
        if !f.is_finite() {
            return None;
        }
        vals[i] = f;
    }
    if row_major {
        let mut t = [0.0f64; 16];
        for c in 0..4 {
            for r in 0..4 {
                t[c * 4 + r] = vals[r * 4 + c];
            }
        }
        vals = t;
    }
    Some(Mat4::from_cols(&vals))
}

/// A `bindings.toml` slot's value, once `press`/`release` have told the two forms apart:
/// an ordinary Onshape command id (dispatched as `commands.activeCommand`), or the
/// `key:<n>` form (dispatched as `events.keyPress`/`events.keyRelease`, carrying the raw
/// navlib key code `<n>` — see `Onshape-3DxWare-Protocol.md` §3.4). This is how the two keys
/// with no Onshape command at all, `V3DK_FIT`/`V3DK_MENU`, get anywhere: see
/// `crate::defaults::FIXED_KEY_DEFAULTS`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum BindingValue {
    Command(String),
    Key(u32),
}

/// Parse one `bindings.toml` slot value. `key:<n>` parses to [`BindingValue::Key`] only when
/// `<n>` is a valid `u32` — `"key:"` and `"key:abc"` both fall through to
/// [`BindingValue::Command`], since Onshape command ids are opaque strings we do not
/// control and one could legitimately be named that. Silently misreading a real command id
/// as a malformed key binding would be worse than the reverse: a `key:` typo simply behaves
/// as an (almost certainly unbound) command id instead of erroring.
fn parse_binding_value(raw: &str) -> BindingValue {
    if let Some(rest) = raw.strip_prefix("key:") {
        if let Ok(code) = rest.parse::<u32>() {
            return BindingValue::Key(code);
        }
    }
    BindingValue::Command(raw.to_string())
}

/// What a pending tunnelled read was asking about, so its reply can be routed.
#[derive(Debug, Clone)]
struct PendingRead {
    prop: String,
    instance: InstanceId,
}

/// Where a motion gesture sits in the camera-then-pivot handshake done once at its
/// start (`on_motion`, `on_read_reply`; hit-test vocabulary from
/// `Onshape-3DxWare-Protocol.md` §3.4).
///
/// The camera `Session` caches (`Examine::camera`) is only ever refreshed by a
/// `view.affine` reply. Between gestures the user keeps panning, zooming and orbiting
/// with the mouse, so that cache goes stale the instant focus is taken and stays stale
/// until something re-reads it. Integrating a fresh gesture's first sample onto a
/// stale cache is the teleport bug: the camera snaps to wherever it was when focus was
/// taken, plus a small delta. The fix is to re-read `view.affine` at the START of
/// every gesture — not just at focus — and hold off putting anything derived from the
/// old matrix on the wire until the fresh one lands.
///
/// The pivot handshake rides the same machine: once the camera is fresh, a hit test
/// (`hit.lookfrom`/`hit.direction`/`hit.aperture`/`hit.selectionOnly`, then a
/// `hit.lookat` read) picks what the user is actually looking at as the orbit centre
/// for the whole gesture, instead of a session-wide fixed pivot.
///
/// Invariant: this is `Idle` exactly when `Session::moving` is `false` —
/// `Session::end_burst` resets it to `Idle` regardless of how far the handshake got.
#[derive(Debug, Clone, PartialEq)]
enum GestureState {
    /// No gesture in progress.
    Idle,
    /// `motion=true` has gone out and a fresh `view.affine` read is pending. Motion
    /// samples are discarded — not integrated, not emitted — until it resolves (reply
    /// or timeout); see `on_motion`.
    AwaitingCamera { affine_call: String },
    /// The camera is fresh and integration/emission has resumed; a `hit.lookat` read
    /// is pending to choose this gesture's pivot.
    AwaitingHit { lookat_call: String },
    /// Camera fresh, pivot chosen: normal per-sample integration and emission.
    Active,
}

/// One WebSocket connection's whole protocol state.
///
/// Synchronous by design: `handle` maps a message to the messages to send, with no
/// I/O, so the documented frame sequences replay directly in tests.
pub struct Session {
    conn_id: String,
    log: ProtoLog,
    objects: ObjectStore,
    prefixes: Prefixes,
    correlator: Correlator,
    reads: HashMap<String, PendingRead>,
    /// Insertion order and issue time of every `self:read` issued via
    /// `issue_read`, so the oldest can be evicted once too many are outstanding
    /// (`MAX_PENDING_CALLS`) or once it has been unanswered too long
    /// (`READ_TIMEOUT`). `self:update` never appears here — see `issue_update`.
    pending_order: VecDeque<(String, Instant)>,
    examine: Examine,
    /// This connection's shaper. Lives here rather than in `drive()` so `on_motion` keeps
    /// its signature — and with it all forty of its existing call sites and the tests behind
    /// them, which are the regression proof that default settings change nothing.
    shaper: Shaper,
    session_id: String,
    moving: bool,
    last_motion: Option<Instant>,
    /// When the last `view.affine` was actually put on the wire. `None` means the
    /// current burst (if any) has not emitted yet — so the very first sample of a
    /// gesture always emits immediately, matching `motion=true` going out on the
    /// same sample. See `DEFAULT_MIN_EMIT_INTERVAL` / `on_motion`.
    last_emit: Option<Instant>,
    /// True whenever `examine`'s camera has integrated motion since the last emitted
    /// `view.affine` — i.e. there is something on the camera that the client has not
    /// been told about yet. Checked by `end_burst` so a gesture that ends between two
    /// throttled emits still sends its final position instead of silently dropping it.
    unsent_motion: bool,
    /// Whether the focused view is a perspective projection. `Some(false)` is orthographic,
    /// where zooming by dollying the camera does nothing on screen — see `on_motion`'s zoom
    /// handling. `None` until the `view.perspective` read issued at focus lands; treated as
    /// orthographic in the meantime, since that is Onshape's default and the case that needs
    /// the extents path.
    perspective: Option<bool>,
    /// The focused view's extents box `[minx,miny,minz, maxx,maxy,maxz]`, from the
    /// `view.extents` read at focus and updated locally as orthographic zoom scales it. The
    /// box the parallel projection frames *is* the zoom level, so this is what zoom edits in
    /// an orthographic view. `None` until the read lands (no box, no extents-zoom).
    view_extents: Option<[f64; 6]>,
    /// True when orthographic zoom has scaled `view_extents` since the last emit — the
    /// extents analogue of `unsent_motion`, so a coalesced or gesture-final flush sends the
    /// new box instead of dropping it.
    unsent_extents: bool,
    /// The current puck deflection, in view convention, treated as a *velocity* and held
    /// between the device's ~62 Hz reports. Device samples only refresh this; the `advance`
    /// timer integrates it. `Axes::default` (all zero) means the puck is centred.
    held: Axes,
    /// When `advance` last integrated, so it can compute the elapsed `dt` for the next tick.
    /// Reset whenever integration is not running, so an idle stretch never banks a large dt.
    last_advance: Option<Instant>,
    /// How often `on_motion` may put a `view.affine` on the wire. Every sample is
    /// still integrated regardless — see the module note on `DEFAULT_MIN_EMIT_INTERVAL`.
    min_emit_interval: Duration,
    last_read_by_prop: HashMap<String, String>,
    /// Id source for `self:update`, independent of `Correlator`: updates are
    /// fire-and-forget and nothing ever awaits or evicts them. See `issue_update`.
    update_counter: u64,
    /// The ActionSet Onshape most recently announced via `commands.activeSet`
    /// (a full `commands.tree` push carries one too). `Default` until Onshape
    /// says otherwise — the two ActionSets use different id namespaces (plain
    /// ids like `extrude` under `Default`, prefixed ones like `Sketch-extrude`
    /// under `Assembly`), so every binding lookup goes through this.
    active_set: String,
    /// The most recently pushed `commands.tree`, paired with the ActionSet it
    /// belongs to, waiting to be persisted by the caller. `Session` does no
    /// I/O itself; `take_pushed_catalogue` is the drain point a daemon polls
    /// to hand the tree to `CatalogueStore`. A bare `activeSet` change (no
    /// tree) leaves whatever is here untouched — see `capture_commands_push`.
    pushed_catalogue: Option<(String, Value)>,
    /// Icons pushed since the last drain, decoded from base64 to raw SVG
    /// bytes and waiting for `take_pushed_icons` to hand them to the caller
    /// for persistence, for the same reason `pushed_catalogue` exists.
    pushed_icons: Vec<(String, Vec<u8>)>,
    /// The current gesture's progress through the camera-then-pivot handshake — see
    /// `GestureState`.
    gesture: GestureState,
}

impl Session {
    pub fn new(conn_id: String, log: ProtoLog) -> Session {
        // Seed from the connection id so ids differ per connection but tests stay
        // deterministic for a given id.
        let seed = conn_id.bytes().fold(0xcbf29ce484222325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x100000001b3)
        });
        Session {
            conn_id,
            log,
            objects: ObjectStore::new(seed),
            prefixes: Prefixes::new(),
            correlator: Correlator::new(),
            reads: HashMap::new(),
            pending_order: VecDeque::new(),
            examine: Examine::new(),
            shaper: Shaper::with_defaults(),
            session_id: format!("{seed:016x}"),
            moving: false,
            last_motion: None,
            last_emit: None,
            unsent_motion: false,
            perspective: None,
            view_extents: None,
            unsent_extents: false,
            held: Axes::default(),
            last_advance: None,
            min_emit_interval: DEFAULT_MIN_EMIT_INTERVAL,
            last_read_by_prop: HashMap::new(),
            update_counter: 0,
            active_set: "Default".to_string(),
            pushed_catalogue: None,
            pushed_icons: Vec::new(),
            gesture: GestureState::Idle,
        }
    }

    pub fn examine(&self) -> &Examine {
        &self.examine
    }

    /// Updates how this connection shapes device samples. `drive()` calls this whenever the
    /// focused app, the loaded profiles, or the runtime driver state changes.
    pub fn set_shaping(&mut self, settings: ShapingSettings, state: DriverState) {
        self.shaper.set_settings(settings);
        self.shaper.set_state(state);
    }

    /// Override how often `on_motion` may emit a `view.affine` (see
    /// `DEFAULT_MIN_EMIT_INTERVAL`). Wired to `smnld serve --motion-hz`; every sample
    /// keeps integrating regardless of what this is set to.
    pub fn set_min_emit_interval(&mut self, interval: Duration) {
        self.min_emit_interval = interval;
    }

    /// The ActionSet currently in effect (`"Default"` until Onshape says
    /// otherwise). Bindings are looked up under this, never blind — see the
    /// module-level note on `active_set`.
    pub fn active_set(&self) -> &str {
        &self.active_set
    }

    /// Takes the most recently pushed `commands.tree`, if any is waiting.
    /// `None` both before the first push and immediately after a drain, until
    /// Onshape pushes a fresh one. `Session` never persists this itself — see
    /// the struct-level note on `pushed_catalogue`.
    pub fn take_pushed_catalogue(&mut self) -> Option<(String, Value)> {
        self.pushed_catalogue.take()
    }

    /// Takes every icon pushed since the last drain, decoded from base64 to
    /// raw SVG bytes. Empty when nothing new has arrived.
    pub fn take_pushed_icons(&mut self) -> Vec<(String, Vec<u8>)> {
        std::mem::take(&mut self.pushed_icons)
    }

    pub fn focused_instance(&self) -> Option<InstanceId> {
        self.objects.focused()
    }

    pub fn connexion_of(&self, inst: InstanceId) -> Option<String> {
        self.objects
            .controller(inst)
            .map(|c| c.connexion.as_str().to_string())
    }

    /// The call id of the most recent read we issued for `prop`. Tests use this to
    /// answer a read without scraping frames.
    pub fn last_read_call_id(&self, prop: &str) -> Option<String> {
        self.last_read_by_prop.get(prop).cloned()
    }

    /// The server speaks first.
    pub fn hello(&mut self) -> Message {
        Message::Welcome {
            session_id: self.session_id.clone(),
            protocol: 1,
            ident: format!("smnld {} (nlserver)", crate::discovery::VERSION),
        }
    }

    fn row_major(&self, inst: InstanceId) -> bool {
        self.objects.controller(inst).map(|c| c.row_major).unwrap_or(false)
    }

    /// Evict pending reads that are stale (`READ_TIMEOUT`) or that make the ring
    /// too large (`MAX_PENDING_CALLS`), dropping each from both `reads` and
    /// `correlator` — `correlator` via `fail`, which releases its
    /// (already-dropped) waiter. The oldest read is always at the front of
    /// `pending_order`, since `issue_read` only ever pushes to the back and
    /// `Instant::now()` never runs backwards, so age-based eviction can stop at
    /// the first entry still within the timeout.
    /// Returns any frames the gesture state machine produces as a side effect of a
    /// read expiring — see `on_gesture_read_failed`.
    fn prune_reads(&mut self, now: Instant) -> Vec<Message> {
        let mut out = Vec::new();
        while let Some((_, issued)) = self.pending_order.front() {
            if now.saturating_duration_since(*issued) < READ_TIMEOUT {
                break;
            }
            out.extend(self.evict_oldest_read());
        }
        while self.pending_order.len() > MAX_PENDING_CALLS {
            out.extend(self.evict_oldest_read());
        }
        out
    }

    fn evict_oldest_read(&mut self) -> Vec<Message> {
        let Some((oldest, _)) = self.pending_order.pop_front() else {
            return Vec::new();
        };
        let inst = self.reads.remove(&oldest).map(|p| p.instance);
        self.correlator.fail(&oldest);
        match inst {
            Some(inst) => self.on_gesture_read_failed(&oldest, inst),
            None => Vec::new(),
        }
    }

    /// A read the gesture state machine was waiting on (`GestureState::AwaitingCamera`
    /// / `AwaitingHit`) will never resolve — either it was evicted unanswered
    /// (`READ_TIMEOUT`, or `MAX_PENDING_CALLS` pressure) or the client answered it with
    /// a `CallError` instead of a value. Either way, fall forward rather than stall
    /// navigation forever: a camera read that will never come back means resuming from
    /// the cached (last-known) camera; a hit-test read that will never come back means
    /// falling back to whatever pivot is already known (see `finalize_pivot`). Logged
    /// once per occurrence rather than silently, since a persistently silent or
    /// erroring client is otherwise invisible. A `call_id` that is not what the
    /// gesture is currently waiting on (an unrelated read, or a stray reply after the
    /// gesture already moved on) is a no-op.
    fn on_gesture_read_failed(&mut self, call_id: &str, inst: InstanceId) -> Vec<Message> {
        match &self.gesture {
            GestureState::AwaitingCamera { affine_call } if affine_call == call_id => {
                self.log.note(
                    &self.conn_id,
                    "view.affine read for gesture start never resolved; resuming from the cached camera",
                );
                self.gesture = GestureState::Active;
                Vec::new()
            }
            GestureState::AwaitingHit { lookat_call } if lookat_call == call_id => {
                self.log.note(
                    &self.conn_id,
                    "hit.lookat read never resolved; falling back to the last known pivot",
                );
                self.finalize_pivot(inst, None)
            }
            _ => Vec::new(),
        }
    }

    /// Issue a tunnelled `self:read` and remember what it was for.
    fn issue_read(&mut self, inst: InstanceId, prop: &str) -> Message {
        let now = Instant::now();
        // Pruning here can, in principle, evict the gesture's own still-pending read
        // under `MAX_PENDING_CALLS` pressure. This method returns a single `Message`
        // (it is called one read at a time from `opening_burst`/`begin_hit_test`), so
        // any fallback frames that eviction produces are swallowed rather than
        // threaded through here — a bound this rarely hit costs at most one gesture's
        // pivot indicator, never camera correctness.
        let _ = self.prune_reads(now);
        let (id, _rx) = self.correlator.issue();
        // The receiver is dropped: replies are routed through `handle` by call id,
        // not awaited, because the driver must never block on the browser.
        self.reads.insert(
            id.clone(),
            PendingRead {
                prop: prop.to_string(),
                instance: inst,
            },
        );
        self.last_read_by_prop.insert(prop.to_string(), id.clone());
        let msg = event_for(inst, read_call(&id, prop));
        self.pending_order.push_back((id, now));
        msg
    }

    /// Issue a tunnelled `self:update`. Fire-and-forget by design — the driver
    /// never awaits or correlates a reply to one — so it gets its own id
    /// sequence and never touches `correlator`, `reads`, or `pending_order`.
    ///
    /// It used to share `issue_read`'s eviction ring, which was a real bug:
    /// motion issues a `self:update` per sample at roughly 50 Hz, so about five
    /// seconds of continuous motion (256 samples) pushed the opening burst's five
    /// still-unanswered reads (`view.affine`, `view.extents`, `model.extents`,
    /// `view.target`, `view.perspective`) out of the ring before their replies
    /// arrived. A late `view.affine` reply then found nothing in `self.reads`,
    /// was dropped, and the camera was left at identity — a first-update
    /// teleport with no recovery but refocusing.
    fn issue_update(&mut self, inst: InstanceId, prop: &str, value: Value) -> Message {
        self.update_counter = self.update_counter.wrapping_add(1);
        let id = format!("u{:016x}", self.update_counter);
        event_for(inst, update_call(&id, prop, value))
    }

    /// Inbound frames are logged once, before decoding, by the binary's raw
    /// pre-decode capture (`bin/smnld.rs`'s `raw_log`) — that path also catches
    /// frames the decoder rejects, which `Session` never sees at all. Logging
    /// `Direction::Rx` here too would double every successfully-decoded frame,
    /// so `Session` logs outbound (`Direction::Tx`) frames only.
    pub fn handle(&mut self, msg: Message) -> Vec<Message> {
        let out = self.dispatch(msg);
        for m in &out {
            self.log
                .record(crate::protolog::Direction::Tx, &self.conn_id, &m.encode());
        }
        out
    }

    fn dispatch(&mut self, msg: Message) -> Vec<Message> {
        match msg {
            Message::Prefix { prefix, uri } => {
                self.prefixes.set(&prefix, &uri);
                Vec::new()
            }
            Message::Subscribe { topic } => {
                let _ = self.objects.subscribe(&topic);
                Vec::new()
            }
            Message::CallResult { call_id, result } => self.on_read_reply(&call_id, result),
            Message::CallError { call_id, .. } => {
                self.correlator.fail(&call_id);
                let inst = self.reads.remove(&call_id).map(|p| p.instance);
                match inst {
                    Some(inst) => self.on_gesture_read_failed(&call_id, inst),
                    None => Vec::new(),
                }
            }
            Message::Call {
                call_id,
                proc_uri,
                args,
            } => self.on_call(&call_id, &proc_uri, &args),
            // The client never sends these to us.
            Message::Welcome { .. } | Message::Event { .. } => Vec::new(),
        }
    }

    fn on_call(&mut self, call_id: &str, proc_uri: &str, args: &[Value]) -> Vec<Message> {
        let target = args.first().and_then(|v| v.as_str()).unwrap_or("");
        match proc_uri {
            "3dx_rpc:create" if target == "3dconnexion:3dmouse" => {
                let c = self.objects.create_connexion();
                vec![Message::CallResult {
                    call_id: call_id.into(),
                    result: json!({ "connexion": c.as_str() }),
                }]
            }
            "3dx_rpc:create" if target == "3dconnexion:3dcontroller" => {
                let conn = match args.get(1).and_then(|v| v.as_str()) {
                    Some(c) => ConnexionId::from_raw(c.to_string()),
                    None => return vec![err(call_id, proc_uri, "missing connexion")],
                };
                let opts = args.get(2).cloned().unwrap_or(Value::Null);
                let name = opts["name"].as_str().unwrap_or("unnamed").to_string();
                let row_major = opts["rowMajorOrder"].as_bool().unwrap_or(false);
                match self.objects.create_controller(&conn, &name, row_major) {
                    Ok(inst) => vec![Message::CallResult {
                        call_id: call_id.into(),
                        result: json!({ "instance": inst.get() }),
                    }],
                    Err(e) => vec![err(call_id, proc_uri, &e.to_string())],
                }
            }
            "3dx_rpc:update" => {
                let Some(inst) = ObjectStore::parse_instance_topic(target) else {
                    return vec![err(call_id, proc_uri, "not a controller")];
                };
                let body = args.get(1).cloned().unwrap_or(Value::Null);
                let mut out = vec![Message::CallResult {
                    call_id: call_id.into(),
                    result: json!({}),
                }];
                if let Some(focus) = body["focus"].as_bool() {
                    if self.objects.set_focus(inst, focus).is_ok() && focus {
                        out.extend(self.opening_burst(inst));
                    }
                }
                // Onshape also uses this same call shape to push the command
                // catalogue and its icons, unprompted. Both are captured
                // without disturbing the ack above — Onshape expects one
                // regardless of whether we recognised anything inside `body`.
                self.capture_commands_push(&body);
                self.capture_images_push(&body);
                out
            }
            "3dx_rpc:read" => {
                // Nothing the client reads from us is known to matter yet; answer
                // null rather than erroring, per the spec's rule.
                vec![Message::CallResult {
                    call_id: call_id.into(),
                    result: Value::Null,
                }]
            }
            "3dx_rpc:delete" => {
                if let Some(raw) = target.strip_prefix("3dconnexion:3dmouse/") {
                    let _ = self.objects.delete_connexion(&ConnexionId::from_raw(raw.into()));
                }
                vec![Message::CallResult {
                    call_id: call_id.into(),
                    result: json!({}),
                }]
            }
            other => vec![err(call_id, other, "unknown procedure")],
        }
    }

    /// What the real driver sends unprompted the moment a controller takes focus,
    /// followed by the reads that establish the starting camera.
    ///
    /// The Windows driver's own opening burst also sends `settings.changed` twice (values 1
    /// and 2) right after `hit.selectionOnly`. We used to replicate that unprompted, but a
    /// live-session protocol log caught Onshape's web client answering all 46 occurrences
    /// across two sessions with `CALLERROR "settings.changed unknown property"` — it does not
    /// implement that property at all. Sending it bought nothing but a rejected call on every
    /// focus event, so it is no longer part of the burst. `hit.selectionOnly` is not rejected
    /// and stays.
    fn opening_burst(&mut self, inst: InstanceId) -> Vec<Message> {
        let mut out = Vec::new();
        out.push(self.issue_update(inst, "hit.selectionOnly", json!(false)));
        for prop in [
            "view.affine",
            "view.extents",
            "model.extents",
            "view.target",
            "view.perspective",
        ] {
            out.push(self.issue_read(inst, prop));
        }
        out
    }

    fn on_read_reply(&mut self, call_id: &str, value: Value) -> Vec<Message> {
        self.correlator.resolve(call_id, value.clone());
        let Some(pending) = self.reads.remove(call_id) else {
            return Vec::new();
        };
        let inst = pending.instance;
        match pending.prop.as_str() {
            "view.affine" => {
                let rm = self.row_major(inst);
                match matrix_from_value(&value, rm) {
                    Some(m) => self.examine.set_camera(m),
                    // Reject the update, keep the last good matrix, log once —
                    // a NaN or malformed reply must not corrupt the camera.
                    None => self.log.note(
                        &self.conn_id,
                        "rejected non-finite view.affine matrix; keeping last camera",
                    ),
                }
                // If this is the fresh camera a gesture's start is waiting on (see
                // `GestureState`), the camera is now current: kick off the auto-pivot
                // hit test. A `view.affine` reply that is not this — the opening
                // burst's, or a stray after the gesture already moved on — is handled
                // above but otherwise produces nothing here.
                if let GestureState::AwaitingCamera { affine_call } = &self.gesture {
                    if affine_call == call_id {
                        return self.begin_hit_test(inst);
                    }
                }
                Vec::new()
            }
            "model.extents" | "view.extents" => {
                if let Some(d) = extents_diagonal(&value) {
                    let mut scene = self.examine.scene();
                    scene.diagonal = d;
                    if let Some(c) = extents_centre(&value) {
                        scene.pivot = c;
                    }
                    self.examine.set_scene(scene);
                }
                // The *view* box is also what orthographic zoom scales, so keep the freshest
                // copy. A fresh read is authoritative — it reflects any mouse-wheel zoom the
                // user did between gestures — so it replaces, and clears, any locally scaled
                // box left unflushed from a prior gesture.
                if pending.prop == "view.extents" {
                    if let Some(b) = extents_box(&value) {
                        self.view_extents = Some(b);
                        self.unsent_extents = false;
                    }
                }
                Vec::new()
            }
            "view.perspective" => {
                // A plain JSON bool. Anything else leaves the last known value in place
                // rather than guessing — `on_motion` treats unknown as orthographic anyway.
                if let Some(p) = value.as_bool() {
                    self.perspective = Some(p);
                }
                Vec::new()
            }
            "view.target" => {
                if let Some(p) = point_from_value(&value) {
                    let mut scene = self.examine.scene();
                    scene.pivot = p;
                    self.examine.set_scene(scene);
                }
                Vec::new()
            }
            "hit.lookat" => {
                // A miss answers `null` (`point_from_value` returns `None` for it),
                // which `finalize_pivot` falls back on — see its doc comment.
                if let GestureState::AwaitingHit { lookat_call } = &self.gesture {
                    if lookat_call == call_id {
                        return self.finalize_pivot(inst, point_from_value(&value));
                    }
                }
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Cast the auto-pivot hit test ray from the gesture's just-refreshed camera,
    /// through screen centre — "the middle of my screen" is exactly what the ray
    /// direction encodes — per `Onshape-3DxWare-Protocol.md` §3.4, and move the
    /// gesture into `AwaitingHit`.
    fn begin_hit_test(&mut self, inst: InstanceId) -> Vec<Message> {
        let cam = self.examine.camera();
        let lookfrom = cam.position();
        // Column 2 of the camera-to-world matrix is the camera's "back" axis (see the
        // doc comment on `Mat4`); the view direction is the opposite of it.
        let direction = cam.rot_mul(Vec3::new(0.0, 0.0, -1.0)).normalised();
        let aperture = self.examine.scene().diagonal * HIT_APERTURE_FRACTION;

        let mut out = vec![
            self.issue_update(inst, "hit.lookfrom", vec3_to_value(lookfrom)),
            self.issue_update(inst, "hit.direction", vec3_to_value(direction)),
            self.issue_update(inst, "hit.aperture", json!(aperture)),
            self.issue_update(inst, "hit.selectionOnly", json!(false)),
        ];
        out.push(self.issue_read(inst, "hit.lookat"));
        let lookat_call = self
            .last_read_by_prop
            .get("hit.lookat")
            .cloned()
            .unwrap_or_default();
        self.gesture = GestureState::AwaitingHit { lookat_call };
        out
    }

    /// Choose the gesture's pivot exactly once and tell Onshape about it. `hit` is the
    /// hit test's result: `Some` is used directly; `None` (a miss, a timed-out read,
    /// or a `CallError`) falls back to whatever `Examine::scene`'s pivot already
    /// holds — which, by construction of the existing `model.extents`/`view.target`
    /// reply handlers above, is already the freshest of this gesture's own
    /// `view.target` re-read or `model.extents`'s centre, in that priority (whichever
    /// replied later wins, and `view.target` is read after `model.extents` in both the
    /// opening burst and here), or the origin if neither has ever landed
    /// (`Scene::default`). Always emits the pivot indicator, per
    /// `Onshape-3DxWare-Protocol.md` §3.4, so Onshape can draw it.
    fn finalize_pivot(&mut self, inst: InstanceId, hit: Option<Vec3>) -> Vec<Message> {
        let pivot = hit.unwrap_or_else(|| self.examine.scene().pivot);
        let mut scene = self.examine.scene();
        scene.pivot = pivot;
        self.examine.set_scene(scene);
        self.gesture = GestureState::Active;
        vec![
            self.issue_update(inst, "pivot.position", vec3_to_value(pivot)),
            self.issue_update(inst, "pivot.visible", json!(true)),
        ]
    }

    /// A function key was pressed. If `v3dk` is bound under the current `active_set`,
    /// dispatches exactly one tunnelled update — `commands.activeCommand` for an ordinary
    /// command binding, or `events.keyPress` for a `key:<n>` binding (see
    /// [`parse_binding_value`]). An unbound slot produces nothing — guessing at an
    /// unassigned key would be worse than doing nothing — and so does a press with no
    /// focused controller to address it to.
    pub fn press(&mut self, v3dk: &str, bindings: &Bindings) -> Vec<Message> {
        let Some(raw) = bindings.get(self.active_set(), v3dk) else {
            return Vec::new();
        };
        let value = parse_binding_value(raw);
        let Some(inst) = self.objects.focused() else {
            return Vec::new();
        };
        let msg = match value {
            BindingValue::Command(id) => self.issue_update(inst, "commands.activeCommand", json!(id)),
            BindingValue::Key(code) => self.issue_update(inst, "events.keyPress", json!(code)),
        };
        self.log
            .record(crate::protolog::Direction::Tx, &self.conn_id, &msg.encode());
        vec![msg]
    }

    /// A function key was released. Only a `key:<n>` binding has anything to do here:
    /// dispatches `events.keyRelease` carrying the same code `press` sent for
    /// `events.keyPress`. A command binding (`commands.activeCommand`) has no release
    /// counterpart in the property vocabulary (`Onshape-3DxWare-Protocol.md` §3.4) and
    /// produces nothing here, same as an unbound slot or no focused controller.
    pub fn release(&mut self, v3dk: &str, bindings: &Bindings) -> Vec<Message> {
        let Some(raw) = bindings.get(self.active_set(), v3dk) else {
            return Vec::new();
        };
        let BindingValue::Key(code) = parse_binding_value(raw) else {
            return Vec::new();
        };
        let Some(inst) = self.objects.focused() else {
            return Vec::new();
        };
        let msg = self.issue_update(inst, "events.keyRelease", json!(code));
        self.log
            .record(crate::protolog::Direction::Tx, &self.conn_id, &msg.encode());
        vec![msg]
    }

    /// Onshape pushes its command catalogue as `{"commands": {"activeSet": ...,
    /// "tree": ...}}` on an ordinary `3dx_rpc:update`. `activeSet` can also
    /// arrive alone, as a bare mode change with no tree — that updates
    /// `active_set` without disturbing whatever tree is still waiting in
    /// `pushed_catalogue` for `take_pushed_catalogue` to drain.
    fn capture_commands_push(&mut self, body: &Value) {
        let Some(commands) = body.get("commands") else {
            return;
        };
        if let Some(set) = commands.get("activeSet").and_then(|v| v.as_str()) {
            self.active_set = set.to_string();
        }
        if let Some(tree) = commands.get("tree") {
            self.pushed_catalogue = Some((self.active_set.clone(), tree.clone()));
        }
    }

    /// Onshape pushes icons in batches as `{"images": [{"id", "data": "<base64
    /// SVG>", ...}, ...]}`. An entry missing `id`/`data`, or whose `data`
    /// fails to decode, is skipped rather than rejecting the whole batch —
    /// icons are external, untrusted input and must never be able to panic
    /// the session.
    fn capture_images_push(&mut self, body: &Value) {
        let Some(images) = body.get("images").and_then(|v| v.as_array()) else {
            return;
        };
        for img in images {
            let id = img.get("id").and_then(|v| v.as_str());
            let data = img.get("data").and_then(|v| v.as_str());
            if let (Some(id), Some(data)) = (id, data) {
                if let Some(bytes) = decode_base64(data) {
                    self.pushed_icons.push((id.to_string(), bytes));
                }
            }
        }
    }

    /// Feed one device event in. Returns the frames to publish.
    pub fn on_motion(&mut self, ev: DeviceEvent, now: Instant) -> Vec<Message> {
        let Some(inst) = self.objects.focused() else {
            return Vec::new();
        };

        let axes = match ev {
            // Object-centric convention: the model tracks the puck ("push right, the part
            // goes right"). See `Axes::to_view_convention` for the per-axis sign rationale
            // (all but yaw are flipped).
            DeviceEvent::Motion { x, y, z, rx, ry, rz } => {
                self.shaper.shape(x, y, z, rx, ry, rz).to_view_convention()
            }
            DeviceEvent::Disconnected => {
                // Never leave the client believing motion is still in progress.
                return self.end_burst(inst, now);
            }
            _ => return Vec::new(),
        };

        if axes.is_zero() {
            // Puck recentred: the device sends one all-zero report, then goes silent. Drop the
            // held velocity so `advance` integrates nothing further; the idle `tick` closes the
            // burst once the silence passes `IDLE_TIMEOUT`.
            self.held = Axes::default();
            return Vec::new();
        }

        if !self.moving {
            // Gesture start. `motion=true` goes out immediately, but the camera we
            // would otherwise integrate onto is whatever `view.affine` last told us —
            // possibly the one cached at focus, long since made stale by the user
            // panning/zooming/orbiting with the mouse in between (see
            // `GestureState`). Re-read it now, and discard this sample rather than
            // integrate it onto the stale matrix: folding this sliver of motion into
            // it and emitting would be the visible teleport back to wherever focus
            // was taken. The reply typically lands within a frame or two, so losing
            // one sample's motion while it is in flight is imperceptible by
            // comparison. `view.target` is read too, purely as the pivot fallback
            // `finalize_pivot` uses if the hit test that follows the camera reply
            // misses — see `begin_hit_test`.
            self.moving = true;
            self.last_motion = Some(now);
            self.held = axes;
            // Seed the advance clock now, so the first integration after the handshake spans
            // one timer tick's worth of time, never the whole handshake round-trip.
            self.last_advance = Some(now);
            let mut out = vec![self.issue_update(inst, "motion", json!(true))];
            out.push(self.issue_read(inst, "view.affine"));
            let affine_call = self
                .last_read_by_prop
                .get("view.affine")
                .cloned()
                .unwrap_or_default();
            out.push(self.issue_read(inst, "view.target"));
            self.gesture = GestureState::AwaitingCamera { affine_call };
            for msg in &out {
                self.log
                    .record(crate::protolog::Direction::Tx, &self.conn_id, &msg.encode());
            }
            return out;
        }

        // Mid-handshake or active, a device sample now only refreshes the held velocity and
        // keeps the idle clock alive. Integration and emission run on the steady `advance`
        // timer, not per sample — that decoupling is the fix for the roughness: the puck
        // deflection is a velocity, held between the device's ~62 Hz reports, and `advance`
        // re-integrates it every timer tick so the camera moves smoothly at the display's
        // rate. `advance` ignores the held velocity until the gesture reaches `Active`, so a
        // sample arriving mid-handshake is captured but not acted on yet.
        self.held = axes;
        self.last_motion = Some(now);
        Vec::new()
    }

    /// Integrate the held device velocity over real elapsed time and emit one frame.
    ///
    /// Driven by a steady high-rate timer (see the daemon's motion ticker), *not* by device
    /// samples: the puck's deflection is a velocity held between the device's ~62 Hz reports,
    /// so re-integrating it every tick produces fresh, evenly-spaced poses at the display's
    /// rate — the continuous motion a per-sample emit could never give. Returns the frames to
    /// publish, empty when idle, mid gesture-start handshake, or when the puck is centred.
    pub fn advance(&mut self, now: Instant) -> Vec<Message> {
        // Not integrating right now: keep the clock current so a later tick doesn't bank a
        // huge dt across the idle stretch and lurch.
        if !self.moving || !matches!(self.gesture, GestureState::Active) || self.held.is_zero() {
            self.last_advance = Some(now);
            return Vec::new();
        }
        let Some(inst) = self.objects.focused() else {
            return Vec::new();
        };

        // Clamped at `MAX_INTEGRATION_DT`: a gap beyond a few ticks is a scheduling artefact,
        // not real motion, so cap it rather than integrate a lurch (see that constant).
        let dt = self
            .last_advance
            .map(|t| now.saturating_duration_since(t).as_secs_f64())
            .unwrap_or(0.0)
            .min(MAX_INTEGRATION_DT);
        self.last_advance = Some(now);
        if dt <= 0.0 {
            return Vec::new();
        }

        // Zoom split: in an orthographic view a camera dolly is invisible (parallel projection
        // ignores distance), so the zoom axis (device Y) resizes the framed box instead; keep
        // it out of the camera step there. In perspective, dollying is the zoom, so leave it.
        let orthographic = !self.perspective.unwrap_or(false);

        // View-relative speed scaling — translation tracks what is on screen, not the whole
        // model, so pan feels the same at every zoom level. Orthographic: the framed box size
        // (which zoom itself shrinks). If that read has not landed yet we skip integrating
        // rather than fall back to the whole-model size — that fallback was a huge first step,
        // the "teleport on first move". Perspective: distance to the pivot.
        let motion_scale = if orthographic {
            match self.view_extents.map(|b| box_diagonal(&b)).filter(|d| *d > MIN_MOTION_SCALE) {
                Some(d) => d,
                None => return Vec::new(),
            }
        } else {
            self.examine
                .camera()
                .position()
                .sub(self.examine.scene().pivot)
                .length()
                .max(MIN_MOTION_SCALE)
        };
        let mut scene = self.examine.scene();
        scene.diagonal = motion_scale;
        self.examine.set_scene(scene);

        let mut cam_axes = self.held;
        let zoom = if orthographic { self.held.ty } else { 0.0 };
        if orthographic {
            cam_axes.ty = 0.0;
        }

        // Both integrators run; either one moving is real motion — so a pure-zoom gesture
        // still emits even though the camera matrix never changed.
        let camera_moved = self.examine.step(cam_axes, dt).is_some();
        let zoomed = zoom != 0.0 && self.apply_ortho_zoom(zoom, dt);
        if !camera_moved && !zoomed {
            return Vec::new();
        }
        if camera_moved {
            self.unsent_motion = true;
        }
        if zoomed {
            self.unsent_extents = true;
        }

        let out = self.emit_frame(inst, now);
        for msg in &out {
            self.log
                .record(crate::protolog::Direction::Tx, &self.conn_id, &msg.encode());
        }
        out
    }

    /// Put one frame of accumulated navigation on the wire, bracketed by `transaction`, and
    /// record that it has been sent. Carries whichever of `view.affine` (camera moved) and
    /// `view.extents` (orthographic zoom) is pending, so a pan, a zoom, or both together each
    /// send exactly what changed. Shared by `on_motion`'s throttled path and `end_burst`'s
    /// final flush so both send frames of the identical shape.
    ///
    /// `transaction` brackets a single frame's updates, not the whole gesture — see the
    /// module note on `end_burst`. Every emitted frame gets its own open/property/close
    /// triplet so Onshape's `setTransaction` buffers and applies one frame at a time instead
    /// of the whole gesture snapping in at release. Returns empty (emitting nothing, not even
    /// an empty transaction) when nothing is pending, so a stray call cannot open a bracket
    /// with no content.
    fn emit_frame(&mut self, inst: InstanceId, now: Instant) -> Vec<Message> {
        if !self.unsent_motion && !self.unsent_extents {
            return Vec::new();
        }
        self.last_emit = Some(now);
        let mut out = vec![self.issue_update(inst, "transaction", json!(1))];
        if self.unsent_motion {
            let rm = self.row_major(inst);
            let m = self.examine.camera();
            out.push(self.issue_update(inst, "view.affine", matrix_to_value(&m, rm)));
            self.unsent_motion = false;
        }
        if self.unsent_extents {
            if let Some(b) = self.view_extents {
                out.push(self.issue_update(inst, "view.extents", box_to_value(&b)));
            }
            self.unsent_extents = false;
        }
        out.push(self.issue_update(inst, "transaction", json!(0)));
        out
    }

    /// Scale the view-extents box about its centre for one orthographic zoom sample.
    ///
    /// `zoom` is the view-convention Y axis: positive is the puck pushed toward the screen,
    /// which zooms in by shrinking the framed box. Exponential in the input so each tick
    /// multiplies the frame size — zoom feels the same at every scale and can never invert
    /// the box the way a linear step could. Returns whether the box actually changed: `false`
    /// when no box is known yet (the `view.extents` read hasn't landed) or the sample rounds
    /// to no scaling, so the caller knows not to mark a frame pending.
    fn apply_ortho_zoom(&mut self, zoom: f64, dt: f64) -> bool {
        let Some(b) = self.view_extents else {
            return false;
        };
        // Sign chosen to match the hardware: the direction was confirmed backwards with the
        // opposite sign and corrected here (verified on the device, 2026-08-26).
        let factor = (ZOOM_RATE * zoom * dt).exp();
        if !factor.is_finite() || factor <= 0.0 || (factor - 1.0).abs() < 1e-9 {
            return false;
        }
        let scaled = scale_box_about_centre(&b, factor);
        if scaled.iter().all(|v| v.is_finite()) {
            self.view_extents = Some(scaled);
            true
        } else {
            false
        }
    }

    /// Close a motion burst once the axes have been at rest long enough, and
    /// evict any `self:read` that has gone unanswered past `READ_TIMEOUT`.
    pub fn tick(&mut self, now: Instant) -> Vec<Message> {
        let mut out = self.prune_reads(now);
        if !self.moving {
            return out;
        }
        let idle = self
            .last_motion
            .map(|t| now.saturating_duration_since(t))
            .unwrap_or(Duration::ZERO);
        if idle < IDLE_TIMEOUT {
            return out;
        }
        match self.objects.focused() {
            Some(inst) => {
                out.extend(self.end_burst(inst, now));
                out
            }
            None => {
                self.moving = false;
                out
            }
        }
    }

    fn end_burst(&mut self, inst: InstanceId, now: Instant) -> Vec<Message> {
        if !self.moving {
            return Vec::new();
        }
        self.moving = false;
        self.last_motion = None;
        let mut out = Vec::new();
        // CRITICAL: the throttle in `on_motion` coalesces `view.affine` emits, so a
        // gesture can end with motion already integrated into the camera but never
        // put on the wire (the last sample landed inside `min_emit_interval` of the
        // previous emit). Flush it now, before `motion=false` — otherwise the tail
        // of every gesture that happens to end mid-coalesce is silently dropped, and
        // the camera lands short of where the user actually released it.
        if self.unsent_motion || self.unsent_extents {
            out.extend(self.emit_frame(inst, now));
        }
        self.last_emit = None;
        // Hide the pivot indicator now that the gesture — and whatever pivot it
        // chose, if it got that far — is over. Sent unconditionally, even if the
        // handshake never resolved and `pivot.visible=true` was never actually sent
        // (see `GestureState`): idempotent on the client, and far simpler than
        // tracking whether the pivot was ever shown.
        out.push(self.issue_update(inst, "pivot.visible", json!(false)));
        self.gesture = GestureState::Idle;
        // No closing `transaction` here beyond whatever `emit_frame` just
        // closed: transaction brackets one frame at a time (see `on_motion`) and
        // every frame already closed its own before this ever runs, so emitting
        // another would be an unmatched close. `motion` alone remains gesture-level.
        out.push(self.issue_update(inst, "motion", json!(false)));
        for msg in &out {
            self.log
                .record(crate::protolog::Direction::Tx, &self.conn_id, &msg.encode());
        }
        out
    }
}

fn err(call_id: &str, proc_uri: &str, desc: &str) -> Message {
    Message::CallError {
        call_id: call_id.into(),
        error_uri: format!("{proc_uri}#generic"),
        desc: desc.into(),
    }
}

/// Extents arrive as `[minx,miny,minz,maxx,maxy,maxz]`.
fn extents_diagonal(v: &Value) -> Option<f64> {
    let a = v.as_array()?;
    if a.len() < 6 {
        return None;
    }
    let n: Vec<f64> = a.iter().take(6).filter_map(|x| x.as_f64()).collect();
    if n.len() < 6 || !n.iter().all(|f| f.is_finite()) {
        return None;
    }
    let d = ((n[3] - n[0]).powi(2) + (n[4] - n[1]).powi(2) + (n[5] - n[2]).powi(2)).sqrt();
    if d > 0.0 {
        Some(d)
    } else {
        None
    }
}

fn extents_centre(v: &Value) -> Option<Vec3> {
    let a = v.as_array()?;
    let n: Vec<f64> = a.iter().take(6).filter_map(|x| x.as_f64()).collect();
    if n.len() < 6 {
        return None;
    }
    Some(Vec3::new(
        (n[0] + n[3]) / 2.0,
        (n[1] + n[4]) / 2.0,
        (n[2] + n[5]) / 2.0,
    ))
}

/// The extents box as `[minx,miny,minz, maxx,maxy,maxz]`, or `None` if the value is not six
/// finite numbers. Same `[min…, max…]` layout `extents_diagonal`/`extents_centre` assume — the
/// difference is that this keeps the box itself, which orthographic zoom scales and re-emits.
fn extents_box(v: &Value) -> Option<[f64; 6]> {
    let a = v.as_array()?;
    if a.len() < 6 {
        return None;
    }
    let mut out = [0.0f64; 6];
    for (slot, x) in out.iter_mut().zip(a.iter()) {
        let f = x.as_f64()?;
        if !f.is_finite() {
            return None;
        }
        *slot = f;
    }
    Some(out)
}

/// Serialise an extents box back to the six-element array Onshape expects for `view.extents`.
fn box_to_value(b: &[f64; 6]) -> Value {
    json!(b.to_vec())
}

/// Space diagonal of an extents box `[min…, max…]` — the characteristic size of what the
/// view currently frames, used to scale translation speed to the zoom level.
fn box_diagonal(b: &[f64; 6]) -> f64 {
    ((b[3] - b[0]).powi(2) + (b[4] - b[1]).powi(2) + (b[5] - b[2]).powi(2)).sqrt()
}

/// Scale an extents box about its own centre by `factor` (<1 shrinks — zoom in). The centre
/// is held fixed so zoom neither pans nor lets the box cross itself; each of the three axes
/// is scaled independently, preserving a non-cubic box's aspect.
fn scale_box_about_centre(b: &[f64; 6], factor: f64) -> [f64; 6] {
    let mut out = *b;
    for i in 0..3 {
        let (lo, hi) = (b[i], b[i + 3]);
        let centre = (lo + hi) * 0.5;
        let half = (hi - lo) * 0.5 * factor;
        out[i] = centre - half;
        out[i + 3] = centre + half;
    }
    out
}

/// A small hand-written RFC 4648 base64 decoder, so `nlserver` does not need
/// to take on a whole crate just to unwrap the icons Onshape pushes. Returns
/// `None` on any malformed input (bad alphabet, or a final group that is not
/// a multiple of four characters) rather than panicking — icon data is
/// external, untrusted input.
fn decode_base64(s: &str) -> Option<Vec<u8>> {
    fn sextet(b: u8) -> Option<u8> {
        match b {
            b'A'..=b'Z' => Some(b - b'A'),
            b'a'..=b'z' => Some(b - b'a' + 26),
            b'0'..=b'9' => Some(b - b'0' + 52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }

    let bytes: Vec<u8> = s.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.is_empty() || bytes.len() % 4 != 0 {
        return None;
    }

    let mut out = Vec::with_capacity(bytes.len() / 4 * 3);
    for group in bytes.chunks_exact(4) {
        let pad = group.iter().filter(|&&b| b == b'=').count();
        let mut sextets = [0u8; 4];
        for (i, &b) in group.iter().enumerate() {
            sextets[i] = if b == b'=' { 0 } else { sextet(b)? };
        }
        out.push((sextets[0] << 2) | (sextets[1] >> 4));
        if pad < 2 {
            out.push((sextets[1] << 4) | (sextets[2] >> 2));
        }
        if pad < 1 {
            out.push((sextets[2] << 6) | sextets[3]);
        }
    }
    Some(out)
}

fn point_from_value(v: &Value) -> Option<Vec3> {
    let a = v.as_array()?;
    if a.len() < 3 {
        return None;
    }
    let n: Vec<f64> = a.iter().take(3).filter_map(|x| x.as_f64()).collect();
    if n.len() < 3 || !n.iter().all(|f| f.is_finite()) {
        return None;
    }
    Some(Vec3::new(n[0], n[1], n[2]))
}

/// Serialise a point or direction as the plain 3-element array the `hit.*` and
/// `pivot.position` properties carry (`Onshape-3DxWare-Protocol.md` §3.4). Unlike
/// `matrix_to_value`, `rowMajorOrder` has no bearing on a 3-vector, so there is no
/// convention flag here.
fn vec3_to_value(v: Vec3) -> Value {
    json!([v.x, v.y, v.z])
}

#[cfg(test)]
mod binding_value_tests {
    use super::*;

    #[test]
    fn a_plain_command_id_parses_as_command() {
        assert_eq!(parse_binding_value("extrude"), BindingValue::Command("extrude".to_string()));
    }

    #[test]
    fn a_key_prefixed_integer_parses_as_key() {
        assert_eq!(parse_binding_value("key:31"), BindingValue::Key(31));
    }

    #[test]
    fn a_bare_key_prefix_with_no_number_is_a_literal_command_id() {
        // A command could legitimately be named "key:" — treat it as one rather than erroring.
        assert_eq!(parse_binding_value("key:"), BindingValue::Command("key:".to_string()));
    }

    #[test]
    fn a_key_prefix_with_a_non_numeric_suffix_is_a_literal_command_id() {
        assert_eq!(parse_binding_value("key:abc"), BindingValue::Command("key:abc".to_string()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shaping::{DriverState, ShapingSettings};
    use serde_json::json;

    fn sess() -> Session {
        Session::new("c1".into(), ProtoLog::disabled())
    }

    /// Answer the `view.extents` read `open_to_focus` issued, so `advance`'s view-relative
    /// scaling has a box to use. Without it `advance` skips integrating (the teleport guard),
    /// so any test that drives motion in an orthographic view needs this first.
    fn provide_view_extents(s: &mut Session) {
        let c = s
            .last_read_call_id("view.extents")
            .expect("view.extents read issued at focus");
        s.handle(Message::CallResult {
            call_id: c,
            result: json!([-10.0, -10.0, -10.0, 10.0, 10.0, 10.0]),
        });
    }

    /// Drive `advance` for `n` ticks `step` apart starting at `from`, returning the last
    /// tick's emitted frames. The high-rate integrator a real gesture rides on.
    fn advance_for(s: &mut Session, from: Instant, step: Duration, n: u64) -> Vec<Message> {
        let mut last = Vec::new();
        for i in 1..=n {
            last = s.advance(from + step * (i as u32));
        }
        last
    }

    fn call(id: &str, proc_uri: &str, args: Vec<Value>) -> Message {
        Message::Call {
            call_id: id.into(),
            proc_uri: proc_uri.into(),
            args,
        }
    }

    /// Drive a session to a focused controller, returning its instance.
    fn open_to_focus(s: &mut Session) -> InstanceId {
        s.handle(Message::Prefix {
            prefix: "3dx_rpc".into(),
            uri: "wss://127.51.68.120/3dconnexion#".into(),
        });
        let out = s.handle(call("c1", "3dx_rpc:create", vec![json!("3dconnexion:3dmouse"), json!("1.0")]));
        let conn = match &out[0] {
            Message::CallResult { result, .. } => result["connexion"].as_str().unwrap().to_string(),
            other => panic!("{other:?}"),
        };
        let out = s.handle(call(
            "c2",
            "3dx_rpc:create",
            vec![
                json!("3dconnexion:3dcontroller"),
                json!(conn),
                json!({"version": 1.0, "name": "probe", "rowMajorOrder": false}),
            ],
        ));
        let inst = match &out[0] {
            Message::CallResult { result, .. } => {
                InstanceId::from_raw(result["instance"].as_u64().unwrap() as u32)
            }
            other => panic!("{other:?}"),
        };
        s.handle(Message::Subscribe { topic: inst.topic() });
        s.handle(call(
            "c3",
            "3dx_rpc:update",
            vec![json!(inst.topic()), json!({"focus": true})],
        ));
        inst
    }

    #[test]
    fn the_server_speaks_first_with_a_welcome() {
        let mut s = sess();
        match s.hello() {
            Message::Welcome { protocol, session_id, .. } => {
                assert_eq!(protocol, 1);
                assert!(!session_id.is_empty());
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn create_3dmouse_returns_a_string_connexion() {
        let mut s = sess();
        let out = s.handle(call("c1", "3dx_rpc:create", vec![json!("3dconnexion:3dmouse"), json!("1.0")]));
        match &out[0] {
            Message::CallResult { call_id, result } => {
                assert_eq!(call_id, "c1");
                assert!(result["connexion"].is_string(), "must be quoted: {result}");
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn create_3dcontroller_returns_an_integer_instance() {
        let mut s = sess();
        let inst = open_to_focus(&mut s);
        assert!(inst.get() > 0);
        assert!(inst.to_value().is_u64(), "instance must not be quoted");
    }

    #[test]
    fn focus_triggers_the_drivers_unprompted_opening_burst() {
        let mut s = sess();
        s.handle(Message::Prefix { prefix: "3dx_rpc".into(), uri: "x#".into() });
        let out = s.handle(call("c1", "3dx_rpc:create", vec![json!("3dconnexion:3dmouse"), json!("1.0")]));
        let conn = match &out[0] {
            Message::CallResult { result, .. } => result["connexion"].as_str().unwrap().to_string(),
            other => panic!("{other:?}"),
        };
        let out = s.handle(call("c2", "3dx_rpc:create", vec![
            json!("3dconnexion:3dcontroller"), json!(conn),
            json!({"version": 1.0, "name": "p", "rowMajorOrder": false})]));
        let inst = match &out[0] {
            Message::CallResult { result, .. } =>
                InstanceId::from_raw(result["instance"].as_u64().unwrap() as u32),
            other => panic!("{other:?}"),
        };
        let out = s.handle(call("c3", "3dx_rpc:update",
            vec![json!(inst.topic()), json!({"focus": true})]));

        // First an ack, then the burst the real driver sends unprompted.
        assert!(matches!(out[0], Message::CallResult { .. }));
        let props: Vec<String> = out[1..]
            .iter()
            .filter_map(|m| match m {
                Message::Event { payload, .. } => Some(payload[4].as_str().unwrap().to_string()),
                _ => None,
            })
            .collect();
        assert!(props.contains(&"hit.selectionOnly".to_string()), "{props:?}");
        assert!(
            !props.contains(&"settings.changed".to_string()),
            "settings.changed is unknown to Onshape's client (CALLERROR on every occurrence \
             in live logs) and must not be sent: {props:?}"
        );
        assert!(props.contains(&"view.affine".to_string()), "camera never read: {props:?}");
        assert!(props.contains(&"model.extents".to_string()), "extents never read: {props:?}");
    }

    #[test]
    fn every_tunnelled_call_has_an_empty_string_at_index_three() {
        let mut s = sess();
        open_to_focus(&mut s);
        let msgs = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            Instant::now(),
        );
        let mut checked = 0;
        for m in &msgs {
            if let Message::Event { payload, .. } = m {
                assert_eq!(payload[3], json!(""), "index 3 must be empty: {payload}");
                checked += 1;
            }
        }
        assert!(checked > 0, "no tunnelled calls were produced");
    }

    /// Extract the tunnelled property name (`payload[4]`) and, for a
    /// `self:update`, its value (`payload[5]`) from every `Message::Event` in
    /// `msgs`, in order. Used to assert exact frame sequences, not just set
    /// membership — the whole point of the transaction fix is ordering.
    fn props_and_values(msgs: &[Message]) -> Vec<(String, Value)> {
        msgs.iter()
            .filter_map(|m| match m {
                Message::Event { payload, .. } => {
                    Some((payload[4].as_str().unwrap().to_string(), payload[5].clone()))
                }
                _ => None,
            })
            .collect()
    }

    /// Drive a gesture already at `AwaitingCamera` (i.e. the first `on_motion` of a
    /// burst has just been called) through to `Active`: answer the fresh `view.affine`
    /// read with `cam`, which — per the teleport fix — is what triggers the
    /// auto-pivot hit test, then answer that `hit.lookat` read with `hit` (`Some` for
    /// a hit, `None` for a miss/null). The gesture-start `view.target` read is left
    /// unanswered on purpose: it gates nothing in the state machine (see
    /// `GestureState`), so tests that do not care about it can ignore it.
    fn complete_gesture_start(s: &mut Session, cam: Mat4, hit: Option<Vec3>) {
        let affine_call = s
            .last_read_call_id("view.affine")
            .expect("no gesture-start view.affine read issued");
        s.handle(Message::CallResult {
            call_id: affine_call,
            result: matrix_to_value(&cam, false),
        });
        let hit_call = s
            .last_read_call_id("hit.lookat")
            .expect("view.affine reply must have kicked off the hit test");
        let hit_value = match hit {
            Some(p) => json!([p.x, p.y, p.z]),
            None => Value::Null,
        };
        s.handle(Message::CallResult { call_id: hit_call, result: hit_value });
    }

    /// Regression for the "builds up motion and snaps on release" bug:
    /// `transaction` must bracket each frame's own `view.affine`, not the
    /// whole gesture. Gesture start itself now re-reads the camera before
    /// integrating anything (the teleport fix, see `GestureState`), so the
    /// very first sample only announces `motion` and issues that read/the
    /// hit-test's `view.target` prerequisite — no `view.affine` update goes
    /// out yet. Once the handshake completes, the next sample must yield
    /// exactly `transaction`=1, `view.affine`, `transaction`=0; a second
    /// sample after that must yield the same shape and must not re-announce
    /// `motion`.
    #[test]
    fn transaction_brackets_each_frame_not_the_whole_gesture() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        let opening = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t0,
        );
        let opening_seq = props_and_values(&opening);
        let opening_names: Vec<&str> = opening_seq.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            opening_names,
            vec!["motion", "view.affine", "view.target"],
            "gesture start must announce motion and re-read the camera before \
             emitting anything derived from it — the teleport fix: {opening_seq:?}"
        );
        assert_eq!(opening_seq[0].1, json!(true), "motion must open true: {opening_seq:?}");

        complete_gesture_start(&mut s, Mat4::identity(), None);
        provide_view_extents(&mut s);

        // Emission now rides the advance timer, not device samples. Each advance tick that
        // moves the camera is one open/property/close frame — never a bare motion re-announce.
        let first = s.advance(t0 + Duration::from_millis(8));
        let seq = props_and_values(&first);
        let names: Vec<&str> = seq.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            vec!["transaction", "view.affine", "transaction"],
            "an advance tick must be one open/property/close frame, motion already \
             announced at gesture start: {seq:?}"
        );
        assert_eq!(seq[0].1, json!(1), "transaction must open with 1: {seq:?}");
        assert_eq!(seq[2].1, json!(0), "transaction must close with 0: {seq:?}");

        // A second tick mid-burst must not re-announce motion, but must still get its own
        // complete transaction.
        let second = s.advance(t0 + Duration::from_millis(16));
        let names2: Vec<String> =
            props_and_values(&second).into_iter().map(|(n, _)| n).collect();
        assert_eq!(
            names2,
            vec!["transaction", "view.affine", "transaction"],
            "mid-gesture tick must not re-send motion: {second:?}"
        );
    }

    /// Every frame that produces a camera update must open and close its own
    /// transaction: across a burst of N samples there must be exactly N opens
    /// and N closes, never a gesture-spanning single pair. Counted after the
    /// gesture-start handshake (see `complete_gesture_start`) so the N samples
    /// here are all genuinely integrated/emitted ones.
    #[test]
    fn each_advance_tick_is_one_balanced_transaction() {
        let mut s = sess();
        open_to_focus(&mut s);
        provide_view_extents(&mut s);
        let t0 = Instant::now();
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
        complete_gesture_start(&mut s, Mat4::identity(), None);

        // Each advance tick with the held velocity is exactly one open/close pair — never a
        // gesture-spanning transaction, so Onshape applies one frame at a time.
        let n = 10u64;
        let mut opens = 0;
        let mut closes = 0;
        for i in 1..=n {
            let out = s.advance(t0 + Duration::from_millis(i * 8));
            for (name, value) in props_and_values(&out) {
                if name == "transaction" {
                    if value == json!(1) {
                        opens += 1;
                    } else if value == json!(0) {
                        closes += 1;
                    }
                }
            }
        }
        assert_eq!(opens, n, "expected one transaction open per advance tick");
        assert_eq!(closes, n, "expected one transaction close per advance tick");
    }

    #[test]
    fn an_idle_period_closes_the_burst_exactly_once() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);

        assert!(s.tick(t0 + Duration::from_millis(50)).is_empty(), "closed too early");

        // The idle close is pivot+motion only now: transaction already closed with
        // every sample (see `transaction_brackets_each_frame_not_the_whole_gesture`),
        // so an unmatched transaction=0 here would be a regression to the old
        // gesture-spanning bracket. `pivot.visible=false` closes out the auto-pivot
        // indicator regardless of how far the handshake got (see `end_burst`) — this
        // gesture never left `AwaitingCamera`.
        let closing = s.tick(t0 + IDLE_TIMEOUT + Duration::from_millis(1));
        let seq = props_and_values(&closing);
        assert_eq!(
            seq,
            vec![
                ("pivot.visible".to_string(), json!(false)),
                ("motion".to_string(), json!(false)),
            ],
            "idle close must be exactly pivot.visible=false then motion=false, no \
             transaction: {seq:?}"
        );

        assert!(
            s.tick(t0 + IDLE_TIMEOUT + Duration::from_secs(5)).is_empty(),
            "burst closed twice"
        );
    }

    /// The 20x-throughput fix's core promise: every sample moves the camera —
    /// `Examine::step` is cumulative and `on_motion` calls it unconditionally — but
    /// `view.affine` only goes out at most once per `min_emit_interval`, so ten
    /// samples 1 ms apart (far faster than the default 8 ms interval) must still
    /// move the camera by the full ten-sample amount while emitting only a couple
    /// of frames, not ten.
    #[test]
    fn advance_travel_is_proportional_to_elapsed_time_not_tick_count() {
        // Pure local-X translation integrates additively, so the total distance depends only
        // on elapsed time — not on how many advance ticks it was split into. This is what lets
        // the emit rate change without changing the feel (or the camera's landing spot).
        let run = |ticks: u64, step_ms: u64| {
            let mut s = sess();
            open_to_focus(&mut s);
            provide_view_extents(&mut s);
            let t0 = Instant::now();
            s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
            complete_gesture_start(&mut s, Mat4::identity(), None);
            for i in 1..=ticks {
                s.advance(t0 + Duration::from_millis(i * step_ms));
            }
            s.examine().camera().position().length()
        };
        let fine = run(40, 2); // 40 ticks × 2ms
        let coarse = run(4, 20); // 4 ticks × 20ms — same 80ms total
        assert!(fine > 0.0, "sanity: the gesture must move the camera");
        assert!(
            (fine - coarse).abs() < fine * 0.05,
            "same elapsed time must travel the same distance regardless of tick count: \
             fine {fine}, coarse {coarse}"
        );
    }

    /// `MAX_INTEGRATION_DT` regression, from a precise measurement of real Onshape
    /// sessions: catalogue/icon persistence sharing the motion task's async runner
    /// (`bin/smnld.rs`) produced `dt` gaps up to 221.7 ms between samples that are normally
    /// ~16 ms apart. A sample arriving 500 ms after the previous one — comfortably past
    /// anything measured, to exercise the clamp with margin — must integrate exactly as a
    /// 50 ms gap would, never the real 500 ms: the user did not move the puck 10x farther
    /// during a scheduler stall, so integrating as though they had is the bug this fixes.
    #[test]
    fn a_large_gap_integrates_as_max_integration_dt_not_the_real_elapsed_time() {
        let sample = || DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 };

        let mut stalled = sess();
        open_to_focus(&mut stalled);
        provide_view_extents(&mut stalled);
        let t0 = Instant::now();
        stalled.on_motion(sample(), t0); // gesture start; also seeds the advance clock at t0
        complete_gesture_start(&mut stalled, Mat4::identity(), None);
        let before = stalled.examine().camera();
        // The stall: the advance timer's next tick lands 500 ms later, not the usual ~8 ms.
        stalled.advance(t0 + Duration::from_millis(500));
        let after_stall = stalled.examine().camera();

        let mut clamped_reference = sess();
        open_to_focus(&mut clamped_reference);
        provide_view_extents(&mut clamped_reference);
        let t1 = Instant::now();
        clamped_reference.on_motion(sample(), t1);
        complete_gesture_start(&mut clamped_reference, Mat4::identity(), None);
        clamped_reference.advance(t1 + Duration::from_millis(50));
        let reference = clamped_reference.examine().camera();

        assert_ne!(
            after_stall, before,
            "the post-stall tick must still integrate something, not be dropped entirely"
        );
        assert_eq!(
            after_stall, reference,
            "a 500ms gap must integrate exactly as a 50ms one would (MAX_INTEGRATION_DT), \
             never the real 500ms elapsed — a 10x-larger step is exactly a stutter lurch"
        );
    }

    /// CRITICAL regression: a gesture that goes idle between two throttled emits must
    /// not drop its own tail. The last sample below lands inside `min_emit_interval`
    /// of the previous emit, so `on_motion` withholds its `view.affine` — but the
    /// camera has still moved, so the idle close must flush that final position
    /// before `motion=false`, not just send `motion=false` on its own.
    #[test]
    fn an_idle_gesture_closes_with_pivot_hidden_and_motion_false() {
        let mut s = sess();
        open_to_focus(&mut s);
        provide_view_extents(&mut s);
        let t0 = Instant::now();

        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
        complete_gesture_start(&mut s, Mat4::identity(), None);
        // The advance timer emits the motion as it happens, clearing the unsent flags.
        let moved = s.advance(t0 + Duration::from_millis(8));
        assert!(
            props_and_values(&moved).iter().any(|(n, _)| n == "view.affine"),
            "advance must have emitted the motion: {moved:?}"
        );

        // Idle out: with nothing unsent, the close is just the gesture teardown.
        let closing =
            s.tick(t0 + Duration::from_millis(8) + IDLE_TIMEOUT + Duration::from_millis(1));
        let names: Vec<String> = props_and_values(&closing).into_iter().map(|(n, _)| n).collect();
        assert_eq!(
            names,
            vec!["pivot.visible", "motion"],
            "an idle close hides the pivot and ends motion: {closing:?}"
        );
    }

    /// Bug1's other required behaviour: a gesture-start `view.affine` read that never
    /// resolves must not stall navigation forever. `READ_TIMEOUT`-driven eviction
    /// (see `on_gesture_read_failed`) must resume motion from the cached camera —
    /// degraded, but not dead.
    #[test]
    fn a_timed_out_gesture_camera_read_resumes_from_the_cached_camera() {
        let mut s = sess();
        open_to_focus(&mut s);
        provide_view_extents(&mut s);
        // A known, non-default cached camera via the opening burst's own reply.
        let mut cached = Mat4::identity();
        cached.set_position(Vec3::new(0.0, 0.0, 3.0));
        let opening_call = s.last_read_call_id("view.affine").unwrap();
        s.handle(Message::CallResult {
            call_id: opening_call,
            result: matrix_to_value(&cached, false),
        });

        let t_start = Instant::now();
        let opening = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t_start,
        );
        // The opening frames include a `self:read` for `view.affine` (the fresh
        // camera request itself), so check specifically for the absence of a
        // `self:update` carrying it — that would be the stale-camera emission this
        // fix prevents.
        assert!(
            opening.iter().all(|m| match m {
                Message::Event { payload, .. } => {
                    !(payload[2] == json!("self:update") && payload[4] == json!("view.affine"))
                }
                _ => true,
            }),
            "no view.affine update may go out before the gesture's fresh read resolves: {opening:?}"
        );

        // The fresh read never answers. A far-future discarded sample keeps the idle
        // clock from tripping first, then a tick just past it evicts the stale read
        // via READ_TIMEOUT (see `an_unanswered_read_times_out_and_a_late_reply_is_then_dropped`
        // for why comparing against a synthetic future `now` needs no real waiting).
        s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t_start + READ_TIMEOUT + Duration::from_millis(1),
        );
        s.tick(t_start + READ_TIMEOUT + Duration::from_millis(2));

        // Motion must resume rather than stall forever: a held sample, then an advance tick.
        s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t_start + READ_TIMEOUT + Duration::from_millis(20),
        );
        let resumed = s.advance(t_start + READ_TIMEOUT + Duration::from_millis(28));
        let seq = props_and_values(&resumed);
        assert!(
            seq.iter().any(|(n, _)| n == "view.affine"),
            "motion must resume once the timed-out camera read is abandoned: {seq:?}"
        );
        assert_eq!(
            s.examine().camera().position().z,
            3.0,
            "resumed motion (pure local-x translation) must have started from the \
             cached camera (z=3.0), not been reset to identity"
        );
    }

    /// The auto-pivot hit test (Onshape-3DxWare-Protocol.md §3.4): once the
    /// gesture's fresh camera lands, the driver must cast a ray from it through
    /// screen centre — `hit.lookfrom`/`hit.direction`/`hit.aperture`/
    /// `hit.selectionOnly`, then a `hit.lookat` read — before anything else.
    #[test]
    fn the_camera_reply_kicks_off_the_auto_pivot_hit_test() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);

        let affine_call = s.last_read_call_id("view.affine").unwrap();
        let mut cam = Mat4::identity();
        cam.set_position(Vec3::new(1.0, 2.0, 3.0));
        let hit_test_frames = s.handle(Message::CallResult {
            call_id: affine_call,
            result: matrix_to_value(&cam, false),
        });

        let seq = props_and_values(&hit_test_frames);
        let names: Vec<&str> = seq.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            vec!["hit.lookfrom", "hit.direction", "hit.aperture", "hit.selectionOnly", "hit.lookat"],
            "the view.affine reply must immediately issue the hit-test update \
             sequence, then read hit.lookat: {seq:?}"
        );
        assert_eq!(
            seq[0].1,
            json!([1.0, 2.0, 3.0]),
            "hit.lookfrom must be the fresh camera's position: {seq:?}"
        );
        assert_eq!(
            seq[1].1,
            json!([0.0, 0.0, -1.0]),
            "hit.direction must be the fresh camera's forward vector: {seq:?}"
        );
        assert_eq!(
            seq[3].1,
            json!(false),
            "hit.selectionOnly must ask for any geometry, not just the selection: {seq:?}"
        );
    }

    /// The pivot must be chosen once per gesture, not re-hit-tested every sample —
    /// re-hit-testing every frame would make the pivot jitter.
    #[test]
    fn the_pivot_is_chosen_once_per_gesture_not_re_hit_tested_every_sample() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
        complete_gesture_start(&mut s, Mat4::identity(), Some(Vec3::new(4.0, 5.0, 6.0)));
        assert_eq!(s.examine().scene().pivot, Vec3::new(4.0, 5.0, 6.0));

        let out = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t0 + Duration::from_millis(1),
        );
        let names: Vec<String> = props_and_values(&out).iter().map(|(n, _)| n.clone()).collect();
        assert!(
            !names.iter().any(|n| n.starts_with("hit.")),
            "a second motion sample must not re-issue the hit test: {names:?}"
        );
        assert_eq!(
            s.examine().scene().pivot,
            Vec3::new(4.0, 5.0, 6.0),
            "the pivot must not change mid-gesture"
        );
    }

    /// `finalize_pivot`'s fallback chain: a hit-test miss (null reply) must fall back
    /// to this gesture's own freshly re-read `view.target`, ahead of the (older,
    /// session-wide) `model.extents` centre — even though the opening burst's
    /// `model.extents` reply landed first and would otherwise have the pivot.
    #[test]
    fn a_hit_test_miss_falls_back_to_the_freshly_read_view_target() {
        let mut s = sess();
        open_to_focus(&mut s);

        let extents_call = s.last_read_call_id("model.extents").unwrap();
        s.handle(Message::CallResult {
            call_id: extents_call,
            result: json!([0.0, 0.0, 0.0, 10.0, 0.0, 0.0]),
        });
        assert_eq!(s.examine().scene().pivot, Vec3::new(5.0, 0.0, 0.0));

        let t0 = Instant::now();
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);

        let target_call = s.last_read_call_id("view.target").unwrap();
        s.handle(Message::CallResult {
            call_id: target_call,
            result: json!([1.0, 2.0, 3.0]),
        });

        complete_gesture_start(&mut s, Mat4::identity(), None);
        assert_eq!(
            s.examine().scene().pivot,
            Vec3::new(1.0, 2.0, 3.0),
            "a hit-test miss must fall back to view.target ahead of model.extents"
        );
    }

    /// The last link in `finalize_pivot`'s fallback chain: with no `view.target`
    /// reply ever landing, a hit-test miss must fall back to `model.extents`'s
    /// centre.
    #[test]
    fn a_hit_test_miss_falls_back_to_model_extents_centre_without_a_view_target_reply() {
        let mut s = sess();
        open_to_focus(&mut s);
        let extents_call = s.last_read_call_id("model.extents").unwrap();
        s.handle(Message::CallResult {
            call_id: extents_call,
            result: json!([0.0, 0.0, 0.0, 10.0, 0.0, 0.0]),
        });
        assert_eq!(s.examine().scene().pivot, Vec3::new(5.0, 0.0, 0.0));

        let t0 = Instant::now();
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
        // This gesture's own view.target read is left unanswered on purpose.
        complete_gesture_start(&mut s, Mat4::identity(), None);

        assert_eq!(
            s.examine().scene().pivot,
            Vec3::new(5.0, 0.0, 0.0),
            "with no view.target reply at all, a hit-test miss must fall back to \
             model.extents' centre"
        );
    }

    /// `pivot.visible` must go true the moment the pivot is chosen (whether by a hit
    /// or a fallback) and false again once the gesture ends — the visible
    /// confirmation the user asked for.
    #[test]
    fn pivot_visible_toggles_true_when_chosen_and_false_at_gesture_end() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);

        let affine_call = s.last_read_call_id("view.affine").unwrap();
        s.handle(Message::CallResult {
            call_id: affine_call,
            result: matrix_to_value(&Mat4::identity(), false),
        });
        let hit_call = s.last_read_call_id("hit.lookat").unwrap();
        let pivot_frames = s.handle(Message::CallResult {
            call_id: hit_call,
            result: json!([7.0, 8.0, 9.0]),
        });
        let seq = props_and_values(&pivot_frames);
        assert_eq!(
            seq,
            vec![
                ("pivot.position".to_string(), json!([7.0, 8.0, 9.0])),
                ("pivot.visible".to_string(), json!(true)),
            ],
            "a hit.lookat reply must publish the chosen pivot and show the indicator: {seq:?}"
        );

        let closing = s.tick(t0 + IDLE_TIMEOUT + Duration::from_millis(1));
        let closing_seq = props_and_values(&closing);
        assert!(
            closing_seq.contains(&("pivot.visible".to_string(), json!(false))),
            "gesture end must hide the pivot indicator: {closing_seq:?}"
        );
    }

    #[test]
    fn motion_without_focus_produces_nothing() {
        let mut s = sess();
        let out = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            Instant::now(),
        );
        assert!(out.is_empty(), "motion leaked with no focused controller");
    }

    #[test]
    fn a_reply_to_our_read_updates_the_camera() {
        let mut s = sess();
        open_to_focus(&mut s);
        // Find the callId of the view.affine read in the opening burst.
        let mut m = Mat4::identity();
        m.set_position(Vec3::new(0.0, 0.0, 42.0));
        let call_id = s.last_read_call_id("view.affine").expect("no view.affine read issued");
        s.handle(Message::CallResult {
            call_id,
            result: matrix_to_value(&m, false),
        });
        assert_eq!(s.examine().camera().position().z, 42.0);
    }

    #[test]
    fn model_extents_set_the_scene_scale() {
        let mut s = sess();
        open_to_focus(&mut s);
        let id = s.last_read_call_id("model.extents").expect("no model.extents read");
        s.handle(Message::CallResult {
            call_id: id,
            result: json!([0.0, 0.0, 0.0, 10.0, 0.0, 0.0]),
        });
        // Diagonal of a 10x0x0 box is 10.
        assert!((s.examine().scene().diagonal - 10.0).abs() < 1e-9);
    }

    #[test]
    fn row_major_is_applied_only_at_the_boundary() {
        let mut m = Mat4::identity();
        m.set_position(Vec3::new(1.0, 2.0, 3.0));
        let col = matrix_to_value(&m, false);
        let row = matrix_to_value(&m, true);
        assert_ne!(col, row, "transposition did nothing");
        // Column-major puts the position at 12,13,14; row-major at 3,7,11.
        assert_eq!(col[12], json!(1.0));
        assert_eq!(row[3], json!(1.0));
        // Both round-trip back to the same matrix.
        assert_eq!(matrix_from_value(&col, false).unwrap(), m);
        assert_eq!(matrix_from_value(&row, true).unwrap(), m);
    }

    #[test]
    fn a_malformed_matrix_is_rejected_rather_than_corrupting_the_camera() {
        assert!(matrix_from_value(&json!("nope"), false).is_none());
        assert!(matrix_from_value(&json!([1.0, 2.0]), false).is_none());
        // NaN cannot survive JSON, so feed it as a string to prove the guard.
        //
        // `json!(["a"; 16])` is invalid: the `json!` array rule matches literal
        // `[...]` tokens with comma-separated elements and has no support for
        // Rust's `expr; N` repeat syntax, so it fails to compile ("no rules
        // expected `\"a\"`"). Routing through `vec!` first hits the macro's
        // generic-expression fallback (`$other:expr => to_value(&$other)`),
        // producing the identical value — a 16-element array of the non-numeric
        // string "a" — without changing what is asserted.
        assert!(matrix_from_value(&json!(vec!["a"; 16]), false).is_none());
    }

    #[test]
    fn an_unknown_procedure_is_refused_without_taking_the_session_down() {
        let mut s = sess();
        let out = s.handle(call("z1", "3dx_rpc:teleport", vec![]));
        match &out[0] {
            Message::CallError { call_id, error_uri, .. } => {
                assert_eq!(call_id, "z1");
                assert!(error_uri.contains("teleport"), "{error_uri}");
            }
            other => panic!("expected a CallError, got {other:?}"),
        }
    }

    #[test]
    fn delete_releases_the_connexion_and_clears_focus() {
        let mut s = sess();
        let inst = open_to_focus(&mut s);
        assert_eq!(s.focused_instance(), Some(inst));
        let conn = s.connexion_of(inst).expect("controller has a connexion");
        s.handle(call("c9", "3dx_rpc:delete", vec![json!(format!("3dconnexion:3dmouse/{conn}"))]));
        assert_eq!(s.focused_instance(), None);
    }

    #[test]
    fn a_device_drop_ends_the_burst_cleanly() {
        let mut s = sess();
        open_to_focus(&mut s);
        s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            Instant::now(),
        );
        let out = s.on_motion(DeviceEvent::Disconnected, Instant::now());
        let seq = props_and_values(&out);
        // A mid-gesture disconnect must close with exactly pivot.visible=false then
        // motion=false and must not leave (or emit) an unmatched transaction — each
        // sample already closed its own before the disconnect ever arrives.
        assert_eq!(
            seq,
            vec![
                ("pivot.visible".to_string(), json!(false)),
                ("motion".to_string(), json!(false)),
            ],
            "disconnect close must be exactly pivot.visible=false then motion=false, \
             no dangling transaction: {seq:?}"
        );
    }

    /// A client that never answers a single tunnelled call must not let `reads`
    /// or `Correlator` grow without bound for the life of the connection. Drive
    /// well over `MAX_PENDING_CALLS` motion samples — each issuing at least one
    /// fire-and-forget `self:update` — and confirm neither grows: updates do not
    /// register anywhere (see `issue_update`), so this also guards against a
    /// regression back to the bug fixed by keeping the ring read-only.
    #[test]
    fn pending_calls_stay_bounded_when_the_client_never_replies() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        for i in 0..(MAX_PENDING_CALLS as u64 + 50) {
            s.on_motion(
                DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
                t0 + Duration::from_millis(i * 5),
            );
        }
        assert!(
            s.correlator.pending() <= MAX_PENDING_CALLS,
            "correlator grew unbounded: {}",
            s.correlator.pending()
        );
        assert!(
            s.reads.len() <= MAX_PENDING_CALLS,
            "reads grew unbounded: {}",
            s.reads.len()
        );
        assert!(
            s.pending_order.len() <= MAX_PENDING_CALLS,
            "pending_order grew unbounded: {}",
            s.pending_order.len()
        );
    }

    /// F1 regression: a flood of fire-and-forget `self:update`s (motion samples
    /// at ~50 Hz) must never evict a still-outstanding `self:read` from the
    /// opening burst. Before the fix, `issue_update` shared `issue_read`'s
    /// eviction ring, so ~5 seconds of continuous motion (256 samples, exactly
    /// `MAX_PENDING_CALLS`) pushed the five opening reads out before their
    /// replies arrived; a late `view.affine` reply then found nothing in
    /// `self.reads`, was silently dropped, and the camera was stuck at identity.
    #[test]
    fn a_flood_of_updates_never_evicts_a_still_pending_read() {
        let mut s = sess();
        open_to_focus(&mut s);
        let call_id = s
            .last_read_call_id("view.affine")
            .expect("no view.affine read issued");
        assert!(s.reads.contains_key(&call_id), "sanity: opening read is pending");
        assert_eq!(s.correlator.pending(), 5, "sanity: five opening-burst reads pending");

        let t0 = Instant::now();
        // The first sample starts a gesture, which re-reads the camera (and,
        // eventually, the pivot) per the teleport/auto-pivot fix — see
        // `GestureState`. That's two more reads joining the pending set once; since
        // nothing ever answers them, the gesture stays `AwaitingCamera` and the
        // remaining samples in this flood are pure fire-and-forget: nothing further
        // is ever added to `reads`/`correlator`.
        s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t0,
        );
        let steady_state_pending = s.correlator.pending();
        assert_eq!(
            steady_state_pending, 7,
            "sanity: opening burst (5) plus the gesture-start camera/target reads (2)"
        );

        // Far more than MAX_PENDING_CALLS worth of motion samples/updates.
        for i in 1..(MAX_PENDING_CALLS as u64 * 2) {
            s.on_motion(
                DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
                t0 + Duration::from_millis(i * 5),
            );
        }

        assert!(
            s.reads.contains_key(&call_id),
            "a flood of fire-and-forget updates evicted a still-pending read"
        );
        assert_eq!(
            s.correlator.pending(),
            steady_state_pending,
            "updates must never be tracked by the correlator"
        );

        // The delayed reply must still land rather than be dropped.
        let mut m = Mat4::identity();
        m.set_position(Vec3::new(0.0, 0.0, 7.0));
        s.handle(Message::CallResult {
            call_id,
            result: matrix_to_value(&m, false),
        });
        assert_eq!(
            s.examine().camera().position().z,
            7.0,
            "the delayed reply must still update the camera"
        );
    }

    /// F2: an unanswered `self:read` must resolve on its own rather than linger
    /// forever, so navigation keeps working off the last known camera even if
    /// the browser never replies (e.g. a large model still parsing its JS).
    #[test]
    fn an_unanswered_read_times_out_and_a_late_reply_is_then_dropped() {
        let mut s = sess();
        let inst = open_to_focus(&mut s);
        let call_id = s
            .last_read_call_id("view.affine")
            .expect("no view.affine read issued");
        assert!(s.reads.contains_key(&call_id));

        // Establish a known-good camera via a different, still-live read so we
        // can tell whether the late reply below is honoured or dropped.
        let mut good = Mat4::identity();
        good.set_position(Vec3::new(0.0, 0.0, 5.0));
        s.handle(Message::CallResult {
            call_id: call_id.clone(),
            result: matrix_to_value(&good, false),
        });
        assert_eq!(s.examine().camera().position().z, 5.0);

        // Re-focus to get a fresh, still-outstanding view.affine read.
        s.handle(call(
            "c5",
            "3dx_rpc:update",
            vec![json!(inst.topic()), json!({"focus": true})],
        ));
        let stale_id = s
            .last_read_call_id("view.affine")
            .expect("no fresh view.affine read issued");
        assert!(s.reads.contains_key(&stale_id));

        let t0 = Instant::now();
        // Idle ticking alone (no motion) must still time out a stale read.
        let out = s.tick(t0 + READ_TIMEOUT + Duration::from_millis(1));
        assert!(out.is_empty(), "ticking while idle must not itself emit frames");
        assert!(
            !s.reads.contains_key(&stale_id),
            "a read older than READ_TIMEOUT must be evicted by tick"
        );

        // A late reply for the now-evicted call id must be dropped harmlessly,
        // not corrupt the last known-good camera.
        let mut late = Mat4::identity();
        late.set_position(Vec3::new(0.0, 0.0, 99.0));
        s.handle(Message::CallResult {
            call_id: stale_id,
            result: matrix_to_value(&late, false),
        });
        assert_eq!(
            s.examine().camera().position().z,
            5.0,
            "a reply arriving after the timeout must not move the camera"
        );
    }

    /// F5: a rejected (non-finite/malformed) `view.affine` reply must be logged
    /// exactly once, and must leave the last good matrix in place.
    #[test]
    fn a_rejected_matrix_is_noted_in_the_log_and_leaves_the_camera_unchanged() {
        #[derive(Clone, Default)]
        struct RecordingSink(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl std::io::Write for RecordingSink {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(buf);
                Ok(buf.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }

        let sink = RecordingSink::default();
        let mut s = Session::new("c1".into(), ProtoLog::to_writer(Box::new(sink.clone())));
        let inst = open_to_focus(&mut s);

        // A known-good matrix first, so we can tell a rejection left it alone.
        let mut good = Mat4::identity();
        good.set_position(Vec3::new(0.0, 0.0, 5.0));
        let call_id = s.last_read_call_id("view.affine").unwrap();
        s.handle(Message::CallResult {
            call_id,
            result: matrix_to_value(&good, false),
        });
        assert_eq!(s.examine().camera().position().z, 5.0);

        // Re-focus for a fresh read, then answer it with garbage.
        s.handle(call(
            "c6",
            "3dx_rpc:update",
            vec![json!(inst.topic()), json!({"focus": true})],
        ));
        let call_id = s.last_read_call_id("view.affine").unwrap();
        s.handle(Message::CallResult {
            call_id,
            result: json!("garbage"),
        });

        assert_eq!(
            s.examine().camera().position().z,
            5.0,
            "a rejected matrix must not corrupt the camera"
        );

        let text = String::from_utf8(sink.0.lock().unwrap().clone()).unwrap();
        let notes: Vec<&str> = text
            .lines()
            .filter(|l| l.contains("\"dir\":\"note\""))
            .collect();
        assert_eq!(notes.len(), 1, "expected exactly one rejection note: {text}");
        assert!(notes[0].contains("view.affine"), "{}", notes[0]);
    }

    /// Regression for the double-logging defect found against a live Onshape
    /// session: every successfully-decoded inbound frame was recorded twice —
    /// once by `bin/smnld.rs`'s pre-decode `raw_log`, and again by
    /// `Session::handle`. `Session` must log outbound frames only; inbound
    /// logging (including of frames the decoder rejects, which `Session` never
    /// even sees) is the binary's job alone.
    #[test]
    fn handle_logs_no_inbound_frames_and_each_outbound_frame_exactly_once() {
        #[derive(Clone, Default)]
        struct RecordingSink(std::sync::Arc<std::sync::Mutex<Vec<u8>>>);
        impl std::io::Write for RecordingSink {
            fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(buf);
                Ok(buf.len())
            }
            fn flush(&mut self) -> std::io::Result<()> {
                Ok(())
            }
        }

        let sink = RecordingSink::default();
        let mut s = Session::new("c1".into(), ProtoLog::to_writer(Box::new(sink.clone())));

        // Drive the same create + focus sequence as `open_to_focus`, but keep
        // every `Vec<Message>` that `handle` actually returns so we have ground
        // truth for what "logged exactly once" means, independent of the log.
        let mut expected_tx: Vec<Value> = Vec::new();
        s.handle(Message::Prefix {
            prefix: "3dx_rpc".into(),
            uri: "wss://127.51.68.120/3dconnexion#".into(),
        });
        let out = s.handle(call(
            "c1",
            "3dx_rpc:create",
            vec![json!("3dconnexion:3dmouse"), json!("1.0")],
        ));
        expected_tx.extend(out.iter().map(Message::encode));
        let conn = match &out[0] {
            Message::CallResult { result, .. } => result["connexion"].as_str().unwrap().to_string(),
            other => panic!("{other:?}"),
        };
        let out = s.handle(call(
            "c2",
            "3dx_rpc:create",
            vec![
                json!("3dconnexion:3dcontroller"),
                json!(conn),
                json!({"version": 1.0, "name": "probe", "rowMajorOrder": false}),
            ],
        ));
        expected_tx.extend(out.iter().map(Message::encode));
        let inst = match &out[0] {
            Message::CallResult { result, .. } => {
                InstanceId::from_raw(result["instance"].as_u64().unwrap() as u32)
            }
            other => panic!("{other:?}"),
        };
        s.handle(Message::Subscribe { topic: inst.topic() });
        let out = s.handle(call(
            "c3",
            "3dx_rpc:update",
            vec![json!(inst.topic()), json!({"focus": true})],
        ));
        expected_tx.extend(out.iter().map(Message::encode));
        assert!(
            expected_tx.len() > 5,
            "sanity: the focus burst should have produced several outbound frames"
        );

        let text = String::from_utf8(sink.0.lock().unwrap().clone()).unwrap();
        let records: Vec<Value> = text
            .lines()
            .map(|l| serde_json::from_str(l).unwrap())
            .collect();

        let rx_records: Vec<&Value> = records.iter().filter(|r| r["dir"] == json!("rx")).collect();
        assert!(
            rx_records.is_empty(),
            "Session::handle must not log inbound frames — that is bin/smnld.rs's \
             job alone (it also captures frames the decoder rejects, which \
             Session never sees): {text}"
        );

        let mut logged_tx: Vec<String> = records
            .iter()
            .filter(|r| r["dir"] == json!("tx"))
            .map(|r| r["frame"].to_string())
            .collect();
        let mut expected: Vec<String> = expected_tx.iter().map(|f| f.to_string()).collect();
        logged_tx.sort();
        expected.sort();
        assert_eq!(
            logged_tx.len(),
            expected.len(),
            "logged tx record count must match the number of outbound frames \
             handle actually returned (no frame doubled, none missing): {text}"
        );
        assert_eq!(
            logged_tx, expected,
            "every outbound frame must appear exactly once as a tx record: {text}"
        );
    }

    /// A real base64 SVG, of the shape Onshape's `images[].data` carries
    /// (`<?xml ...?><svg ...>...</svg>`), encoded independently with Python's
    /// standard `base64` module — not with `decode_base64` itself, so the
    /// test is not circular.
    const SAMPLE_SVG: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\"?><svg xmlns=\"http://www.w3.org/2000/svg\" width=\"16\" height=\"16\"><rect width=\"16\" height=\"16\"/></svg>";
    const SAMPLE_SVG_B64: &str = "PD94bWwgdmVyc2lvbj0iMS4wIiBlbmNvZGluZz0iVVRGLTgiPz48c3ZnIHhtbG5zPSJodHRwOi8vd3d3LnczLm9yZy8yMDAwL3N2ZyIgd2lkdGg9IjE2IiBoZWlnaHQ9IjE2Ij48cmVjdCB3aWR0aD0iMTYiIGhlaWdodD0iMTYiLz48L3N2Zz4=";

    /// A well-formed instance topic, valid for `3dx_rpc:update` regardless of
    /// whether any controller was ever registered under it — catalogue and
    /// icon pushes need only a topic that parses, per
    /// `ObjectStore::parse_instance_topic`.
    fn bare_topic() -> String {
        InstanceId::from_raw(56363433).topic()
    }

    #[test]
    fn a_commands_tree_push_sets_active_set_and_drains_exactly_once() {
        let mut s = sess();
        assert_eq!(s.active_set(), "Default", "must default to Default");

        let tree = json!({"nodes": [{"id": "extrude", "label": "Extrude"}]});
        let out = s.handle(call(
            "c1",
            "3dx_rpc:update",
            vec![
                json!(bare_topic()),
                json!({"commands": {"activeSet": "Assembly", "tree": tree}}),
            ],
        ));
        assert!(
            matches!(out[0], Message::CallResult { .. }),
            "a commands.tree push must still be acked: {out:?}"
        );
        assert_eq!(s.active_set(), "Assembly");

        let (action_set, drained_tree) =
            s.take_pushed_catalogue().expect("catalogue should have been captured");
        assert_eq!(action_set, "Assembly");
        assert_eq!(drained_tree, json!({"nodes": [{"id": "extrude", "label": "Extrude"}]}));

        assert!(
            s.take_pushed_catalogue().is_none(),
            "a second drain must yield None"
        );
    }

    #[test]
    fn a_bare_active_set_change_does_not_clobber_a_captured_tree() {
        let mut s = sess();
        let tree = json!({"nodes": [{"id": "extrude", "label": "Extrude"}]});
        s.handle(call(
            "c1",
            "3dx_rpc:update",
            vec![
                json!(bare_topic()),
                json!({"commands": {"activeSet": "Default", "tree": tree.clone()}}),
            ],
        ));

        // A mode change with no tree at all — must update the mode but leave
        // the still-undrained tree above sitting exactly where it was.
        let out = s.handle(call(
            "c2",
            "3dx_rpc:update",
            vec![json!(bare_topic()), json!({"commands": {"activeSet": "Assembly"}})],
        ));
        assert!(
            matches!(out[0], Message::CallResult { .. }),
            "a bare mode change must still be acked: {out:?}"
        );
        assert_eq!(s.active_set(), "Assembly", "mode must have changed");

        let (action_set, drained_tree) = s
            .take_pushed_catalogue()
            .expect("the earlier tree must still be there to drain");
        assert_eq!(
            action_set, "Default",
            "the captured tree keeps the ActionSet it was pushed under"
        );
        assert_eq!(drained_tree, tree);
    }

    #[test]
    fn an_images_push_drains_decoded_svg_bytes() {
        let mut s = sess();
        let out = s.handle(call(
            "c1",
            "3dx_rpc:update",
            vec![
                json!(bare_topic()),
                json!({"images": [{"id": "extrude", "index": 0, "type": 3, "data": SAMPLE_SVG_B64}]}),
            ],
        ));
        assert!(
            matches!(out[0], Message::CallResult { .. }),
            "an images push must still be acked: {out:?}"
        );

        let icons = s.take_pushed_icons();
        assert_eq!(icons.len(), 1);
        assert_eq!(icons[0].0, "extrude");
        let decoded = String::from_utf8(icons[0].1.clone()).expect("valid utf8");
        assert_eq!(decoded, SAMPLE_SVG);
        assert!(
            decoded.starts_with("<?xml") || decoded.contains("<svg"),
            "decoded bytes do not look like SVG: {decoded}"
        );

        assert!(
            s.take_pushed_icons().is_empty(),
            "a second drain must yield nothing new"
        );
    }

    #[test]
    fn press_on_a_bound_slot_dispatches_exactly_one_active_command() {
        let mut s = sess();
        open_to_focus(&mut s);
        let mut b = Bindings::empty();
        b.set("Default", "V3DK_1", "extrude");

        let out = s.press("V3DK_1", &b);
        assert_eq!(out.len(), 1, "expected exactly one dispatched frame: {out:?}");
        match &out[0] {
            Message::Event { payload, .. } => {
                assert_eq!(payload[2], json!("self:update"));
                assert_eq!(payload[4], json!("commands.activeCommand"));
                assert_eq!(payload[5], json!("extrude"));
            }
            other => panic!("expected a tunnelled self:update event, got {other:?}"),
        }
    }

    #[test]
    fn press_on_a_key_binding_dispatches_events_key_press_with_the_bound_code() {
        let mut s = sess();
        open_to_focus(&mut s);
        let mut b = Bindings::empty();
        b.set("Default", "V3DK_FIT", "key:31");

        let out = s.press("V3DK_FIT", &b);
        assert_eq!(out.len(), 1, "expected exactly one dispatched frame: {out:?}");
        match &out[0] {
            Message::Event { payload, .. } => {
                assert_eq!(payload[2], json!("self:update"));
                assert_eq!(payload[4], json!("events.keyPress"));
                assert_eq!(payload[5], json!(31));
            }
            other => panic!("expected a tunnelled self:update event, got {other:?}"),
        }
    }

    #[test]
    fn release_on_a_key_binding_dispatches_events_key_release_with_the_bound_code() {
        let mut s = sess();
        open_to_focus(&mut s);
        let mut b = Bindings::empty();
        b.set("Default", "V3DK_MENU", "key:30");

        let out = s.release("V3DK_MENU", &b);
        assert_eq!(out.len(), 1, "expected exactly one dispatched frame: {out:?}");
        match &out[0] {
            Message::Event { payload, .. } => {
                assert_eq!(payload[4], json!("events.keyRelease"));
                assert_eq!(payload[5], json!(30));
            }
            other => panic!("expected a tunnelled self:update event, got {other:?}"),
        }
    }

    #[test]
    fn release_on_a_command_binding_dispatches_nothing() {
        let mut s = sess();
        open_to_focus(&mut s);
        let mut b = Bindings::empty();
        b.set("Default", "V3DK_1", "extrude");

        let out = s.release("V3DK_1", &b);
        assert!(out.is_empty(), "a command binding has no release counterpart: {out:?}");
    }

    #[test]
    fn release_on_an_unbound_slot_dispatches_nothing() {
        let mut s = sess();
        open_to_focus(&mut s);
        let b = Bindings::empty();

        let out = s.release("V3DK_FIT", &b);
        assert!(out.is_empty());
    }

    #[test]
    fn press_on_an_unbound_slot_dispatches_nothing() {
        let mut s = sess();
        open_to_focus(&mut s);
        let b = Bindings::empty();

        let out = s.press("V3DK_1", &b);
        assert!(out.is_empty(), "an unbound slot must never guess a command: {out:?}");
    }

    #[test]
    fn press_respects_the_active_action_set() {
        let mut s = sess();
        open_to_focus(&mut s);
        let mut b = Bindings::empty();
        b.set("Default", "V3DK_1", "extrude");
        b.set("Assembly", "V3DK_1", "Sketch-extrude");

        let out = s.press("V3DK_1", &b);
        match &out[0] {
            Message::Event { payload, .. } => assert_eq!(payload[5], json!("extrude")),
            other => panic!("{other:?}"),
        }

        // Switch modes the same way Onshape does, with a bare activeSet push.
        s.handle(call(
            "c9",
            "3dx_rpc:update",
            vec![json!(bare_topic()), json!({"commands": {"activeSet": "Assembly"}})],
        ));
        assert_eq!(s.active_set(), "Assembly");

        let out = s.press("V3DK_1", &b);
        match &out[0] {
            Message::Event { payload, .. } => assert_eq!(payload[5], json!("Sketch-extrude")),
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn decode_base64_rejects_malformed_input_without_panicking() {
        assert!(decode_base64("").is_none(), "empty input has nothing to decode");
        assert!(decode_base64("abc").is_none(), "not a multiple of four");
        assert!(decode_base64("!!!!").is_none(), "not in the base64 alphabet");
        assert_eq!(decode_base64(SAMPLE_SVG_B64).unwrap(), SAMPLE_SVG.as_bytes());
    }
    // -- shaping reaches the camera ------------------------------------------------------

    /// The only test that proves the session's shaper is actually in the motion path: the
    /// same gesture at 4x speed must move the camera measurably further.
    #[test]
    fn shaping_settings_reach_the_camera() {
        let run = |speed: f64| {
            let t0 = Instant::now();
            let mut s = sess();
            open_to_focus(&mut s);
            provide_view_extents(&mut s);
            if speed != 1.0 {
                s.set_shaping(
                    ShapingSettings { speed, ..ShapingSettings::default() },
                    DriverState::default(),
                );
            }
            s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
            complete_gesture_start(&mut s, Mat4::identity(), None);
            advance_for(&mut s, t0, Duration::from_millis(8), 8);
            s.examine().camera().position().length()
        };
        let d_slow = run(1.0);
        let d_fast = run(4.0);
        assert!(d_slow > 0.0, "sanity: the default gesture must move the camera at all");
        assert!(
            d_fast > d_slow * 2.0,
            "4x speed should travel far further: slow {d_slow}, fast {d_fast}"
        );
    }

    /// With rotations locked, a pure-rotation gesture never even starts: all three rotation
    /// axes shape to zero, `on_motion` takes its `axes.is_zero()` early return, and no frame
    /// is emitted at all. Translation under the same lock must still work, or the lock would
    /// be indistinguishable from switching the device off.
    #[test]
    fn the_rotation_lock_stops_the_camera_rotating() {
        let t0 = Instant::now();

        let mut locked = sess();
        open_to_focus(&mut locked);
        provide_view_extents(&mut locked);
        locked.set_shaping(
            ShapingSettings::default(),
            DriverState { rotation_lock: true, ..DriverState::default() },
        );

        // A pure-rotation gesture under the lock: the shaper zeroes the rotation axes, so the
        // held velocity is zero — the gesture never even starts, and advancing moves nothing.
        let before = locked.examine().camera();
        let rot = locked.on_motion(DeviceEvent::Motion { x: 0, y: 0, z: 0, rx: 350, ry: 0, rz: 0 }, t0);
        assert!(rot.is_empty(), "a fully locked rotation sample must start nothing: {rot:?}");
        advance_for(&mut locked, t0, Duration::from_millis(8), 4);
        assert_eq!(locked.examine().camera(), before, "a locked rotation must not move it");

        // Translation on the same session must still drive a gesture — "rotations locked", not
        // "device ignored".
        let opening = locked.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t0 + Duration::from_millis(100),
        );
        assert!(!opening.is_empty(), "translation must still start a gesture under the lock");
        complete_gesture_start(&mut locked, Mat4::identity(), None);
        advance_for(&mut locked, t0 + Duration::from_millis(100), Duration::from_millis(8), 4);
        assert_ne!(
            locked.examine().camera(),
            before,
            "translation under the lock must move the camera"
        );
    }

    #[test]
    fn scale_box_about_centre_holds_the_centre_and_scales_the_size() {
        // Centred on the origin: a 0.5 factor halves each half-extent.
        let b = [-10.0, -4.0, -2.0, 10.0, 4.0, 2.0];
        assert_eq!(scale_box_about_centre(&b, 0.5), [-5.0, -2.0, -1.0, 5.0, 2.0, 1.0]);

        // Off-origin: the centre must not move, only the size.
        let b2 = [0.0, 0.0, 0.0, 4.0, 6.0, 8.0]; // centre (2,3,4)
        let s2 = scale_box_about_centre(&b2, 0.5);
        for i in 0..3 {
            let c_before = (b2[i] + b2[i + 3]) / 2.0;
            let c_after = (s2[i] + s2[i + 3]) / 2.0;
            assert!((c_before - c_after).abs() < 1e-12, "axis {i} centre moved: {s2:?}");
            let w_before = b2[i + 3] - b2[i];
            let w_after = s2[i + 3] - s2[i];
            assert!((w_after - w_before * 0.5).abs() < 1e-12, "axis {i} width wrong: {s2:?}");
        }
    }

    #[test]
    fn extents_box_takes_six_finite_numbers_only() {
        assert_eq!(
            extents_box(&json!([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])),
            Some([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
        );
        assert_eq!(extents_box(&json!([1, 2, 3, 4, 5])), None, "too short");
        assert_eq!(extents_box(&json!([1, 2, 3, 4, 5, "x"])), None, "non-number");
        assert_eq!(extents_box(&json!("nope")), None, "not an array");
    }

    /// Continuous integration: device samples set a held velocity but emit nothing on their
    /// own; the steady `advance` timer is what integrates that velocity and puts frames on the
    /// wire — so the camera keeps moving smoothly at the display's rate between the device's
    /// ~62 Hz reports, and a held deflection produces motion on every tick, not just on samples.
    #[test]
    fn advance_integrates_the_held_velocity_between_samples() {
        let t0 = Instant::now();
        let mut s = sess();
        let inst = open_to_focus(&mut s);
        // Orthographic with a known view box, so view-relative scaling has a size to use.
        let ec = s.last_read_call_id("view.extents").expect("view.extents read at focus");
        s.handle(Message::CallResult {
            call_id: ec,
            result: json!([-10.0, -10.0, -10.0, 10.0, 10.0, 10.0]),
        });
        let spin = DeviceEvent::Motion { x: 0, y: 0, z: 0, rx: 350, ry: 0, rz: 0 };
        fn has_affine(msgs: &[Message]) -> bool {
            props_and_values(msgs).iter().any(|(n, _)| n == "view.affine")
        }

        // A device sample starts the gesture but emits no camera frame itself.
        assert!(!s.on_motion(spin.clone(), t0).is_empty(), "gesture must start");
        complete_gesture_start(&mut s, Mat4::identity(), None);
        let after_start = s.examine().camera();

        // No new device sample — just advance timer ticks. The held velocity must integrate,
        // move the camera, and emit on each tick.
        let mut emits = 0;
        for i in 1..=4u64 {
            let out = s.advance(t0 + Duration::from_millis(8 * i));
            if has_affine(&out) {
                emits += 1;
            }
        }
        assert!(emits >= 3, "advance must emit per tick from the held velocity, got {emits}");
        assert_ne!(
            s.examine().camera(),
            after_start,
            "the held velocity must move the camera on advance ticks with no new samples"
        );
    }

    /// Recentring the puck (an all-zero device report) drops the held velocity, so `advance`
    /// stops moving the camera even though the burst has not yet idled out.
    #[test]
    fn a_zero_sample_stops_advance_integration() {
        let t0 = Instant::now();
        let mut s = sess();
        let inst = open_to_focus(&mut s);
        let ec = s.last_read_call_id("view.extents").expect("view.extents read at focus");
        s.handle(Message::CallResult {
            call_id: ec,
            result: json!([-10.0, -10.0, -10.0, 10.0, 10.0, 10.0]),
        });
        let spin = DeviceEvent::Motion { x: 0, y: 0, z: 0, rx: 350, ry: 0, rz: 0 };
        s.on_motion(spin, t0);
        complete_gesture_start(&mut s, Mat4::identity(), None);
        s.advance(t0 + Duration::from_millis(8));

        // Puck recentres.
        s.on_motion(DeviceEvent::Motion { x: 0, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0 + Duration::from_millis(10));
        let frozen = s.examine().camera();
        for i in 2..=4u64 {
            s.advance(t0 + Duration::from_millis(10 + 8 * i));
        }
        assert_eq!(s.examine().camera(), frozen, "a centred puck must not keep moving the camera");
    }

    /// The zoom fix: in an orthographic view the zoom axis (device Y) must resize
    /// `view.extents` and leave the camera matrix untouched — dollying it would do nothing
    /// on screen, which is exactly the "zoom doesn't work" bug this replaces.
    #[test]
    fn orthographic_zoom_scales_view_extents_and_never_dollies() {
        let t0 = Instant::now();
        let mut s = sess();
        open_to_focus(&mut s);

        // Answer the focus-time reads: orthographic, with a known view box.
        let pc = s.last_read_call_id("view.perspective").expect("perspective read at focus");
        s.handle(Message::CallResult { call_id: pc, result: json!(false) });
        let ec = s.last_read_call_id("view.extents").expect("view.extents read at focus");
        s.handle(Message::CallResult {
            call_id: ec,
            result: json!([-10.0, -10.0, -10.0, 10.0, 10.0, 10.0]),
        });

        // A pure-zoom gesture (device Y only). The first sample runs the start handshake;
        // integration and emission then ride the advance timer.
        let opening =
            s.on_motion(DeviceEvent::Motion { x: 0, y: 350, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
        assert!(!opening.is_empty(), "zoom must start a gesture");
        complete_gesture_start(&mut s, Mat4::identity(), None);
        let cam_before = s.examine().camera();

        let mut emitted_extents = false;
        for i in 1..=8u64 {
            let out = s.advance(t0 + Duration::from_millis(8 * i));
            let names: Vec<String> = props_and_values(&out).into_iter().map(|(n, _)| n).collect();
            if names.iter().any(|n| n == "view.extents") {
                emitted_extents = true;
            }
            assert!(
                !names.iter().any(|n| n == "view.affine"),
                "orthographic zoom must not move the camera: {names:?}"
            );
        }
        assert!(emitted_extents, "orthographic zoom must emit view.extents");
        assert_eq!(
            s.examine().camera(),
            cam_before,
            "orthographic zoom must not dolly the camera"
        );
    }
}
