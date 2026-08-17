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

/// How many tunnelled calls (`self:read` / `self:update`) may sit unanswered at
/// once. A client that goes quiet mid-session must not grow `Session::reads` or
/// `Correlator` without bound; past this many, the oldest is evicted.
const MAX_PENDING_CALLS: usize = 256;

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
    /// Insertion order of every call id issued via `issue_read`/`issue_update`, so
    /// the oldest can be evicted once too many are outstanding. See
    /// `MAX_PENDING_CALLS`.
    pending_order: VecDeque<String>,
    examine: Examine,
    session_id: String,
    moving: bool,
    last_motion: Option<Instant>,
    last_read_by_prop: HashMap<String, String>,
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
            last_read_by_prop: HashMap::new(),
        }
    }

    pub fn examine(&self) -> &Examine {
        &self.examine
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

    /// Remember an issued call id so an unanswered call cannot grow `reads` or
    /// `correlator` without bound. Past `MAX_PENDING_CALLS` outstanding, the oldest
    /// is evicted from both — `reads` directly, `correlator` via `fail`, which
    /// releases its (already-dropped) waiter.
    fn track_pending(&mut self, id: String) {
        self.pending_order.push_back(id);
        if self.pending_order.len() > MAX_PENDING_CALLS {
            if let Some(oldest) = self.pending_order.pop_front() {
                self.reads.remove(&oldest);
                self.correlator.fail(&oldest);
            }
        }
    }

    /// Issue a tunnelled `self:read` and remember what it was for.
    fn issue_read(&mut self, inst: InstanceId, prop: &str) -> Message {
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
        self.track_pending(id);
        msg
    }

    fn issue_update(&mut self, inst: InstanceId, prop: &str, value: Value) -> Message {
        let (id, _rx) = self.correlator.issue();
        let msg = event_for(inst, update_call(&id, prop, value));
        self.track_pending(id);
        msg
    }

    pub fn handle(&mut self, msg: Message) -> Vec<Message> {
        self.log.record(
            crate::protolog::Direction::Rx,
            &self.conn_id,
            &msg.encode(),
        );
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
    fn opening_burst(&mut self, inst: InstanceId) -> Vec<Message> {
        let mut out = Vec::new();
        out.push(self.issue_update(inst, "hit.selectionOnly", json!(false)));
        out.push(self.issue_update(inst, "settings.changed", json!(1)));
        out.push(self.issue_update(inst, "settings.changed", json!(2)));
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
                if let Some(m) = matrix_from_value(&value, rm) {
                    self.examine.set_camera(m);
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

    /// Feed one device event in. Returns the frames to publish.
    pub fn on_motion(&mut self, ev: DeviceEvent, now: Instant) -> Vec<Message> {
        let Some(inst) = self.objects.focused() else {
            return Vec::new();
        };

        let axes = match ev {
            DeviceEvent::Motion { x, y, z, rx, ry, rz } => Axes::from_raw(x, y, z, rx, ry, rz),
            DeviceEvent::Disconnected => {
                // Never leave the client believing motion is still in progress.
                return self.end_burst(inst);
            }
            _ => return Vec::new(),
        };

        if axes.is_zero() {
            return Vec::new();
        }

        let dt = self
            .last_motion
            .map(|t| now.saturating_duration_since(t).as_secs_f64())
            .filter(|d| *d > 0.0 && *d < 0.25)
            .unwrap_or(0.016);

        let Some(m) = self.examine.step(axes, dt) else {
            return Vec::new();
        };

        let mut out = Vec::new();
        if !self.moving {
            self.moving = true;
            out.push(self.issue_update(inst, "motion", json!(true)));
            out.push(self.issue_update(inst, "transaction", json!(1)));
        }
        self.last_motion = Some(now);

        let rm = self.row_major(inst);
        out.push(self.issue_update(inst, "view.affine", matrix_to_value(&m, rm)));

        for msg in &out {
            self.log
                .record(crate::protolog::Direction::Tx, &self.conn_id, &msg.encode());
        }
        out
    }

    /// Close a motion burst once the axes have been at rest long enough.
    pub fn tick(&mut self, now: Instant) -> Vec<Message> {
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
            Some(inst) => self.end_burst(inst),
            None => {
                self.moving = false;
                Vec::new()
            }
        }
    }

    fn end_burst(&mut self, inst: InstanceId) -> Vec<Message> {
        if !self.moving {
            return Vec::new();
        }
        self.moving = false;
        self.last_motion = None;
        let out = vec![
            self.issue_update(inst, "transaction", json!(0)),
            self.issue_update(inst, "motion", json!(false)),
        ];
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
        assert_eq!(
            props.iter().filter(|p| *p == "settings.changed").count(),
            2,
            "settings.changed is sent twice: {props:?}"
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

    #[test]
    fn motion_is_bracketed_by_start_and_a_transaction() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        let first = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t0,
        );
        let props: Vec<String> = first
            .iter()
            .filter_map(|m| match m {
                Message::Event { payload, .. } => Some(payload[4].as_str().unwrap().to_string()),
                _ => None,
            })
            .collect();
        assert_eq!(props.first().map(|s| s.as_str()), Some("motion"), "{props:?}");
        assert!(props.contains(&"transaction".to_string()), "{props:?}");
        assert!(props.contains(&"view.affine".to_string()), "{props:?}");

        // A second sample mid-burst must not re-announce motion.
        let second = s.on_motion(
            DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 },
            t0 + Duration::from_millis(16),
        );
        let props2: Vec<String> = second
            .iter()
            .filter_map(|m| match m {
                Message::Event { payload, .. } => Some(payload[4].as_str().unwrap().to_string()),
                _ => None,
            })
            .collect();
        assert!(!props2.contains(&"motion".to_string()), "re-announced: {props2:?}");
    }

    #[test]
    fn an_idle_period_closes_the_burst_exactly_once() {
        let mut s = sess();
        open_to_focus(&mut s);
        let t0 = Instant::now();
        s.on_motion(DeviceEvent::Motion { x: 350, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }, t0);

        assert!(s.tick(t0 + Duration::from_millis(50)).is_empty(), "closed too early");

        let closing = s.tick(t0 + IDLE_TIMEOUT + Duration::from_millis(1));
        let props: Vec<String> = closing
            .iter()
            .filter_map(|m| match m {
                Message::Event { payload, .. } => Some(payload[4].as_str().unwrap().to_string()),
                _ => None,
            })
            .collect();
        assert!(props.contains(&"motion".to_string()), "{props:?}");
        assert!(props.contains(&"transaction".to_string()), "{props:?}");

        assert!(
            s.tick(t0 + IDLE_TIMEOUT + Duration::from_secs(5)).is_empty(),
            "burst closed twice"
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
        let props: Vec<String> = out
            .iter()
            .filter_map(|m| match m {
                Message::Event { payload, .. } => Some(payload[4].as_str().unwrap().to_string()),
                _ => None,
            })
            .collect();
        assert!(props.contains(&"motion".to_string()), "motion left running: {props:?}");
    }

    /// A client that never answers a single tunnelled call must not let `reads`
    /// or `Correlator` grow without bound for the life of the connection. Drive
    /// well over `MAX_PENDING_CALLS` motion samples — each issuing at least one
    /// unanswered `self:update` — and confirm both stay capped.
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
}
