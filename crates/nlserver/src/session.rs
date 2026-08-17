use crate::bindings::Bindings;
use crate::device::DeviceEvent;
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
            session_id: format!("{seed:016x}"),
            moving: false,
            last_motion: None,
            last_emit: None,
            unsent_motion: false,
            min_emit_interval: DEFAULT_MIN_EMIT_INTERVAL,
            last_read_by_prop: HashMap::new(),
            update_counter: 0,
            active_set: "Default".to_string(),
            pushed_catalogue: None,
            pushed_icons: Vec::new(),
        }
    }

    pub fn examine(&self) -> &Examine {
        &self.examine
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
    fn prune_reads(&mut self, now: Instant) {
        while let Some((_, issued)) = self.pending_order.front() {
            if now.saturating_duration_since(*issued) < READ_TIMEOUT {
                break;
            }
            self.evict_oldest_read();
        }
        while self.pending_order.len() > MAX_PENDING_CALLS {
            self.evict_oldest_read();
        }
    }

    fn evict_oldest_read(&mut self) {
        if let Some((oldest, _)) = self.pending_order.pop_front() {
            self.reads.remove(&oldest);
            self.correlator.fail(&oldest);
        }
    }

    /// Issue a tunnelled `self:read` and remember what it was for.
    fn issue_read(&mut self, inst: InstanceId, prop: &str) -> Message {
        let now = Instant::now();
        self.prune_reads(now);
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
            Message::CallResult { call_id, result } => {
                self.on_read_reply(&call_id, result);
                Vec::new()
            }
            Message::CallError { call_id, .. } => {
                self.correlator.fail(&call_id);
                self.reads.remove(&call_id);
                Vec::new()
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

    fn on_read_reply(&mut self, call_id: &str, value: Value) {
        self.correlator.resolve(call_id, value.clone());
        let Some(pending) = self.reads.remove(call_id) else {
            return;
        };
        match pending.prop.as_str() {
            "view.affine" => {
                let rm = self.row_major(pending.instance);
                match matrix_from_value(&value, rm) {
                    Some(m) => self.examine.set_camera(m),
                    // Reject the update, keep the last good matrix, log once —
                    // a NaN or malformed reply must not corrupt the camera.
                    None => self.log.note(
                        &self.conn_id,
                        "rejected non-finite view.affine matrix; keeping last camera",
                    ),
                }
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
            }
            "view.target" => {
                if let Some(p) = point_from_value(&value) {
                    let mut scene = self.examine.scene();
                    scene.pivot = p;
                    self.examine.set_scene(scene);
                }
            }
            _ => {}
        }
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
            DeviceEvent::Motion { x, y, z, rx, ry, rz } => Axes::from_raw(x, y, z, rx, ry, rz),
            DeviceEvent::Disconnected => {
                // Never leave the client believing motion is still in progress.
                return self.end_burst(inst, now);
            }
            _ => return Vec::new(),
        };

        if axes.is_zero() {
            return Vec::new();
        }

        // Clamped at `MAX_INTEGRATION_DT`: a gap beyond a few sample intervals is a
        // scheduling artefact, not the user moving the puck that much farther in one
        // sample — see that constant's doc comment for the measurement behind this.
        let dt = self
            .last_motion
            .map(|t| now.saturating_duration_since(t).as_secs_f64())
            .filter(|d| *d > 0.0)
            .map(|d| d.min(MAX_INTEGRATION_DT))
            .unwrap_or(0.016);

        if self.examine.step(axes, dt).is_none() {
            return Vec::new();
        };

        let mut out = Vec::new();
        if !self.moving {
            self.moving = true;
            out.push(self.issue_update(inst, "motion", json!(true)));
        }
        self.last_motion = Some(now);
        // The camera has now integrated this sample regardless of whether a
        // `view.affine` goes out for it below — see the struct-level note on
        // `unsent_motion`. This is what lets `end_burst` catch a gesture that
        // ends between two throttled emits and flush its true final position
        // instead of silently dropping the coalesced tail.
        self.unsent_motion = true;

        // Coalesce: at up to ~1 kHz of real device samples (see
        // `DEFAULT_MIN_EMIT_INTERVAL`), a `view.affine` per sample would flood
        // Onshape. Emitting at most one per `min_emit_interval` loses nothing —
        // `examine.step` already folded every skipped sample's motion into the
        // camera above — but the very first sample of a fresh burst always
        // emits immediately (`last_emit` is `None` then), so a gesture never
        // waits `min_emit_interval` just to get started.
        let should_emit = self
            .last_emit
            .map(|t| now.saturating_duration_since(t) >= self.min_emit_interval)
            .unwrap_or(true);
        if should_emit {
            out.extend(self.emit_view_affine(inst, now));
        }

        for msg in &out {
            self.log
                .record(crate::protolog::Direction::Tx, &self.conn_id, &msg.encode());
        }
        out
    }

    /// Put the camera's current matrix on the wire, bracketed by `transaction`, and
    /// record that it has been sent. Shared by `on_motion`'s throttled path and
    /// `end_burst`'s final flush so both send frames of the identical shape.
    ///
    /// `transaction` brackets a single frame's updates (here, just this one
    /// `view.affine`), not the whole gesture — see the module note on `end_burst`.
    /// Every emitted frame gets its own open/property/close triplet, in that order,
    /// so Onshape's `setTransaction` buffers and applies exactly one frame at a time
    /// instead of the whole gesture snapping in at release.
    fn emit_view_affine(&mut self, inst: InstanceId, now: Instant) -> Vec<Message> {
        let rm = self.row_major(inst);
        let m = self.examine.camera();
        self.last_emit = Some(now);
        self.unsent_motion = false;
        vec![
            self.issue_update(inst, "transaction", json!(1)),
            self.issue_update(inst, "view.affine", matrix_to_value(&m, rm)),
            self.issue_update(inst, "transaction", json!(0)),
        ]
    }

    /// Close a motion burst once the axes have been at rest long enough, and
    /// evict any `self:read` that has gone unanswered past `READ_TIMEOUT`.
    pub fn tick(&mut self, now: Instant) -> Vec<Message> {
        self.prune_reads(now);
        if !self.moving {
            return Vec::new();
        }
        let idle = self
            .last_motion
            .map(|t| now.saturating_duration_since(t))
            .unwrap_or(Duration::ZERO);
        if idle < IDLE_TIMEOUT {
            return Vec::new();
        }
        match self.objects.focused() {
            Some(inst) => self.end_burst(inst, now),
            None => {
                self.moving = false;
                Vec::new()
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
        if self.unsent_motion {
            out.extend(self.emit_view_affine(inst, now));
        }
        self.last_emit = None;
        // No closing `transaction` here beyond whatever `emit_view_affine` just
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
    use serde_json::json;

    fn sess() -> Session {
        Session::new("c1".into(), ProtoLog::disabled())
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

    /// Regression for the "builds up motion and snaps on release" bug:
    /// `transaction` must bracket each frame's own `view.affine`, not the
    /// whole gesture. A single sample must yield exactly `motion`=true (first
    /// sample only), `transaction`=1, `view.affine`, `transaction`=0 in that
    /// order; a second sample mid-gesture must yield `transaction`=1,
    /// `view.affine`, `transaction`=0 and must not re-announce `motion`.
    #[test]
    fn transaction_brackets_each_frame_not_the_whole_gesture() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        let first = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t0,
        );
        let seq = props_and_values(&first);
        let names: Vec<&str> = seq.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            vec!["motion", "transaction", "view.affine", "transaction"],
            "first sample must be motion=true then one open/property/close frame: {seq:?}"
        );
        assert_eq!(seq[0].1, json!(true), "motion must open true: {seq:?}");
        assert_eq!(seq[1].1, json!(1), "transaction must open with 1: {seq:?}");
        assert_eq!(seq[3].1, json!(0), "transaction must close with 0: {seq:?}");

        // A second sample mid-burst must not re-announce motion, but must
        // still get its own complete transaction.
        let second = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t0 + Duration::from_millis(16),
        );
        let seq2 = props_and_values(&second);
        let names2: Vec<&str> = seq2.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names2,
            vec!["transaction", "view.affine", "transaction"],
            "mid-gesture sample must not re-send motion: {seq2:?}"
        );
        assert_eq!(seq2[0].1, json!(1));
        assert_eq!(seq2[2].1, json!(0));
    }

    /// Every frame that produces a camera update must open and close its own
    /// transaction: across a burst of N samples there must be exactly N opens
    /// and N closes, never a gesture-spanning single pair.
    #[test]
    fn a_burst_of_n_samples_has_exactly_n_transaction_opens_and_closes() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        let n = 10u64;
        let mut opens = 0;
        let mut closes = 0;
        for i in 0..n {
            let out = s.on_motion(
                DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
                t0 + Duration::from_millis(i * 16),
            );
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
        assert_eq!(opens, n, "expected one transaction open per sample");
        assert_eq!(closes, n, "expected one transaction close per sample");
    }

    #[test]
    fn an_idle_period_closes_the_burst_exactly_once() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);

        assert!(s.tick(t0 + Duration::from_millis(50)).is_empty(), "closed too early");

        // The idle close is motion-only now: transaction already closed with
        // every sample (see `transaction_brackets_each_frame_not_the_whole_gesture`),
        // so an unmatched transaction=0 here would be a regression to the old
        // gesture-spanning bracket.
        let closing = s.tick(t0 + IDLE_TIMEOUT + Duration::from_millis(1));
        let seq = props_and_values(&closing);
        assert_eq!(
            seq,
            vec![("motion".to_string(), json!(false))],
            "idle close must be exactly motion=false, no transaction: {seq:?}"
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
    fn coalesced_samples_still_move_the_camera_by_the_full_amount() {
        let mut throttled = sess();
        open_to_focus(&mut throttled);
        let t0 = Instant::now();
        let n = 10u64;
        let mut throttled_emits = 0;
        for i in 0..n {
            let out = throttled.on_motion(
                DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
                t0 + Duration::from_millis(i),
            );
            throttled_emits += props_and_values(&out)
                .iter()
                .filter(|(name, _)| name == "view.affine")
                .count();
        }

        // Ground truth: the identical sequence of samples and timestamps, but with
        // emission never throttled. `on_motion` calls `examine.step` unconditionally
        // before ever consulting `min_emit_interval`, so the camera's state does not
        // depend on how often it was actually put on the wire — this is exactly what
        // "coalescing loses nothing" means in concrete terms.
        let mut unthrottled = sess();
        open_to_focus(&mut unthrottled);
        unthrottled.set_min_emit_interval(Duration::from_nanos(1));
        let mut unthrottled_emits = 0;
        for i in 0..n {
            let out = unthrottled.on_motion(
                DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
                t0 + Duration::from_millis(i),
            );
            unthrottled_emits += props_and_values(&out)
                .iter()
                .filter(|(name, _)| name == "view.affine")
                .count();
        }

        assert_eq!(
            unthrottled_emits, n as usize,
            "sanity: the un-throttled ground truth must emit every sample"
        );
        assert!(
            (1..=2).contains(&throttled_emits),
            "expected coalescing down to one or two emitted frames, got {throttled_emits}"
        );
        assert_eq!(
            throttled.examine().camera(),
            unthrottled.examine().camera(),
            "coalescing must not lose any motion"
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
        let t0 = Instant::now();
        stalled.on_motion(sample(), t0);
        let after_first_sample = stalled.examine().camera();
        // The stall: the next sample arrives 500 ms later, not the device's usual ~16 ms.
        stalled.on_motion(sample(), t0 + Duration::from_millis(500));
        let after_stall = stalled.examine().camera();

        let mut clamped_reference = sess();
        open_to_focus(&mut clamped_reference);
        let t1 = Instant::now();
        clamped_reference.on_motion(sample(), t1);
        clamped_reference.on_motion(sample(), t1 + Duration::from_millis(50));
        let reference = clamped_reference.examine().camera();

        assert_ne!(
            after_stall, after_first_sample,
            "the post-stall sample must still integrate something, not be dropped entirely"
        );
        assert_eq!(
            after_stall, reference,
            "a 500ms gap must integrate exactly as a 50ms gap would (MAX_INTEGRATION_DT), \
             never the real 500ms elapsed — a 10x-larger step is exactly the measured stutter"
        );
    }

    /// CRITICAL regression: a gesture that goes idle between two throttled emits must
    /// not drop its own tail. The last sample below lands inside `min_emit_interval`
    /// of the previous emit, so `on_motion` withholds its `view.affine` — but the
    /// camera has still moved, so the idle close must flush that final position
    /// before `motion=false`, not just send `motion=false` on its own.
    #[test]
    fn a_gesture_ending_mid_coalesce_flushes_its_final_position_before_motion_false() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();

        // First sample: always emits (fresh burst). Position after this alone.
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);
        let after_first_emit = s.examine().camera().position();

        // Second sample lands well inside `min_emit_interval` of the first emit, so
        // it must integrate but not emit — the camera moves again, but nothing new
        // is on the wire yet.
        let second = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t0 + Duration::from_millis(1),
        );
        assert!(
            props_and_values(&second)
                .iter()
                .all(|(name, _)| name != "view.affine"),
            "the throttled sample must not have emitted a view.affine: {second:?}"
        );
        let after_second_unsent = s.examine().camera().position();
        assert_ne!(
            after_second_unsent, after_first_emit,
            "sanity: the throttled sample must still have moved the camera"
        );

        // Idle out. The close must carry a view.affine reflecting the *second*
        // sample's motion, ahead of motion=false — otherwise that motion is lost.
        let closing = s.tick(t0 + IDLE_TIMEOUT + Duration::from_millis(2));
        let seq = props_and_values(&closing);
        let names: Vec<&str> = seq.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            vec!["transaction", "view.affine", "transaction", "motion"],
            "an unsent gesture tail must be flushed as one full frame before motion=false: {seq:?}"
        );
        assert_eq!(seq[3].1, json!(false), "motion must close false: {seq:?}");
        let rm = false; // `open_to_focus` registers the controller with rowMajorOrder=false.
        assert_eq!(
            matrix_from_value(&seq[1].1, rm).unwrap().position(),
            after_second_unsent,
            "the flushed frame must carry the camera's true final position, not the last-emitted one"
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
        // A mid-gesture disconnect must close with exactly motion=false and
        // must not leave (or emit) an unmatched transaction — each sample
        // already closed its own before the disconnect ever arrives.
        assert_eq!(
            seq,
            vec![("motion".to_string(), json!(false))],
            "disconnect close must be exactly motion=false, no dangling transaction: {seq:?}"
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
        // Far more than MAX_PENDING_CALLS worth of motion samples/updates.
        for i in 0..(MAX_PENDING_CALLS as u64 * 2) {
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
            5,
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
}
