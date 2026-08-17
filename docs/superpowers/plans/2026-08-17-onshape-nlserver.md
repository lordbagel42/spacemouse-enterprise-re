# Onshape NLServer (Stage 1) Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build `smnld`, a Linux daemon that presents the same surface as 3Dconnexion's
3DxNLServer so an unmodified Chrome on `cad.onshape.com` connects to it, and drive the
Onshape camera from the SpaceMouse Enterprise's six axes.

**Architecture:** A new workspace crate `crates/nlserver` with eight modules — `cert`,
`discovery`, `wamp`, `objects`, `reverse`, `nav`, `device`, `protolog`. Only `discovery`,
`wamp` and `device` touch I/O; `nav` is pure math and `objects`/`reverse` are pure state
machines, so most of the system is testable without a browser or hardware. Chrome fetches a
discovery endpoint on `127.51.68.120:8181`, then opens a WAMP v1 WebSocket on 8182 over TLS
signed by a locally-generated, name-constrained CA.

**Tech Stack:** Rust 2021, tokio 1.53, rustls 0.23 + tokio-rustls 0.26, tokio-tungstenite
0.30, rcgen 0.14, serde/serde_json 1, clap 4, thiserror 2. Device I/O via the existing
`crates/spacemouse`.

**Spec:** [`docs/superpowers/specs/2026-08-17-onshape-nlserver-design.md`](../specs/2026-08-17-onshape-nlserver-design.md)

## Global Constraints

Every task's requirements implicitly include this section.

- **No browser modification.** No extension, no userscript, no `--ignore-certificate-errors`,
  no per-site flag. If a step seems to need one, the step is wrong.
- **Loopback address is `127.51.68.120`** — never `127.0.0.1`. Discovery port **8181**,
  WebSocket port **8182** by default.
- **WebSocket subprotocol is `wamp`** (WAMP version 1). `wamp.2.json` is inert on the real
  server and must not be built on. Path `/3dconnexion/3dmouse`, also accept `/`.
- **`connexion` is a JSON string; `instance` is a JSON integer.** They are separate Rust
  newtypes with no mutual `From`. `instance` fits `u32` (observed value `3050919113`).
- **Index 3 of a tunnelled call is the empty string `""`** in every observed frame. Emit it.
- **An unimplemented `self:read` property replies `null`, never `CALLERROR`.** Erroring makes
  the client give up.
- **`Access-Control-Allow-Origin` echoes the request `Origin`** — it is not an allowlist.
- **Platform is Arch Linux.** System trust anchors live in
  `/etc/ca-certificates/trust-source/anchors/` and are refreshed with `update-ca-trust`.
  Debian's `/usr/local/share/ca-certificates` + `update-ca-certificates` is wrong here.
  Chrome and Firefox read their own NSS databases regardless, so `certutil` against
  `~/.pki/nssdb` is always required as well.
- **The CA carries a critical X.509 name constraint** permitting only
  `IP:127.51.68.120/255.255.255.255` and `DNS:127.51.68.120`. The leaf SAN carries both the
  `IP:` and `DNS:` forms.
- **Private keys are written mode `0600`** under `$XDG_DATA_HOME/smnld/` (default
  `~/.local/share/smnld/`) and never leave the machine.
- **Navigation constants:** axis full scale `350.0`, deadzone `0.08`, response exponent
  `1.5`, translation gain `k_t = 0.5`, rotation gain `k_r = 1.5`, re-orthonormalise the
  rotation submatrix every `64` updates, motion-idle timeout `250 ms`.
- **Never panic on input from the wire.** Malformed frames are logged verbatim and answered
  with `CALLERROR` where a callId exists.
- **Commit after every task.** Do not push; `main` and feature branches are reviewed before
  pushing.

## File Structure

```
crates/nlserver/
  Cargo.toml
  src/
    lib.rs            re-exports; the crate root
    error.rs          Error enum, Result alias
    nav/
      mod.rs          re-exports Examine
      math.rs         Vec3, Mat4 — column-major camera-to-world affine
      shape.rs        deadzone + response curve over raw i16 axes
      examine.rs      the Examine integrator: orbit, pan, zoom, bracketing
    wamp/
      mod.rs          re-exports Message, Prefixes
      message.rs      the seven message types, encode/decode
      prefixes.rs     CURIE prefix table and resolution
    objects.rs        ConnexionId, InstanceId, ObjectStore, focus
    reverse.rs        tunnelled self:read / self:update, callId correlation
    protolog.rs       NDJSON frame capture
    cert/
      mod.rs          re-exports
      generate.rs     CA + leaf via rcgen
      stores.rs       NSS and system trust-store install/uninstall
    discovery.rs      GET /3dconnexion/nlproxy, CORS echo
    listen.rs         TLS listener, subprotocol negotiation, request routing
    device.rs         Source trait over crates/spacemouse EventStream
    session.rs        the driver: ties objects + reverse + nav + device together
    bin/
      smnld.rs        CLI: setup / serve / status
```

Files that change together live together: `nav/` is one unit with three files because the
math, the input shaping and the integrator are edited as a set; `cert/` splits generation
from store manipulation because the first is pure and testable and the second shells out.

---

### Task 1: Crate scaffold and the `nav` math core

**Files:**
- Create: `crates/nlserver/Cargo.toml`
- Create: `crates/nlserver/src/lib.rs`
- Create: `crates/nlserver/src/error.rs`
- Create: `crates/nlserver/src/nav/mod.rs`
- Create: `crates/nlserver/src/nav/math.rs`
- Modify: `Cargo.toml` (workspace members)

**Interfaces:**
- Consumes: nothing.
- Produces: `nav::math::{Vec3, Mat4}`. `Vec3::new(f64,f64,f64)`, `Vec3::length(&self)->f64`,
  `Vec3::sub(self,Vec3)->Vec3`, `Vec3::add(self,Vec3)->Vec3`, `Vec3::scale(self,f64)->Vec3`.
  `Mat4::identity()->Mat4`, `Mat4::from_cols(&[f64;16])->Mat4`, `Mat4::as_slice(&self)->&[f64;16]`,
  `Mat4::position(&self)->Vec3`, `Mat4::set_position(&mut self, Vec3)`,
  `Mat4::rot_mul(&self, Vec3)->Vec3`, `Mat4::rot_transpose_mul(&self, Vec3)->Vec3`,
  `Mat4::rot_compose(&self, &Mat4)->Mat4`, `Mat4::from_axis_angle(Vec3, f64)->Mat4`,
  `Mat4::is_finite(&self)->bool`, `Mat4::orthonormalise(&mut self)`.

**Layout note for the implementer:** `Mat4` stores 16 `f64` in **column-major** order —
element at row `r`, column `c` lives at index `c * 4 + r`. Columns 0, 1, 2 are the camera's
right, up and back axes expressed in world space; column 3 is the camera position. This is
the camera-to-world affine. Row-major serialisation is handled at the wire boundary in a
later task and `nav` never sees that flag.

- [ ] **Step 1: Create the crate and register it in the workspace**

```bash
mkdir -p crates/nlserver/src/nav
```

`crates/nlserver/Cargo.toml`:

```toml
[package]
name = "nlserver"
version = "0.1.0"
edition.workspace = true
license.workspace = true
description = "Local 3DxNLServer reimplementation: drives Onshape from a SpaceMouse Enterprise"

[dependencies]
thiserror = "2"

[[bin]]
name = "smnld"
path = "src/bin/smnld.rs"
```

Add to the root `Cargo.toml` members list so it reads:

```toml
[workspace]
resolver = "2"
members = ["crates/spacemouse", "crates/nlserver"]
```

Note: the `[[bin]]` section refers to a file created in Task 14. Until then, build and test
with `cargo test -p nlserver --lib` so the missing binary does not fail the build. Create a
placeholder now so `cargo build` also works:

```bash
mkdir -p crates/nlserver/src/bin
printf 'fn main() {\n    eprintln!("smnld: not yet implemented");\n}\n' > crates/nlserver/src/bin/smnld.rs
```

- [ ] **Step 2: Write the failing test**

`crates/nlserver/src/nav/math.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_leaves_a_vector_alone() {
        let m = Mat4::identity();
        let v = Vec3::new(1.0, 2.0, 3.0);
        let out = m.rot_mul(v);
        assert!((out.x - 1.0).abs() < 1e-12);
        assert!((out.y - 2.0).abs() < 1e-12);
        assert!((out.z - 3.0).abs() < 1e-12);
    }

    #[test]
    fn quarter_turn_about_z_maps_x_to_y() {
        let r = Mat4::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), std::f64::consts::FRAC_PI_2);
        let out = r.rot_mul(Vec3::new(1.0, 0.0, 0.0));
        assert!(out.x.abs() < 1e-12, "x was {}", out.x);
        assert!((out.y - 1.0).abs() < 1e-12, "y was {}", out.y);
    }

    #[test]
    fn position_is_the_fourth_column() {
        let mut m = Mat4::identity();
        m.set_position(Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(m.as_slice()[12], 4.0);
        assert_eq!(m.as_slice()[13], 5.0);
        assert_eq!(m.as_slice()[14], 6.0);
        let p = m.position();
        assert_eq!((p.x, p.y, p.z), (4.0, 5.0, 6.0));
    }

    #[test]
    fn transpose_undoes_the_rotation() {
        let r = Mat4::from_axis_angle(Vec3::new(0.3, 0.5, 0.8), 0.7);
        let v = Vec3::new(1.0, -2.0, 3.0);
        let back = r.rot_transpose_mul(r.rot_mul(v));
        assert!((back.x - v.x).abs() < 1e-12);
        assert!((back.y - v.y).abs() < 1e-12);
        assert!((back.z - v.z).abs() < 1e-12);
    }

    #[test]
    fn orthonormalise_repairs_drift() {
        let mut m = Mat4::identity();
        // Nudge a column off-axis and off-length.
        m.0[0] = 1.02;
        m.0[1] = 0.03;
        m.orthonormalise();
        let c0 = Vec3::new(m.0[0], m.0[1], m.0[2]);
        let c1 = Vec3::new(m.0[4], m.0[5], m.0[6]);
        assert!((c0.length() - 1.0).abs() < 1e-12, "len {}", c0.length());
        let dot = c0.x * c1.x + c0.y * c1.y + c0.z * c1.z;
        assert!(dot.abs() < 1e-12, "dot {dot}");
    }

    #[test]
    fn is_finite_rejects_nan() {
        let mut m = Mat4::identity();
        assert!(m.is_finite());
        m.0[5] = f64::NAN;
        assert!(!m.is_finite());
    }
}
```

- [ ] **Step 3: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib nav::math`
Expected: FAIL — `cannot find type Mat4 in this scope` / module not declared.

- [ ] **Step 4: Write the implementation**

Prepend to `crates/nlserver/src/nav/math.rs`:

```rust
/// A 3-vector in world or camera space.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vec3 {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    pub fn zero() -> Self {
        Self::new(0.0, 0.0, 0.0)
    }

    pub fn length(&self) -> f64 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    pub fn sub(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }

    pub fn scale(self, k: f64) -> Vec3 {
        Vec3::new(self.x * k, self.y * k, self.z * k)
    }

    pub fn dot(self, o: Vec3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }

    pub fn cross(self, o: Vec3) -> Vec3 {
        Vec3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }

    pub fn normalised(self) -> Vec3 {
        let l = self.length();
        if l == 0.0 {
            self
        } else {
            self.scale(1.0 / l)
        }
    }
}

/// A 4x4 affine, **column-major**: row `r`, column `c` is at index `c * 4 + r`.
///
/// Columns 0..2 are the camera's right, up and back axes in world space; column 3 is
/// the camera position. This is the camera-to-world transform that `view.affine`
/// carries on the wire.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [f64; 16]);

impl Mat4 {
    pub fn identity() -> Self {
        let mut m = [0.0; 16];
        m[0] = 1.0;
        m[5] = 1.0;
        m[10] = 1.0;
        m[15] = 1.0;
        Mat4(m)
    }

    pub fn from_cols(v: &[f64; 16]) -> Self {
        Mat4(*v)
    }

    pub fn as_slice(&self) -> &[f64; 16] {
        &self.0
    }

    pub fn position(&self) -> Vec3 {
        Vec3::new(self.0[12], self.0[13], self.0[14])
    }

    pub fn set_position(&mut self, p: Vec3) {
        self.0[12] = p.x;
        self.0[13] = p.y;
        self.0[14] = p.z;
    }

    fn col(&self, c: usize) -> Vec3 {
        Vec3::new(self.0[c * 4], self.0[c * 4 + 1], self.0[c * 4 + 2])
    }

    fn set_col(&mut self, c: usize, v: Vec3) {
        self.0[c * 4] = v.x;
        self.0[c * 4 + 1] = v.y;
        self.0[c * 4 + 2] = v.z;
    }

    /// R * v, using only the rotation submatrix.
    pub fn rot_mul(&self, v: Vec3) -> Vec3 {
        let (a, b, c) = (self.col(0), self.col(1), self.col(2));
        Vec3::new(
            a.x * v.x + b.x * v.y + c.x * v.z,
            a.y * v.x + b.y * v.y + c.y * v.z,
            a.z * v.x + b.z * v.y + c.z * v.z,
        )
    }

    /// Rᵀ * v. For an orthonormal R this is the inverse rotation.
    pub fn rot_transpose_mul(&self, v: Vec3) -> Vec3 {
        Vec3::new(self.col(0).dot(v), self.col(1).dot(v), self.col(2).dot(v))
    }

    /// self.R * other.R, position taken from `self`.
    pub fn rot_compose(&self, other: &Mat4) -> Mat4 {
        let mut out = *self;
        for c in 0..3 {
            out.set_col(c, self.rot_mul(other.col(c)));
        }
        out
    }

    /// Right-handed rotation of `angle` radians about `axis`, Rodrigues form.
    pub fn from_axis_angle(axis: Vec3, angle: f64) -> Mat4 {
        let a = axis.normalised();
        let (s, c) = (angle.sin(), angle.cos());
        let t = 1.0 - c;
        let mut m = Mat4::identity();
        // Column 0
        m.0[0] = t * a.x * a.x + c;
        m.0[1] = t * a.x * a.y + s * a.z;
        m.0[2] = t * a.x * a.z - s * a.y;
        // Column 1
        m.0[4] = t * a.x * a.y - s * a.z;
        m.0[5] = t * a.y * a.y + c;
        m.0[6] = t * a.y * a.z + s * a.x;
        // Column 2
        m.0[8] = t * a.x * a.z + s * a.y;
        m.0[9] = t * a.y * a.z - s * a.x;
        m.0[10] = t * a.z * a.z + c;
        m
    }

    pub fn is_finite(&self) -> bool {
        self.0.iter().all(|v| v.is_finite())
    }

    /// Modified Gram-Schmidt over the three rotation columns. Bounds drift that
    /// accumulates over a long session of incremental rotations.
    pub fn orthonormalise(&mut self) {
        let c0 = self.col(0).normalised();
        let mut c1 = self.col(1);
        c1 = c1.sub(c0.scale(c0.dot(c1))).normalised();
        let c2 = c0.cross(c1);
        self.set_col(0, c0);
        self.set_col(1, c1);
        self.set_col(2, c2);
    }
}
```

`crates/nlserver/src/nav/mod.rs`:

```rust
pub mod math;

pub use math::{Mat4, Vec3};
```

`crates/nlserver/src/error.rs`:

```rust
/// Every failure `nlserver` can produce.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
    #[error("device: {0}")]
    Device(String),
    #[error("protocol: {0}")]
    Protocol(String),
    #[error("certificate: {0}")]
    Cert(String),
    #[error("trust store: {0}")]
    TrustStore(String),
}

pub type Result<T> = std::result::Result<T, Error>;
```

`crates/nlserver/src/lib.rs`:

```rust
pub mod error;
pub mod nav;

pub use error::{Error, Result};

/// The loopback address 3DxWare uses. The last three octets are ASCII '3', 'D', 'x'.
pub const NL_ADDR: [u8; 4] = [127, 51, 68, 120];
/// Dotted form, needed wherever an address is spelled as text.
pub const NL_ADDR_STR: &str = "127.51.68.120";
/// The well-known discovery port. Fixed: the client asks here first.
pub const DISCOVERY_PORT: u16 = 8181;
/// Default WebSocket port. Configurable; discovery advertises whatever is configured.
pub const DEFAULT_WS_PORT: u16 = 8182;
```

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib nav::math`
Expected: PASS, 6 tests.

- [ ] **Step 6: Commit**

```bash
git add Cargo.toml crates/nlserver
git commit -m "feat(nlserver): crate scaffold and the nav math core"
```

---

### Task 2: Input shaping — deadzone and response curve

**Files:**
- Create: `crates/nlserver/src/nav/shape.rs`
- Modify: `crates/nlserver/src/nav/mod.rs`

**Interfaces:**
- Consumes: nothing from earlier tasks.
- Produces: `nav::shape::{AXIS_FULL_SCALE, DEADZONE, RESPONSE_EXP, shape_axis}`.
  `shape_axis(raw: i16) -> f64` returns a value in `[-1.0, 1.0]`.

**Why this is its own unit:** the feel of the device lives here, and it is the one piece a
user is most likely to want to retune. Keeping it pure and separately tested means retuning
never risks the matrix math.

- [ ] **Step 1: Write the failing test**

`crates/nlserver/src/nav/shape.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centre_is_dead() {
        assert_eq!(shape_axis(0), 0.0);
    }

    #[test]
    fn inside_the_deadzone_is_dead() {
        // 8% of 350 is 28 counts; 20 is comfortably inside.
        assert_eq!(shape_axis(20), 0.0);
        assert_eq!(shape_axis(-20), 0.0);
    }

    #[test]
    fn full_deflection_is_unity() {
        assert!((shape_axis(350) - 1.0).abs() < 1e-12);
        assert!((shape_axis(-350) + 1.0).abs() < 1e-12);
    }

    #[test]
    fn beyond_full_scale_clamps() {
        assert!((shape_axis(1400) - 1.0).abs() < 1e-12);
        assert!((shape_axis(-1400) + 1.0).abs() < 1e-12);
    }

    #[test]
    fn response_is_monotonic_and_sign_preserving() {
        let mut prev = 0.0;
        for raw in 29..=350 {
            let v = shape_axis(raw);
            assert!(v > 0.0, "raw {raw} gave {v}");
            assert!(v >= prev, "not monotonic at {raw}: {prev} then {v}");
            prev = v;
        }
        for raw in 29..=350 {
            assert!((shape_axis(-raw) + shape_axis(raw)).abs() < 1e-12);
        }
    }

    #[test]
    fn the_curve_is_gentler_than_linear_near_centre() {
        // Half deflection should give appreciably less than half output, which is
        // the whole point of the exponent.
        let half = shape_axis(175);
        assert!(half < 0.5, "half deflection gave {half}");
    }
}
```

- [ ] **Step 2: Run the test to verify it fails**

Run: `cargo test -p nlserver --lib nav::shape`
Expected: FAIL — `cannot find function shape_axis`.

- [ ] **Step 3: Write the implementation**

Prepend to `crates/nlserver/src/nav/shape.rs`:

```rust
/// Logical full-scale of one axis, from the HID descriptor: -350 ..= +350.
pub const AXIS_FULL_SCALE: f64 = 350.0;
/// Fraction of full scale treated as centre. The cap does not return to exactly zero.
pub const DEADZONE: f64 = 0.08;
/// Above 1.0 this gives finer control near centre and full authority at the stops.
pub const RESPONSE_EXP: f64 = 1.5;

/// Map one raw axis count to `[-1.0, 1.0]`, with a deadzone and an expo curve.
///
/// Values beyond full scale clamp rather than overshoot: the physical range is
/// -1400..1400 even though the logical range is -350..350, so a hard shove would
/// otherwise produce four times the intended speed.
pub fn shape_axis(raw: i16) -> f64 {
    let n = (raw as f64 / AXIS_FULL_SCALE).clamp(-1.0, 1.0);
    let a = n.abs();
    if a <= DEADZONE {
        return 0.0;
    }
    let t = (a - DEADZONE) / (1.0 - DEADZONE);
    n.signum() * t.powf(RESPONSE_EXP)
}
```

Update `crates/nlserver/src/nav/mod.rs`:

```rust
pub mod math;
pub mod shape;

pub use math::{Mat4, Vec3};
pub use shape::shape_axis;
```

- [ ] **Step 4: Run the test to verify it passes**

Run: `cargo test -p nlserver --lib nav::shape`
Expected: PASS, 6 tests.

- [ ] **Step 5: Commit**

```bash
git add crates/nlserver/src/nav
git commit -m "feat(nlserver): axis deadzone and response curve"
```

---

### Task 3: The Examine integrator

**Files:**
- Create: `crates/nlserver/src/nav/examine.rs`
- Modify: `crates/nlserver/src/nav/mod.rs`

**Interfaces:**
- Consumes: `nav::math::{Mat4, Vec3}` (Task 1), `nav::shape::shape_axis` (Task 2).
- Produces: `nav::examine::{Examine, Axes, Scene}`.
  - `Axes { tx: f64, ty: f64, tz: f64, rx: f64, ry: f64, rz: f64 }` with
    `Axes::from_raw(x: i16, y: i16, z: i16, rx: i16, ry: i16, rz: i16) -> Axes` and
    `Axes::is_zero(&self) -> bool`.
  - `Scene { pivot: Vec3, diagonal: f64 }` with `Scene::new(pivot: Vec3, diagonal: f64)`
    and `Scene::default()` giving pivot at origin, diagonal `1.0`.
  - `Examine::new() -> Examine`, `Examine::set_scene(&mut self, Scene)`,
    `Examine::camera(&self) -> Mat4`, `Examine::set_camera(&mut self, Mat4)`,
    `Examine::step(&mut self, axes: Axes, dt: f64) -> Option<Mat4>` returning `Some` only
    when the camera actually moved, `Examine::K_T` / `Examine::K_R` gains.

**The maths, restated for the implementer.** Given rotation submatrix `R`, position `pos`,
pivot `p`:

```
ΔR       = composed axis-angle rotations of (w * dt), expressed in the camera frame
ΔR_world = R * ΔR * Rᵀ
pos'     = p + ΔR_world * (pos - p)
R'       = R * ΔR
pos'    += R' * (v * dt)
```

Rotating the pivot offset by a *world-frame* rotation is what makes the distance to the
pivot exactly invariant — that is the property test, and getting the frames the wrong way
round is the classic bug here. Translation is applied after rotation and in the **new**
camera frame so panning tracks the view the user is now looking at.

- [ ] **Step 1: Write the failing test**

`crates/nlserver/src/nav/examine.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    fn camera_at(z: f64) -> Mat4 {
        let mut m = Mat4::identity();
        m.set_position(Vec3::new(0.0, 0.0, z));
        m
    }

    fn rot_only(rx: f64, ry: f64, rz: f64) -> Axes {
        Axes { tx: 0.0, ty: 0.0, tz: 0.0, rx, ry, rz }
    }

    #[test]
    fn zero_input_does_not_move_the_camera() {
        let mut e = Examine::new();
        e.set_camera(camera_at(10.0));
        assert_eq!(e.step(Axes::default(), 0.016), None);
    }

    #[test]
    fn orbit_preserves_distance_to_the_pivot() {
        let mut e = Examine::new();
        e.set_scene(Scene::new(Vec3::zero(), 4.0));
        e.set_camera(camera_at(10.0));
        let before = e.camera().position().sub(Vec3::zero()).length();
        for _ in 0..200 {
            e.step(rot_only(0.4, -0.3, 0.15), 0.016);
        }
        let after = e.camera().position().sub(Vec3::zero()).length();
        assert!((before - after).abs() < 1e-9, "{before} became {after}");
    }

    #[test]
    fn zoom_introduces_no_rotation() {
        let mut e = Examine::new();
        e.set_scene(Scene::new(Vec3::zero(), 4.0));
        e.set_camera(camera_at(10.0));
        let before = *e.camera().as_slice();
        for _ in 0..50 {
            e.step(Axes { tz: 0.6, ..Default::default() }, 0.016);
        }
        let after = *e.camera().as_slice();
        // The 3x3 rotation block is untouched; only the position column moved.
        for c in 0..3 {
            for r in 0..3 {
                let i = c * 4 + r;
                assert!((before[i] - after[i]).abs() < 1e-12, "rotation changed at {i}");
            }
        }
        assert!((before[14] - after[14]).abs() > 1e-6, "camera did not move");
    }

    #[test]
    fn rotation_stays_orthonormal_over_a_long_session() {
        let mut e = Examine::new();
        e.set_scene(Scene::new(Vec3::zero(), 4.0));
        e.set_camera(camera_at(10.0));
        for i in 0..10_000 {
            let k = i as f64 * 0.001;
            e.step(rot_only(k.sin(), k.cos(), (k * 0.5).sin()), 0.016);
        }
        let m = e.camera();
        let c0 = Vec3::new(m.as_slice()[0], m.as_slice()[1], m.as_slice()[2]);
        let c1 = Vec3::new(m.as_slice()[4], m.as_slice()[5], m.as_slice()[6]);
        assert!((c0.length() - 1.0).abs() < 1e-9, "column 0 length {}", c0.length());
        assert!(c0.dot(c1).abs() < 1e-9, "columns not perpendicular: {}", c0.dot(c1));
    }

    #[test]
    fn translation_speed_scales_with_the_scene() {
        let run = |diagonal: f64| {
            let mut e = Examine::new();
            e.set_scene(Scene::new(Vec3::zero(), diagonal));
            e.set_camera(camera_at(10.0));
            e.step(Axes { tx: 1.0, ..Default::default() }, 1.0);
            e.camera().position().x
        };
        let small = run(1.0);
        let big = run(100.0);
        assert!((big / small - 100.0).abs() < 1e-6, "{small} vs {big}");
    }

    #[test]
    fn a_non_finite_result_is_rejected_and_the_camera_survives() {
        let mut e = Examine::new();
        e.set_scene(Scene::new(Vec3::zero(), 4.0));
        e.set_camera(camera_at(10.0));
        let good = e.camera();
        assert_eq!(e.step(Axes { tx: f64::NAN, ..Default::default() }, 0.016), None);
        assert_eq!(e.camera(), good, "a NaN axis corrupted the camera");
    }

    #[test]
    fn from_raw_applies_the_deadzone() {
        let a = Axes::from_raw(10, 0, 0, 0, 0, 0);
        assert!(a.is_zero());
        let b = Axes::from_raw(350, 0, 0, 0, 0, 0);
        assert!(!b.is_zero());
        assert!((b.tx - 1.0).abs() < 1e-12);
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib nav::examine`
Expected: FAIL — `cannot find type Examine in this scope`.

- [ ] **Step 3: Write the implementation**

Prepend to `crates/nlserver/src/nav/examine.rs`:

```rust
use crate::nav::math::{Mat4, Vec3};
use crate::nav::shape::shape_axis;

/// Six normalised axes, already deadzoned and curved.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Axes {
    pub tx: f64,
    pub ty: f64,
    pub tz: f64,
    pub rx: f64,
    pub ry: f64,
    pub rz: f64,
}

impl Axes {
    /// Shape six raw device counts into normalised axes.
    pub fn from_raw(x: i16, y: i16, z: i16, rx: i16, ry: i16, rz: i16) -> Self {
        Self {
            tx: shape_axis(x),
            ty: shape_axis(y),
            tz: shape_axis(z),
            rx: shape_axis(rx),
            ry: shape_axis(ry),
            rz: shape_axis(rz),
        }
    }

    pub fn is_zero(&self) -> bool {
        self.tx == 0.0
            && self.ty == 0.0
            && self.tz == 0.0
            && self.rx == 0.0
            && self.ry == 0.0
            && self.rz == 0.0
    }

    fn is_finite(&self) -> bool {
        [self.tx, self.ty, self.tz, self.rx, self.ry, self.rz]
            .iter()
            .all(|v| v.is_finite())
    }
}

/// What the camera is looking at, and how big it is.
///
/// `diagonal` scales translation so a bracket and a full assembly both feel right;
/// rotation is scale-free and deliberately not scaled by it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scene {
    pub pivot: Vec3,
    pub diagonal: f64,
}

impl Scene {
    pub fn new(pivot: Vec3, diagonal: f64) -> Self {
        Self {
            pivot,
            diagonal: if diagonal.is_finite() && diagonal > 0.0 {
                diagonal
            } else {
                1.0
            },
        }
    }
}

impl Default for Scene {
    fn default() -> Self {
        Self::new(Vec3::zero(), 1.0)
    }
}

/// The Examine navigation model: orbit about a pivot, pan and zoom in camera frame.
#[derive(Debug, Clone)]
pub struct Examine {
    camera: Mat4,
    scene: Scene,
    since_orthonormalise: u32,
}

impl Examine {
    /// Translation gain, in scene-diagonals per second at full deflection.
    pub const K_T: f64 = 0.5;
    /// Rotation gain, in radians per second at full deflection.
    pub const K_R: f64 = 1.5;
    /// Re-orthonormalise this often to bound accumulated drift.
    const ORTHONORMALISE_EVERY: u32 = 64;

    pub fn new() -> Self {
        Self {
            camera: Mat4::identity(),
            scene: Scene::default(),
            since_orthonormalise: 0,
        }
    }

    pub fn camera(&self) -> Mat4 {
        self.camera
    }

    pub fn set_camera(&mut self, m: Mat4) {
        if m.is_finite() {
            self.camera = m;
        }
    }

    pub fn set_scene(&mut self, s: Scene) {
        self.scene = s;
    }

    pub fn scene(&self) -> Scene {
        self.scene
    }

    /// Advance the camera by `dt` seconds of `axes`.
    ///
    /// Returns `None` when nothing moved — zero input, a non-finite axis, or a result
    /// that came out non-finite. Returning `None` rather than an unchanged matrix is
    /// what lets the caller avoid publishing a no-op `view.affine` to the client.
    pub fn step(&mut self, axes: Axes, dt: f64) -> Option<Mat4> {
        if axes.is_zero() || !axes.is_finite() || !dt.is_finite() || dt <= 0.0 {
            return None;
        }

        let r = self.camera;
        let pos = r.position();
        let p = self.scene.pivot;

        // --- rotation, composed in the camera frame ---
        let w = Vec3::new(axes.rx, axes.ry, axes.rz).scale(Self::K_R * dt);
        let mut d_r = Mat4::identity();
        if w.x != 0.0 {
            d_r = d_r.rot_compose(&Mat4::from_axis_angle(Vec3::new(1.0, 0.0, 0.0), w.x));
        }
        if w.y != 0.0 {
            d_r = d_r.rot_compose(&Mat4::from_axis_angle(Vec3::new(0.0, 1.0, 0.0), w.y));
        }
        if w.z != 0.0 {
            d_r = d_r.rot_compose(&Mat4::from_axis_angle(Vec3::new(0.0, 0.0, 1.0), w.z));
        }

        // R' = R * ΔR
        let mut next = r.rot_compose(&d_r);

        // pos' = p + (R ΔR Rᵀ)(pos - p). Expressed without forming the world
        // rotation explicitly: take the offset into camera frame, rotate, push back
        // out through the NEW frame.
        let offset_cam = r.rot_transpose_mul(pos.sub(p));
        let rotated = next.rot_mul(offset_cam);
        let mut new_pos = p.add(rotated);

        // --- translation, in the new camera frame ---
        let v = Vec3::new(axes.tx, axes.ty, axes.tz).scale(Self::K_T * self.scene.diagonal * dt);
        new_pos = new_pos.add(next.rot_mul(v));
        next.set_position(new_pos);

        if !next.is_finite() {
            return None;
        }

        self.since_orthonormalise += 1;
        if self.since_orthonormalise >= Self::ORTHONORMALISE_EVERY {
            next.orthonormalise();
            self.since_orthonormalise = 0;
        }

        self.camera = next;
        Some(next)
    }
}

impl Default for Examine {
    fn default() -> Self {
        Self::new()
    }
}
```

Update `crates/nlserver/src/nav/mod.rs`:

```rust
pub mod examine;
pub mod math;
pub mod shape;

pub use examine::{Axes, Examine, Scene};
pub use math::{Mat4, Vec3};
pub use shape::shape_axis;
```

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib nav`
Expected: PASS, all `nav` tests (6 math + 6 shape + 7 examine = 19).

- [ ] **Step 5: Commit**

```bash
git add crates/nlserver/src/nav
git commit -m "feat(nlserver): the Examine navigation model"
```

---

### Task 4: WAMP v1 message codec and prefix table

**Files:**
- Create: `crates/nlserver/src/wamp/mod.rs`
- Create: `crates/nlserver/src/wamp/message.rs`
- Create: `crates/nlserver/src/wamp/prefixes.rs`
- Modify: `crates/nlserver/Cargo.toml` (add serde_json)
- Modify: `crates/nlserver/src/lib.rs`

**Interfaces:**
- Consumes: `crate::error::{Error, Result}` (Task 1).
- Produces: `wamp::message::Message` with variants `Welcome`, `Prefix`, `Call`,
  `CallResult`, `CallError`, `Subscribe`, `Event`; `Message::encode(&self) -> serde_json::Value`
  and `Message::decode(&serde_json::Value) -> Result<Message>`.
  `wamp::prefixes::Prefixes` with `new()`, `set(&mut self, &str, &str)`,
  `resolve(&self, &str) -> String`, `get(&self, &str) -> Option<&str>`.

**Wire reference (from the protocol doc §3):** frames are JSON arrays whose first element
is the message type — `0` WELCOME, `1` PREFIX, `2` CALL, `3` CALLRESULT, `4` CALLERROR,
`5` SUBSCRIBE, `8` EVENT. `callId` is a client-chosen opaque **string** and is echoed
verbatim.

- [ ] **Step 1: Add the dependency**

In `crates/nlserver/Cargo.toml`, the `[dependencies]` section becomes:

```toml
[dependencies]
serde_json = "1"
thiserror = "2"
```

- [ ] **Step 2: Write the failing tests**

`crates/nlserver/src/wamp/message.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn welcome_matches_the_observed_frame() {
        let m = Message::Welcome {
            session_id: "bS5p2X8gs7B4Bv5f".into(),
            protocol: 1,
            ident: "Nl-Proxy v1.5.0.21893".into(),
        };
        assert_eq!(
            m.encode(),
            json!([0, "bS5p2X8gs7B4Bv5f", 1, "Nl-Proxy v1.5.0.21893"])
        );
    }

    #[test]
    fn decodes_the_three_real_prefix_frames() {
        for (p, u) in [
            ("3dx_rpc", "wss://127.51.68.120/3dconnexion#"),
            ("3dconnexion", "wss://127.51.68.120/3dconnexion"),
            ("self", "https://cad.onshape.com/documents/d/w/e"),
        ] {
            let v = json!([1, p, u]);
            match Message::decode(&v).unwrap() {
                Message::Prefix { prefix, uri } => {
                    assert_eq!(prefix, p);
                    assert_eq!(uri, u);
                }
                other => panic!("wrong variant: {other:?}"),
            }
        }
    }

    #[test]
    fn decodes_the_create_3dmouse_call_with_a_bare_version_string() {
        let v = json!([2, "c1", "3dx_rpc:create", "3dconnexion:3dmouse", "1.0"]);
        match Message::decode(&v).unwrap() {
            Message::Call { call_id, proc_uri, args } => {
                assert_eq!(call_id, "c1");
                assert_eq!(proc_uri, "3dx_rpc:create");
                assert_eq!(args, vec![json!("3dconnexion:3dmouse"), json!("1.0")]);
            }
            other => panic!("wrong variant: {other:?}"),
        }
    }

    #[test]
    fn decodes_the_create_3dcontroller_call_with_an_options_object() {
        let v = json!([2, "c2", "3dx_rpc:create", "3dconnexion:3dcontroller",
                       "q4DZOztF3vkeiEEa",
                       {"version": 1.0, "name": "probe", "rowMajorOrder": false}]);
        match Message::decode(&v).unwrap() {
            Message::Call { args, .. } => {
                assert_eq!(args.len(), 3);
                assert_eq!(args[2]["rowMajorOrder"], json!(false));
            }
            other => panic!("wrong variant: {other:?}"),
        }
    }

    #[test]
    fn call_result_round_trips() {
        let m = Message::CallResult {
            call_id: "c2".into(),
            result: json!({"instance": 3050919113u32}),
        };
        let back = Message::decode(&m.encode()).unwrap();
        assert_eq!(back, m);
    }

    #[test]
    fn call_error_matches_the_documented_shape() {
        let m = Message::CallError {
            call_id: "x1".into(),
            error_uri: "self:read#generic".into(),
            desc: "view.bogus unknown property".into(),
        };
        assert_eq!(
            m.encode(),
            json!([4, "x1", "self:read#generic", "view.bogus unknown property"])
        );
    }

    #[test]
    fn subscribe_carries_the_instance_scoped_topic() {
        let v = json!([5, "3dconnexion:3dcontroller/3050919113"]);
        match Message::decode(&v).unwrap() {
            Message::Subscribe { topic } => {
                assert_eq!(topic, "3dconnexion:3dcontroller/3050919113")
            }
            other => panic!("wrong variant: {other:?}"),
        }
    }

    #[test]
    fn event_wraps_a_tunnelled_call_verbatim() {
        let inner = json!([2, "uT8n196oDhJJuJPG", "self:update", "", "hit.selectionOnly", false]);
        let m = Message::Event {
            topic: "3dconnexion:3dcontroller/3050919113".into(),
            payload: inner.clone(),
        };
        let encoded = m.encode();
        assert_eq!(encoded[0], json!(8));
        assert_eq!(encoded[2], inner);
    }

    #[test]
    fn a_non_array_frame_is_an_error_not_a_panic() {
        assert!(Message::decode(&json!({"hello": "world"})).is_err());
        assert!(Message::decode(&json!([])).is_err());
        assert!(Message::decode(&json!([99, "x"])).is_err());
        assert!(Message::decode(&json!([2])).is_err());
    }
}
```

`crates/nlserver/src/wamp/prefixes.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_a_curie_against_a_registered_prefix() {
        let mut p = Prefixes::new();
        p.set("3dx_rpc", "wss://127.51.68.120/3dconnexion#");
        assert_eq!(
            p.resolve("3dx_rpc:create"),
            "wss://127.51.68.120/3dconnexion#create"
        );
    }

    #[test]
    fn expands_an_instance_scoped_topic() {
        let mut p = Prefixes::new();
        p.set("3dconnexion", "wss://127.51.68.120/3dconnexion");
        assert_eq!(
            p.resolve("3dconnexion:3dcontroller/305"),
            "wss://127.51.68.120/3dconnexion3dcontroller/305"
        );
    }

    #[test]
    fn an_unregistered_prefix_passes_through_unchanged() {
        let p = Prefixes::new();
        assert_eq!(p.resolve("self:update"), "self:update");
    }

    #[test]
    fn an_absolute_uri_is_not_mangled() {
        let mut p = Prefixes::new();
        p.set("wss", "should-never-be-used");
        assert_eq!(
            p.resolve("wss://cad.onshape.com/x"),
            "wss://cad.onshape.com/x"
        );
    }

    #[test]
    fn self_is_per_session_and_readable_back() {
        let mut p = Prefixes::new();
        p.set("self", "https://cad.onshape.com/documents/a/w/b/e/c");
        assert_eq!(p.get("self"), Some("https://cad.onshape.com/documents/a/w/b/e/c"));
        assert_eq!(p.get("nope"), None);
    }
}
```

- [ ] **Step 3: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib wamp`
Expected: FAIL — module `wamp` not declared.

- [ ] **Step 4: Write the implementation**

Prepend to `crates/nlserver/src/wamp/prefixes.rs`:

```rust
use std::collections::HashMap;

/// The CURIE prefix table a client declares with PREFIX frames.
///
/// Per-connection, never global: `self:` expands to the page's own URL, so two
/// Onshape tabs have different tables.
#[derive(Debug, Default, Clone)]
pub struct Prefixes(HashMap<String, String>);

impl Prefixes {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, prefix: &str, uri: &str) {
        self.0.insert(prefix.to_string(), uri.to_string());
    }

    pub fn get(&self, prefix: &str) -> Option<&str> {
        self.0.get(prefix).map(|s| s.as_str())
    }

    /// Expand `prefix:suffix` against the table. Unknown prefixes and absolute
    /// URIs are returned unchanged — the server works in CURIE form anyway and
    /// mangling an absolute URI would be worse than leaving it alone.
    pub fn resolve(&self, curie: &str) -> String {
        if curie.contains("://") {
            return curie.to_string();
        }
        match curie.split_once(':') {
            Some((p, rest)) => match self.0.get(p) {
                Some(base) => format!("{base}{rest}"),
                None => curie.to_string(),
            },
            None => curie.to_string(),
        }
    }
}
```

Prepend to `crates/nlserver/src/wamp/message.rs`:

```rust
use crate::error::{Error, Result};
use serde_json::{json, Value};

/// The WAMP v1 message types this server uses. Numbers are the wire type ids.
#[derive(Debug, Clone, PartialEq)]
pub enum Message {
    /// `[0, sessionId, protocolVersion, serverIdent]` — the server speaks first.
    Welcome {
        session_id: String,
        protocol: u8,
        ident: String,
    },
    /// `[1, prefix, uri]`
    Prefix { prefix: String, uri: String },
    /// `[2, callId, procUri, ...args]`
    Call {
        call_id: String,
        proc_uri: String,
        args: Vec<Value>,
    },
    /// `[3, callId, result]`
    CallResult { call_id: String, result: Value },
    /// `[4, callId, errorUri, errorDesc]`
    CallError {
        call_id: String,
        error_uri: String,
        desc: String,
    },
    /// `[5, topicUri]`
    Subscribe { topic: String },
    /// `[8, topicUri, payload]`
    Event { topic: String, payload: Value },
}

fn str_at(a: &[Value], i: usize) -> Result<String> {
    a.get(i)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| Error::Protocol(format!("expected a string at index {i}")))
}

impl Message {
    pub fn encode(&self) -> Value {
        match self {
            Message::Welcome {
                session_id,
                protocol,
                ident,
            } => json!([0, session_id, protocol, ident]),
            Message::Prefix { prefix, uri } => json!([1, prefix, uri]),
            Message::Call {
                call_id,
                proc_uri,
                args,
            } => {
                let mut v = vec![json!(2), json!(call_id), json!(proc_uri)];
                v.extend(args.iter().cloned());
                Value::Array(v)
            }
            Message::CallResult { call_id, result } => json!([3, call_id, result]),
            Message::CallError {
                call_id,
                error_uri,
                desc,
            } => json!([4, call_id, error_uri, desc]),
            Message::Subscribe { topic } => json!([5, topic]),
            Message::Event { topic, payload } => json!([8, topic, payload]),
        }
    }

    pub fn decode(v: &Value) -> Result<Message> {
        let a = v
            .as_array()
            .ok_or_else(|| Error::Protocol("frame is not an array".into()))?;
        let ty = a
            .first()
            .and_then(|t| t.as_u64())
            .ok_or_else(|| Error::Protocol("frame has no message type".into()))?;
        match ty {
            0 => Ok(Message::Welcome {
                session_id: str_at(a, 1)?,
                protocol: a.get(2).and_then(|p| p.as_u64()).unwrap_or(1) as u8,
                ident: str_at(a, 3)?,
            }),
            1 => Ok(Message::Prefix {
                prefix: str_at(a, 1)?,
                uri: str_at(a, 2)?,
            }),
            2 => Ok(Message::Call {
                call_id: str_at(a, 1)?,
                proc_uri: str_at(a, 2)?,
                args: a.iter().skip(3).cloned().collect(),
            }),
            3 => Ok(Message::CallResult {
                call_id: str_at(a, 1)?,
                result: a.get(2).cloned().unwrap_or(Value::Null),
            }),
            4 => Ok(Message::CallError {
                call_id: str_at(a, 1)?,
                error_uri: str_at(a, 2)?,
                desc: str_at(a, 3)?,
            }),
            5 => Ok(Message::Subscribe {
                topic: str_at(a, 1)?,
            }),
            8 => Ok(Message::Event {
                topic: str_at(a, 1)?,
                payload: a.get(2).cloned().unwrap_or(Value::Null),
            }),
            other => Err(Error::Protocol(format!("unknown message type {other}"))),
        }
    }
}
```

`crates/nlserver/src/wamp/mod.rs`:

```rust
pub mod message;
pub mod prefixes;

pub use message::Message;
pub use prefixes::Prefixes;
```

Add `pub mod wamp;` to `crates/nlserver/src/lib.rs`.

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib wamp`
Expected: PASS, 14 tests (9 message + 5 prefixes).

- [ ] **Step 6: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): WAMP v1 message codec and CURIE prefix table"
```

---

### Task 5: The 3Dconnexion object model

**Files:**
- Create: `crates/nlserver/src/objects.rs`
- Modify: `crates/nlserver/src/lib.rs`

**Interfaces:**
- Consumes: `crate::error::{Error, Result}` (Task 1), `serde_json::Value`.
- Produces: `objects::{ConnexionId, InstanceId, Controller, ObjectStore}`.
  - `ConnexionId(String)` with `as_str(&self) -> &str`, `to_value(&self) -> Value` (a JSON
    **string**).
  - `InstanceId(u32)` with `get(&self) -> u32`, `to_value(&self) -> Value` (a JSON
    **integer**), `topic(&self) -> String` giving `3dconnexion:3dcontroller/<n>`.
  - `Controller { name: String, row_major: bool, focus: bool, subscribed: bool }`.
  - `ObjectStore::new(seed: u64)`, `create_connexion(&mut self) -> ConnexionId`,
    `create_controller(&mut self, &ConnexionId, name: &str, row_major: bool) -> Result<InstanceId>`,
    `controller(&self, InstanceId) -> Option<&Controller>`,
    `set_focus(&mut self, InstanceId, bool) -> Result<()>`,
    `focused(&self) -> Option<InstanceId>`, `subscribe(&mut self, &str) -> Result<()>`,
    `delete_connexion(&mut self, &ConnexionId) -> Result<()>`,
    `parse_instance_topic(topic: &str) -> Option<InstanceId>`.

**The type distinction is load-bearing.** `connexion` is a JSON string, `instance` is a JSON
integer. The protocol doc calls out that a parser assuming either is quoted breaks on the
other. They are separate newtypes with no `From` between them, deliberately.

`ObjectStore::new` takes a seed so ids are deterministic in tests; production passes
something time- or entropy-derived. Ids need only be unguessable-ish and unique per process.

- [ ] **Step 1: Write the failing tests**

`crates/nlserver/src/objects.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn store() -> ObjectStore {
        ObjectStore::new(42)
    }

    #[test]
    fn a_connexion_is_a_json_string_and_an_instance_is_a_json_integer() {
        let mut s = store();
        let c = s.create_connexion();
        assert!(matches!(c.to_value(), Value::String(_)));
        let i = s.create_controller(&c, "probe", false).unwrap();
        assert!(i.to_value().is_i64() || i.to_value().is_u64());
        assert!(!i.to_value().is_string(), "instance must not be quoted");
    }

    #[test]
    fn a_controller_needs_a_live_connexion() {
        let mut s = store();
        let bogus = ConnexionId::from_raw("nope".into());
        assert!(s.create_controller(&bogus, "probe", false).is_err());
    }

    #[test]
    fn the_topic_is_instance_scoped_and_parses_back() {
        let mut s = store();
        let c = s.create_connexion();
        let i = s.create_controller(&c, "probe", false).unwrap();
        let topic = i.topic();
        assert!(topic.starts_with("3dconnexion:3dcontroller/"));
        assert_eq!(ObjectStore::parse_instance_topic(&topic), Some(i));
        assert_eq!(ObjectStore::parse_instance_topic("3dconnexion:3dmouse"), None);
        assert_eq!(ObjectStore::parse_instance_topic("3dconnexion:3dcontroller/x"), None);
    }

    #[test]
    fn row_major_order_is_recorded_per_controller() {
        let mut s = store();
        let c = s.create_connexion();
        let a = s.create_controller(&c, "col", false).unwrap();
        let b = s.create_controller(&c, "row", true).unwrap();
        assert!(!s.controller(a).unwrap().row_major);
        assert!(s.controller(b).unwrap().row_major);
    }

    #[test]
    fn focus_is_exclusive_across_controllers() {
        let mut s = store();
        let c = s.create_connexion();
        let a = s.create_controller(&c, "a", false).unwrap();
        let b = s.create_controller(&c, "b", false).unwrap();

        s.set_focus(a, true).unwrap();
        assert_eq!(s.focused(), Some(a));

        s.set_focus(b, true).unwrap();
        assert_eq!(s.focused(), Some(b), "focus did not move");
        assert!(!s.controller(a).unwrap().focus, "a kept focus");

        s.set_focus(b, false).unwrap();
        assert_eq!(s.focused(), None);
    }

    #[test]
    fn subscribing_marks_the_controller() {
        let mut s = store();
        let c = s.create_connexion();
        let i = s.create_controller(&c, "a", false).unwrap();
        assert!(!s.controller(i).unwrap().subscribed);
        s.subscribe(&i.topic()).unwrap();
        assert!(s.controller(i).unwrap().subscribed);
        assert!(s.subscribe("3dconnexion:3dcontroller/999999").is_err());
    }

    #[test]
    fn deleting_a_connexion_releases_its_controllers_and_clears_focus() {
        let mut s = store();
        let c = s.create_connexion();
        let i = s.create_controller(&c, "a", false).unwrap();
        s.set_focus(i, true).unwrap();

        s.delete_connexion(&c).unwrap();
        assert!(s.controller(i).is_none(), "controller outlived its connexion");
        assert_eq!(s.focused(), None, "focus outlived its controller");
        assert!(s.delete_connexion(&c).is_err(), "double delete should fail");
    }

    #[test]
    fn ids_are_unique() {
        let mut s = store();
        let c = s.create_connexion();
        let mut seen = std::collections::HashSet::new();
        for _ in 0..500 {
            assert!(seen.insert(s.create_controller(&c, "x", false).unwrap()));
        }
        let mut conns = std::collections::HashSet::new();
        for _ in 0..500 {
            assert!(conns.insert(s.create_connexion()));
        }
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib objects`
Expected: FAIL — module `objects` not declared.

- [ ] **Step 3: Write the implementation**

Prepend to `crates/nlserver/src/objects.rs`:

```rust
use crate::error::{Error, Result};
use serde_json::{json, Value};
use std::collections::HashMap;

/// Handle for a `3dconnexion:3dmouse`. **A JSON string on the wire.**
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ConnexionId(String);

impl ConnexionId {
    pub fn from_raw(s: String) -> Self {
        ConnexionId(s)
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
    pub fn to_value(&self) -> Value {
        json!(self.0)
    }
}

/// Handle for a `3dconnexion:3dcontroller`. **A JSON integer on the wire.**
///
/// Deliberately not convertible to or from `ConnexionId`: conflating the two is the
/// documented way to break a client that quotes one and not the other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct InstanceId(u32);

impl InstanceId {
    pub fn get(&self) -> u32 {
        self.0
    }
    pub fn to_value(&self) -> Value {
        json!(self.0)
    }
    pub fn topic(&self) -> String {
        format!("3dconnexion:3dcontroller/{}", self.0)
    }
}

/// One navigable viewport within a connexion.
#[derive(Debug, Clone)]
pub struct Controller {
    pub connexion: ConnexionId,
    pub name: String,
    /// Matrix convention the client asked for. Applied at the wire boundary only.
    pub row_major: bool,
    pub focus: bool,
    pub subscribed: bool,
}

/// Lifecycle and focus for one WebSocket connection.
#[derive(Debug)]
pub struct ObjectStore {
    connexions: HashMap<ConnexionId, Vec<InstanceId>>,
    controllers: HashMap<InstanceId, Controller>,
    focused: Option<InstanceId>,
    rng: u64,
}

impl ObjectStore {
    pub fn new(seed: u64) -> Self {
        Self {
            connexions: HashMap::new(),
            controllers: HashMap::new(),
            focused: None,
            // A zero seed would stick the generator at zero forever.
            rng: if seed == 0 { 0x9E3779B97F4A7C15 } else { seed },
        }
    }

    /// xorshift64*. Not cryptographic — ids only need to be unique and untidy.
    fn next_rand(&mut self) -> u64 {
        let mut x = self.rng;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.rng = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }

    pub fn create_connexion(&mut self) -> ConnexionId {
        const ALPHABET: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
        loop {
            let mut s = String::with_capacity(16);
            for _ in 0..16 {
                let r = self.next_rand();
                s.push(ALPHABET[(r % ALPHABET.len() as u64) as usize] as char);
            }
            let id = ConnexionId(s);
            if !self.connexions.contains_key(&id) {
                self.connexions.insert(id.clone(), Vec::new());
                return id;
            }
        }
    }

    pub fn create_controller(
        &mut self,
        connexion: &ConnexionId,
        name: &str,
        row_major: bool,
    ) -> Result<InstanceId> {
        if !self.connexions.contains_key(connexion) {
            return Err(Error::Protocol(format!(
                "no such connexion: {}",
                connexion.as_str()
            )));
        }
        let id = loop {
            // Keep it inside u32 and non-zero, like the observed 3050919113.
            let candidate = InstanceId((self.next_rand() as u32) | 1);
            if !self.controllers.contains_key(&candidate) {
                break candidate;
            }
        };
        self.controllers.insert(
            id,
            Controller {
                connexion: connexion.clone(),
                name: name.to_string(),
                row_major,
                focus: false,
                subscribed: false,
            },
        );
        self.connexions
            .get_mut(connexion)
            .expect("checked above")
            .push(id);
        Ok(id)
    }

    pub fn controller(&self, id: InstanceId) -> Option<&Controller> {
        self.controllers.get(&id)
    }

    /// Focus is exclusive: granting it to one controller takes it from any other.
    /// That is what decides which client receives motion.
    pub fn set_focus(&mut self, id: InstanceId, focus: bool) -> Result<()> {
        if !self.controllers.contains_key(&id) {
            return Err(Error::Protocol(format!("no such controller: {}", id.get())));
        }
        if focus {
            for (other, c) in self.controllers.iter_mut() {
                c.focus = *other == id;
            }
            self.focused = Some(id);
        } else {
            if let Some(c) = self.controllers.get_mut(&id) {
                c.focus = false;
            }
            if self.focused == Some(id) {
                self.focused = None;
            }
        }
        Ok(())
    }

    pub fn focused(&self) -> Option<InstanceId> {
        self.focused
    }

    pub fn subscribe(&mut self, topic: &str) -> Result<()> {
        let id = Self::parse_instance_topic(topic)
            .ok_or_else(|| Error::Protocol(format!("not a controller topic: {topic}")))?;
        let c = self
            .controllers
            .get_mut(&id)
            .ok_or_else(|| Error::Protocol(format!("no such controller: {}", id.get())))?;
        c.subscribed = true;
        Ok(())
    }

    pub fn delete_connexion(&mut self, connexion: &ConnexionId) -> Result<()> {
        let ids = self.connexions.remove(connexion).ok_or_else(|| {
            Error::Protocol(format!("no such connexion: {}", connexion.as_str()))
        })?;
        for id in ids {
            self.controllers.remove(&id);
            if self.focused == Some(id) {
                self.focused = None;
            }
        }
        Ok(())
    }

    /// `3dconnexion:3dcontroller/<n>` -> `InstanceId`.
    pub fn parse_instance_topic(topic: &str) -> Option<InstanceId> {
        topic
            .strip_prefix("3dconnexion:3dcontroller/")
            .and_then(|n| n.parse::<u32>().ok())
            .map(InstanceId)
    }
}
```

Add `pub mod objects;` to `crates/nlserver/src/lib.rs`.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib objects`
Expected: PASS, 8 tests.

- [ ] **Step 5: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): 3dmouse and 3dcontroller object model with exclusive focus"
```

---

### Task 6: The reverse channel — tunnelled calls and callId correlation

**Files:**
- Create: `crates/nlserver/src/reverse.rs`
- Modify: `crates/nlserver/Cargo.toml` (add tokio)
- Modify: `crates/nlserver/src/lib.rs`

**Interfaces:**
- Consumes: `crate::error::{Error, Result}` (Task 1), `crate::wamp::Message` (Task 4),
  `crate::objects::InstanceId` (Task 5).
- Produces: `reverse::{read_call, update_call, Correlator, ReadError}`.
  - `read_call(call_id: &str, prop: &str) -> serde_json::Value`
  - `update_call(call_id: &str, prop: &str, value: serde_json::Value) -> serde_json::Value`
  - `Correlator::new()`, `Correlator::issue(&mut self) -> (String, oneshot::Receiver<Value>)`,
    `Correlator::resolve(&mut self, call_id: &str, value: Value) -> bool`,
    `Correlator::fail(&mut self, call_id: &str) -> bool`,
    `Correlator::pending(&self) -> usize`,
    `Correlator::read(&mut self, ...) -> impl Future` is **not** provided; the timeout wrapper
    lives in `session.rs` (Task 13) so this module stays runtime-agnostic.
  - `reverse::event_for(instance: InstanceId, inner: Value) -> Message` building the
    `Message::Event` that carries a tunnelled call.

**Why this shape.** The driver needs to call *into* the browser, but the browser is the
WebSocket client, so a call is tunnelled inside a pub/sub EVENT whose payload is itself a
WAMP CALL array. Replies come back on the **main socket** as `CALLRESULT`, not on the topic.
Index 3 of the inner array is the empty string in every observed frame and must be emitted.

- [ ] **Step 1: Add the dependency**

`crates/nlserver/Cargo.toml` `[dependencies]` becomes:

```toml
[dependencies]
serde_json = "1"
thiserror = "2"
tokio = { version = "1.53", features = ["sync", "time", "rt", "rt-multi-thread", "macros", "net", "io-util", "signal"] }
```

- [ ] **Step 2: Write the failing tests**

`crates/nlserver/src/reverse.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_read_call_matches_the_observed_shape() {
        let v = read_call("uT8n196oDhJJuJPG", "view.affine");
        assert_eq!(v, json!([2, "uT8n196oDhJJuJPG", "self:read", "", "view.affine"]));
        assert_eq!(v[3], json!(""), "index 3 must be the empty string");
        assert_eq!(v.as_array().unwrap().len(), 5, "a read has no value element");
    }

    #[test]
    fn an_update_call_carries_the_value_at_index_five() {
        let v = update_call("abc", "hit.selectionOnly", json!(false));
        assert_eq!(
            v,
            json!([2, "abc", "self:update", "", "hit.selectionOnly", false])
        );
        assert_eq!(v[3], json!(""));
        assert_eq!(v[5], json!(false));
    }

    #[test]
    fn the_event_wrapper_targets_the_instance_topic() {
        let inst = InstanceId::from_raw(3050919113);
        let inner = read_call("c9", "model.extents");
        match event_for(inst, inner.clone()) {
            Message::Event { topic, payload } => {
                assert_eq!(topic, "3dconnexion:3dcontroller/3050919113");
                assert_eq!(payload, inner);
            }
            other => panic!("wrong variant: {other:?}"),
        }
    }

    #[test]
    fn issued_call_ids_are_unique() {
        let mut c = Correlator::new();
        let mut seen = std::collections::HashSet::new();
        let mut keep = Vec::new();
        for _ in 0..500 {
            let (id, rx) = c.issue();
            assert!(seen.insert(id), "duplicate call id");
            keep.push(rx);
        }
        assert_eq!(c.pending(), 500);
    }

    #[test]
    fn resolving_delivers_the_value_to_the_waiter() {
        let mut c = Correlator::new();
        let (id, mut rx) = c.issue();
        assert!(c.resolve(&id, json!({"ok": true})));
        assert_eq!(rx.try_recv().unwrap(), json!({"ok": true}));
        assert_eq!(c.pending(), 0);
    }

    #[test]
    fn resolving_an_unknown_call_id_is_reported_not_fatal() {
        let mut c = Correlator::new();
        assert!(!c.resolve("never-issued", json!(1)));
    }

    #[test]
    fn failing_a_call_drops_the_waiter_so_it_does_not_hang() {
        let mut c = Correlator::new();
        let (id, mut rx) = c.issue();
        assert!(c.fail(&id));
        // The sender was dropped without sending: the receiver must error, not block.
        assert!(rx.try_recv().is_err());
        assert_eq!(c.pending(), 0);
    }

    #[test]
    fn dropping_the_correlator_releases_every_waiter() {
        let mut c = Correlator::new();
        let (_id, mut rx) = c.issue();
        drop(c);
        assert!(rx.try_recv().is_err(), "waiter would have hung forever");
    }
}
```

- [ ] **Step 3: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib reverse`
Expected: FAIL — module `reverse` not declared.

- [ ] **Step 4: Write the implementation**

Prepend to `crates/nlserver/src/reverse.rs`:

```rust
use crate::objects::InstanceId;
use crate::wamp::Message;
use serde_json::{json, Value};
use std::collections::HashMap;
use tokio::sync::oneshot;

/// Build the inner CALL array for a `self:read`.
///
/// Index 3 is the empty string in every frame observed from the real server. It is
/// emitted rather than omitted because the client indexes positionally.
pub fn read_call(call_id: &str, prop: &str) -> Value {
    json!([2, call_id, "self:read", "", prop])
}

/// Build the inner CALL array for a `self:update`. The value sits at index 5.
pub fn update_call(call_id: &str, prop: &str, value: Value) -> Value {
    json!([2, call_id, "self:update", "", prop, value])
}

/// Wrap a tunnelled call in the EVENT that carries it to the client.
pub fn event_for(instance: InstanceId, inner: Value) -> Message {
    Message::Event {
        topic: instance.topic(),
        payload: inner,
    }
}

/// Matches `CALLRESULT` frames arriving on the main socket back to the tunnelled
/// call that asked for them.
///
/// Dropping a `Correlator` drops every pending sender, which makes every waiting
/// receiver error rather than hang. That is deliberate: a session teardown must never
/// leave a task blocked on a reply that can no longer arrive.
#[derive(Debug, Default)]
pub struct Correlator {
    pending: HashMap<String, oneshot::Sender<Value>>,
    counter: u64,
}

impl Correlator {
    pub fn new() -> Self {
        Self::default()
    }

    /// Reserve a call id and return the receiver its reply will arrive on.
    pub fn issue(&mut self) -> (String, oneshot::Receiver<Value>) {
        self.counter = self.counter.wrapping_add(1);
        let id = format!("s{:016x}", self.counter);
        let (tx, rx) = oneshot::channel();
        self.pending.insert(id.clone(), tx);
        (id, rx)
    }

    /// Deliver a reply. Returns false if the id was unknown — which happens
    /// legitimately after a timeout, so it is reported rather than treated as fatal.
    pub fn resolve(&mut self, call_id: &str, value: Value) -> bool {
        match self.pending.remove(call_id) {
            Some(tx) => {
                let _ = tx.send(value);
                true
            }
            None => false,
        }
    }

    /// Abandon a call, releasing its waiter with an error.
    pub fn fail(&mut self, call_id: &str) -> bool {
        self.pending.remove(call_id).is_some()
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }
}
```

Add to `crates/nlserver/src/objects.rs`, inside `impl InstanceId`:

```rust
    /// Construct from a known-good value. Tests and reconnect paths need this;
    /// normal creation goes through `ObjectStore::create_controller`.
    pub fn from_raw(n: u32) -> Self {
        InstanceId(n)
    }
```

Add `pub mod reverse;` to `crates/nlserver/src/lib.rs`.

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib reverse`
Expected: PASS, 8 tests.

- [ ] **Step 6: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): tunnelled self:read/self:update and callId correlation"
```

---

### Task 7: The protocol log

**Files:**
- Create: `crates/nlserver/src/protolog.rs`
- Modify: `crates/nlserver/src/lib.rs`

**Interfaces:**
- Consumes: `crate::error::Result` (Task 1).
- Produces: `protolog::{Direction, ProtoLog}`.
  - `Direction::{Rx, Tx}` with `as_str(&self) -> &'static str`.
  - `ProtoLog::disabled() -> ProtoLog`, `ProtoLog::to_file(path: &Path) -> Result<ProtoLog>`,
    `ProtoLog::to_writer(w: Box<dyn Write + Send>) -> ProtoLog`,
    `ProtoLog::record(&mut self, dir: Direction, conn: &str, frame: &Value)`,
    `ProtoLog::note(&mut self, conn: &str, text: &str)`.

**This is a Stage 2 deliverable, not debug output.** It is the only way to learn how Onshape
pushes its command catalogue and SVG icons, which is documented nowhere. Frames are recorded
**verbatim** — no interpretation at capture time, because interpreting a format nobody has
specified yet would discard exactly the information Stage 2 needs.

Records are newline-delimited JSON, one frame per line, flushed on every write so a crash or
a `kill` still leaves a complete log up to that point.

- [ ] **Step 1: Write the failing tests**

`crates/nlserver/src/protolog.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    /// A writer that keeps everything in memory so tests can read it back.
    #[derive(Clone, Default)]
    struct Shared(Arc<Mutex<Vec<u8>>>);

    impl Write for Shared {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(buf);
            Ok(buf.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl Shared {
        fn text(&self) -> String {
            String::from_utf8(self.0.lock().unwrap().clone()).unwrap()
        }
    }

    #[test]
    fn records_one_line_per_frame_in_order() {
        let sink = Shared::default();
        let mut log = ProtoLog::to_writer(Box::new(sink.clone()));
        log.record(Direction::Rx, "c1", &json!([2, "a", "3dx_rpc:create"]));
        log.record(Direction::Tx, "c1", &json!([3, "a", {"connexion": "Q"}]));

        let text = sink.text();
        let lines: Vec<&str> = text.trim_end().split('\n').collect();
        assert_eq!(lines.len(), 2, "got: {text}");

        let first: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
        assert_eq!(first["dir"], json!("rx"));
        assert_eq!(first["conn"], json!("c1"));
        assert_eq!(first["frame"], json!([2, "a", "3dx_rpc:create"]));
        assert!(first["t"].is_u64(), "missing timestamp");

        let second: serde_json::Value = serde_json::from_str(lines[1]).unwrap();
        assert_eq!(second["dir"], json!("tx"));
    }

    #[test]
    fn the_frame_is_preserved_exactly() {
        let sink = Shared::default();
        let mut log = ProtoLog::to_writer(Box::new(sink.clone()));
        // An unknown-shaped frame, of the kind Stage 2 is hunting for.
        let odd = json!([2, "z", "self:update", "", "commands.tree",
                        {"actionSets": [{"id": "Part Studio", "icons": ["PHN2Zz4="]}]}]);
        log.record(Direction::Rx, "c1", &odd);
        let line: serde_json::Value =
            serde_json::from_str(sink.text().trim_end()).unwrap();
        assert_eq!(line["frame"], odd, "frame was not preserved verbatim");
    }

    #[test]
    fn a_disabled_log_writes_nothing_and_does_not_error() {
        let mut log = ProtoLog::disabled();
        log.record(Direction::Rx, "c1", &json!([1, 2, 3]));
        log.note("c1", "still fine");
    }

    #[test]
    fn notes_are_distinguishable_from_frames() {
        let sink = Shared::default();
        let mut log = ProtoLog::to_writer(Box::new(sink.clone()));
        log.note("c1", "device replugged");
        let line: serde_json::Value =
            serde_json::from_str(sink.text().trim_end()).unwrap();
        assert_eq!(line["dir"], json!("note"));
        assert_eq!(line["text"], json!("device replugged"));
        assert!(line.get("frame").is_none());
    }

    #[test]
    fn writes_to_a_real_file() {
        let dir = std::env::temp_dir().join(format!("protolog-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("frames.ndjson");
        {
            let mut log = ProtoLog::to_file(&path).unwrap();
            log.record(Direction::Tx, "c1", &json!([0, "sid", 1, "smnld"]));
        }
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"dir\":\"tx\""), "got: {text}");
        std::fs::remove_dir_all(&dir).ok();
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib protolog`
Expected: FAIL — module `protolog` not declared.

- [ ] **Step 3: Write the implementation**

Prepend to `crates/nlserver/src/protolog.rs`:

```rust
use crate::error::Result;
use serde_json::{json, Value};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Which way a frame went.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// From the browser to us.
    Rx,
    /// From us to the browser.
    Tx,
}

impl Direction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Direction::Rx => "rx",
            Direction::Tx => "tx",
        }
    }
}

/// Newline-delimited JSON capture of every frame, in both directions.
///
/// Deliberately verbatim. This log is the instrument Stage 2 reads to learn how
/// Onshape pushes its command catalogue and icons — a format that is documented
/// nowhere — so interpreting frames at capture time would throw away the answer.
pub struct ProtoLog {
    sink: Option<Box<dyn Write + Send>>,
}

impl ProtoLog {
    /// A log that discards everything. Costs one branch per frame.
    pub fn disabled() -> Self {
        Self { sink: None }
    }

    /// Append to `path`, creating it if needed.
    pub fn to_file(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let f = OpenOptions::new().create(true).append(true).open(path)?;
        Ok(Self::to_writer(Box::new(f)))
    }

    pub fn to_writer(w: Box<dyn Write + Send>) -> Self {
        Self { sink: Some(w) }
    }

    pub fn is_enabled(&self) -> bool {
        self.sink.is_some()
    }

    fn now_micros() -> u64 {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_micros() as u64)
            .unwrap_or(0)
    }

    fn emit(&mut self, record: Value) {
        let Some(sink) = self.sink.as_mut() else {
            return;
        };
        // A failed log write must never take the session down with it.
        let mut line = match serde_json::to_string(&record) {
            Ok(s) => s,
            Err(_) => return,
        };
        line.push('\n');
        let _ = sink.write_all(line.as_bytes());
        let _ = sink.flush();
    }

    /// Record one wire frame, exactly as it appeared.
    pub fn record(&mut self, dir: Direction, conn: &str, frame: &Value) {
        if self.sink.is_none() {
            return;
        }
        self.emit(json!({
            "t": Self::now_micros(),
            "dir": dir.as_str(),
            "conn": conn,
            "frame": frame,
        }));
    }

    /// Record something that is not a frame — a replug, a timeout, a refusal.
    pub fn note(&mut self, conn: &str, text: &str) {
        if self.sink.is_none() {
            return;
        }
        self.emit(json!({
            "t": Self::now_micros(),
            "dir": "note",
            "conn": conn,
            "text": text,
        }));
    }
}

impl std::fmt::Debug for ProtoLog {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProtoLog")
            .field("enabled", &self.sink.is_some())
            .finish()
    }
}
```

Add `pub mod protolog;` to `crates/nlserver/src/lib.rs`.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib protolog`
Expected: PASS, 5 tests.

- [ ] **Step 5: Run the whole suite so far**

Run: `cargo test -p nlserver --lib`
Expected: PASS, 54 tests (19 nav + 14 wamp + 8 objects + 8 reverse + 5 protolog).

- [ ] **Step 6: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): verbatim NDJSON protocol log"
```

---

### Task 8: Certificate generation

**Files:**
- Create: `crates/nlserver/src/cert/mod.rs`
- Create: `crates/nlserver/src/cert/generate.rs`
- Modify: `crates/nlserver/Cargo.toml` (add rcgen)
- Modify: `crates/nlserver/src/lib.rs`

**Interfaces:**
- Consumes: `crate::error::{Error, Result}` (Task 1), `crate::NL_ADDR_STR` (Task 1).
- Produces: `cert::generate::{CaBundle, generate, load_or_generate, data_dir}`.
  - `CaBundle { ca_pem: String, ca_key_pem: String, leaf_pem: String, leaf_key_pem: String }`
  - `generate() -> Result<CaBundle>`
  - `data_dir() -> PathBuf` — `$XDG_DATA_HOME/smnld` or `~/.local/share/smnld`
  - `CaBundle::write_to(&self, dir: &Path) -> Result<()>` — keys mode `0600`, certs `0644`
  - `CaBundle::read_from(dir: &Path) -> Result<CaBundle>`
  - `load_or_generate(dir: &Path) -> Result<(CaBundle, bool)>` — bool is "newly generated"

**This code is verified.** The `rcgen` 0.14 API below was compiled and the output inspected
with `openssl x509 -text`. The CA came out with `X509v3 Name Constraints: critical` listing
`IP:127.51.68.120/255.255.255.255` and `DNS:127.51.68.120`, plus
`Basic Constraints: critical, CA:TRUE, pathlen:0`; the leaf SAN came out
`IP Address:127.51.68.120, DNS:127.51.68.120`. Two API details that are easy to get wrong:
`GeneralSubtree::IpAddress` takes a `CidrSubnet`, **not** a tuple of byte arrays, and a leaf
is signed via `Issuer::from_params(&ca_params, &ca_key)` then
`leaf_params.signed_by(&leaf_key, &issuer)`.

- [ ] **Step 1: Add the dependency**

Add to `crates/nlserver/Cargo.toml` `[dependencies]`:

```toml
rcgen = "0.14"
```

- [ ] **Step 2: Write the failing tests**

`crates/nlserver/src/cert/generate.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn produces_four_pem_blocks() {
        let b = generate().expect("generate");
        assert!(b.ca_pem.starts_with("-----BEGIN CERTIFICATE-----"));
        assert!(b.leaf_pem.starts_with("-----BEGIN CERTIFICATE-----"));
        assert!(b.ca_key_pem.contains("PRIVATE KEY"));
        assert!(b.leaf_key_pem.contains("PRIVATE KEY"));
        assert_ne!(b.ca_pem, b.leaf_pem);
    }

    #[test]
    fn the_leaf_parses_and_carries_both_san_forms() {
        let b = generate().expect("generate");
        let der = pem_to_der(&b.leaf_pem);
        // The IP appears as a 4-byte iPAddress and the DNS as ASCII text.
        assert!(
            der.windows(4).any(|w| w == [127, 51, 68, 120]),
            "no iPAddress SAN"
        );
        assert!(
            der.windows(13).any(|w| w == b"127.51.68.120"),
            "no dNSName SAN"
        );
    }

    #[test]
    fn the_ca_is_a_ca_and_the_leaf_is_not() {
        let b = generate().expect("generate");
        // Basic Constraints OID 2.5.29.19 = 55 1d 13; CA:TRUE encodes 01 01 ff.
        let ca = pem_to_der(&b.ca_pem);
        assert!(
            ca.windows(3).any(|w| w == [0x55, 0x1d, 0x13]),
            "CA has no basicConstraints"
        );
        assert!(ca.windows(3).any(|w| w == [0x01, 0x01, 0xff]), "CA:TRUE absent");
    }

    #[test]
    fn the_ca_carries_a_name_constraint() {
        let b = generate().expect("generate");
        // Name Constraints OID 2.5.29.30 = 55 1d 1e.
        let ca = pem_to_der(&b.ca_pem);
        assert!(
            ca.windows(3).any(|w| w == [0x55, 0x1d, 0x1e]),
            "CA is unconstrained — a leaked key could sign for any host"
        );
    }

    #[test]
    fn round_trips_through_a_directory_with_tight_key_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("smnld-cert-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let b = generate().unwrap();
        b.write_to(&dir).unwrap();

        let mode = std::fs::metadata(dir.join("ca.key.pem"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777;
        assert_eq!(mode, 0o600, "private key is readable by others");

        let back = CaBundle::read_from(&dir).unwrap();
        assert_eq!(back.ca_pem, b.ca_pem);
        assert_eq!(back.leaf_key_pem, b.leaf_key_pem);
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn load_or_generate_is_stable_on_the_second_call() {
        let dir = std::env::temp_dir().join(format!("smnld-cert2-{}", std::process::id()));
        std::fs::remove_dir_all(&dir).ok();
        let (first, made) = load_or_generate(&dir).unwrap();
        assert!(made, "first call should generate");
        let (second, made_again) = load_or_generate(&dir).unwrap();
        assert!(!made_again, "second call regenerated — trust would break");
        assert_eq!(first.ca_pem, second.ca_pem);
        std::fs::remove_dir_all(&dir).ok();
    }
}
```

- [ ] **Step 3: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib cert`
Expected: FAIL — module `cert` not declared.

- [ ] **Step 4: Write the implementation**

Prepend to `crates/nlserver/src/cert/generate.rs`:

```rust
use crate::error::{Error, Result};
use crate::NL_ADDR_STR;
use rcgen::{
    BasicConstraints, CertificateParams, CidrSubnet, DnType, GeneralSubtree, IsCa, Issuer,
    KeyPair, KeyUsagePurpose, NameConstraints, SanType,
};
use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};

/// The name shown in trust stores. Must match between install and uninstall.
pub const CA_NICKNAME: &str = "smnld Local CA";

/// A generated CA and the leaf it signed.
#[derive(Debug, Clone, PartialEq)]
pub struct CaBundle {
    pub ca_pem: String,
    pub ca_key_pem: String,
    pub leaf_pem: String,
    pub leaf_key_pem: String,
}

/// Where keys and certificates live. Honours `XDG_DATA_HOME`.
pub fn data_dir() -> PathBuf {
    if let Ok(x) = std::env::var("XDG_DATA_HOME") {
        if !x.is_empty() {
            return PathBuf::from(x).join("smnld");
        }
    }
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".local/share/smnld")
}

/// Generate a CA constrained to the loopback address, and a leaf signed by it.
///
/// The name constraint is the one place this improves on 3Dconnexion's Windows
/// installer, whose CA can sign for any name. NSS honours name constraints, so it
/// costs nothing in compatibility and bounds a key leak to `127.51.68.120`.
pub fn generate() -> Result<CaBundle> {
    let addr: Ipv4Addr = NL_ADDR_STR
        .parse()
        .map_err(|e| Error::Cert(format!("bad loopback address: {e}")))?;
    let o = addr.octets();

    let ca_key = KeyPair::generate().map_err(|e| Error::Cert(e.to_string()))?;
    let mut ca_params =
        CertificateParams::new(Vec::<String>::new()).map_err(|e| Error::Cert(e.to_string()))?;
    ca_params
        .distinguished_name
        .push(DnType::CommonName, CA_NICKNAME);
    ca_params
        .distinguished_name
        .push(DnType::OrganizationName, "smnld");
    ca_params.is_ca = IsCa::Ca(BasicConstraints::Constrained(0));
    ca_params.key_usages = vec![
        KeyUsagePurpose::KeyCertSign,
        KeyUsagePurpose::CrlSign,
        KeyUsagePurpose::DigitalSignature,
    ];
    ca_params.name_constraints = Some(NameConstraints {
        permitted_subtrees: vec![
            GeneralSubtree::IpAddress(CidrSubnet::V4(o, [255, 255, 255, 255])),
            GeneralSubtree::DnsName(NL_ADDR_STR.into()),
        ],
        excluded_subtrees: Vec::new(),
    });
    let ca_cert = ca_params
        .self_signed(&ca_key)
        .map_err(|e| Error::Cert(e.to_string()))?;

    let leaf_key = KeyPair::generate().map_err(|e| Error::Cert(e.to_string()))?;
    let mut leaf_params =
        CertificateParams::new(Vec::<String>::new()).map_err(|e| Error::Cert(e.to_string()))?;
    leaf_params
        .distinguished_name
        .push(DnType::CommonName, NL_ADDR_STR);
    // Both forms, exactly as 3Dconnexion's own leaf carries them: a browser may
    // match either depending on how the URL was written.
    leaf_params.subject_alt_names = vec![
        SanType::IpAddress(IpAddr::V4(addr)),
        SanType::DnsName(
            NL_ADDR_STR
                .try_into()
                .map_err(|e| Error::Cert(format!("bad dns san: {e}")))?,
        ),
    ];
    let issuer = Issuer::from_params(&ca_params, &ca_key);
    let leaf_cert = leaf_params
        .signed_by(&leaf_key, &issuer)
        .map_err(|e| Error::Cert(e.to_string()))?;

    Ok(CaBundle {
        ca_pem: ca_cert.pem(),
        ca_key_pem: ca_key.serialize_pem(),
        leaf_pem: leaf_cert.pem(),
        leaf_key_pem: leaf_key.serialize_pem(),
    })
}

impl CaBundle {
    pub fn write_to(&self, dir: &Path) -> Result<()> {
        std::fs::create_dir_all(dir)?;
        write_public(dir.join("ca.pem"), &self.ca_pem)?;
        write_public(dir.join("leaf.pem"), &self.leaf_pem)?;
        write_private(dir.join("ca.key.pem"), &self.ca_key_pem)?;
        write_private(dir.join("leaf.key.pem"), &self.leaf_key_pem)?;
        Ok(())
    }

    pub fn read_from(dir: &Path) -> Result<CaBundle> {
        Ok(CaBundle {
            ca_pem: std::fs::read_to_string(dir.join("ca.pem"))?,
            ca_key_pem: std::fs::read_to_string(dir.join("ca.key.pem"))?,
            leaf_pem: std::fs::read_to_string(dir.join("leaf.pem"))?,
            leaf_key_pem: std::fs::read_to_string(dir.join("leaf.key.pem"))?,
        })
    }

    pub fn exists_in(dir: &Path) -> bool {
        ["ca.pem", "ca.key.pem", "leaf.pem", "leaf.key.pem"]
            .iter()
            .all(|f| dir.join(f).exists())
    }
}

/// Read the bundle if it is already there, otherwise make one. Returns whether it
/// was newly generated — regenerating silently would invalidate installed trust.
pub fn load_or_generate(dir: &Path) -> Result<(CaBundle, bool)> {
    if CaBundle::exists_in(dir) {
        return Ok((CaBundle::read_from(dir)?, false));
    }
    let b = generate()?;
    b.write_to(dir)?;
    Ok((b, true))
}

fn write_public(path: PathBuf, contents: &str) -> Result<()> {
    std::fs::write(&path, contents)?;
    set_mode(&path, 0o644)
}

fn write_private(path: PathBuf, contents: &str) -> Result<()> {
    std::fs::write(&path, contents)?;
    set_mode(&path, 0o600)
}

fn set_mode(path: &Path, mode: u32) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode))?;
    Ok(())
}

/// Strip PEM armour and base64-decode. Used by the tests to inspect DER without
/// pulling in an X.509 parser.
#[cfg(test)]
pub(crate) fn pem_to_der(pem: &str) -> Vec<u8> {
    const T: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let body: String = pem
        .lines()
        .filter(|l| !l.starts_with("-----"))
        .collect::<Vec<_>>()
        .join("");
    let mut out = Vec::new();
    let mut acc: u32 = 0;
    let mut bits = 0;
    for ch in body.bytes() {
        if ch == b'=' {
            break;
        }
        let Some(v) = T.iter().position(|&t| t == ch) else {
            continue;
        };
        acc = (acc << 6) | v as u32;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            out.push((acc >> bits) as u8);
        }
    }
    out
}
```

`crates/nlserver/src/cert/mod.rs`:

```rust
pub mod generate;

pub use generate::{data_dir, generate, load_or_generate, CaBundle, CA_NICKNAME};
```

Add `pub mod cert;` to `crates/nlserver/src/lib.rs`.

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib cert`
Expected: PASS, 6 tests.

- [ ] **Step 6: Verify the extensions independently with openssl**

Do not skip this: the DER byte-window assertions above are a proxy, and openssl is the
authority.

```bash
cargo test -p nlserver --lib cert::generate::tests::round_trips -- --nocapture
cat > /tmp/smnld-check.rs <<'EOF'
EOF
# Simpler: generate into a temp dir via the CLI in Task 9, or inspect the test dir.
```

Instead, add a temporary test that writes to a known path and inspect it:

```bash
mkdir -p /tmp/smnld-inspect
cargo run -p nlserver --bin smnld -- setup --dir /tmp/smnld-inspect --stores none 2>/dev/null \
  || echo "setup lands in Task 9; inspect via the round-trip test's temp dir instead"
```

Expected once Task 9 exists:
```
openssl x509 -in /tmp/smnld-inspect/ca.pem -noout -text | grep -A4 'Name Constraints'
    X509v3 Name Constraints: critical
        Permitted:
          IP:127.51.68.120/255.255.255.255
          DNS:127.51.68.120
openssl x509 -in /tmp/smnld-inspect/leaf.pem -noout -text | grep -A1 'Subject Alternative Name'
    X509v3 Subject Alternative Name:
        IP Address:127.51.68.120, DNS:127.51.68.120
```

- [ ] **Step 7: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): name-constrained local CA and loopback leaf"
```

---

### Task 9: Trust-store install and uninstall

**Files:**
- Create: `crates/nlserver/src/cert/stores.rs`
- Modify: `crates/nlserver/src/cert/mod.rs`

**Interfaces:**
- Consumes: `cert::generate::{CaBundle, CA_NICKNAME}` (Task 8), `crate::error::{Error, Result}`.
- Produces: `cert::stores::{Store, Runner, RealRunner, RecordingRunner, Plan, install, uninstall, plan_install, plan_uninstall, nss_dir, firefox_profiles}`.
  - `Store::{Nss, System, Firefox}` with `Store::parse(&str) -> Result<Vec<Store>>` accepting
    a comma list and the words `default` (= `Nss,System`) and `none`.
  - `trait Runner { fn run(&mut self, program: &str, args: &[String]) -> Result<()>; }`
  - `Plan { steps: Vec<(String, Vec<String>)> }` with `describe(&self) -> String`.
  - `plan_install(stores: &[Store], ca_path: &Path) -> Plan`
  - `plan_uninstall(stores: &[Store]) -> Plan`
  - `install(stores, ca_path, &mut dyn Runner) -> Result<()>`
  - `uninstall(stores, &mut dyn Runner) -> Result<()>`

**Design note.** Every store operation shells out, so the module is built around a `Runner`
trait. Tests assert the exact command lines against a `RecordingRunner` and **never touch the
real machine**. `plan_*` exists separately so `smnld setup` can print precisely what it is
about to do before doing it — a requirement from the spec, and the right courtesy for a
command that adds a trust anchor.

Arch paths, not Debian: system anchors go to `/etc/ca-certificates/trust-source/anchors/`
and are refreshed with `update-ca-trust`.

- [ ] **Step 1: Write the failing tests**

`crates/nlserver/src/cert/stores.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn ca() -> PathBuf {
        PathBuf::from("/home/u/.local/share/smnld/ca.pem")
    }

    #[test]
    fn store_parsing_covers_the_words_and_the_list() {
        assert_eq!(Store::parse("default").unwrap(), vec![Store::Nss, Store::System]);
        assert_eq!(Store::parse("none").unwrap(), Vec::<Store>::new());
        assert_eq!(Store::parse("nss").unwrap(), vec![Store::Nss]);
        assert_eq!(
            Store::parse("nss,system,firefox").unwrap(),
            vec![Store::Nss, Store::System, Store::Firefox]
        );
        assert_eq!(Store::parse(" nss , system ").unwrap(), vec![Store::Nss, Store::System]);
        assert!(Store::parse("nss,bogus").is_err());
    }

    #[test]
    fn nss_install_uses_certutil_with_a_ca_trust_flag() {
        let mut r = RecordingRunner::default();
        install(&[Store::Nss], &ca(), &mut r).unwrap();
        let (prog, args) = &r.calls[0];
        assert_eq!(prog, "certutil");
        assert!(args.contains(&"-A".to_string()), "not an add: {args:?}");
        assert!(args.contains(&"C,,".to_string()), "wrong trust flags: {args:?}");
        assert!(args.contains(&CA_NICKNAME.to_string()));
        assert!(
            args.iter().any(|a| a.starts_with("sql:")),
            "NSS db must be addressed as sql: {args:?}"
        );
    }

    #[test]
    fn system_install_writes_to_the_arch_anchor_path_then_refreshes() {
        let mut r = RecordingRunner::default();
        install(&[Store::System], &ca(), &mut r).unwrap();
        let joined = format!("{:?}", r.calls);
        assert!(
            joined.contains("/etc/ca-certificates/trust-source/anchors"),
            "wrong anchor path (Debian's would be a bug here): {joined}"
        );
        assert!(!joined.contains("/usr/local/share/ca-certificates"), "Debian path leaked in");
        let last = r.calls.last().unwrap();
        assert_eq!(last.0, "sudo");
        assert!(
            last.1.contains(&"update-ca-trust".to_string()),
            "trust store not refreshed: {last:?}"
        );
    }

    #[test]
    fn uninstall_removes_from_every_store_it_was_added_to() {
        let mut r = RecordingRunner::default();
        uninstall(&[Store::Nss, Store::System], &mut r).unwrap();
        let joined = format!("{:?}", r.calls);
        assert!(joined.contains("certutil"), "NSS not cleaned: {joined}");
        assert!(joined.contains("-D"), "certutil delete flag missing: {joined}");
        assert!(joined.contains("smnld-local-ca.crt"), "anchor file not removed: {joined}");
        assert!(joined.contains("update-ca-trust"));
    }

    #[test]
    fn none_does_nothing_at_all() {
        let mut r = RecordingRunner::default();
        install(&[], &ca(), &mut r).unwrap();
        uninstall(&[], &mut r).unwrap();
        assert!(r.calls.is_empty());
    }

    #[test]
    fn the_plan_is_human_readable_and_matches_what_install_runs() {
        let plan = plan_install(&[Store::Nss, Store::System], &ca());
        let text = plan.describe();
        assert!(text.contains("certutil"), "{text}");
        assert!(text.contains("update-ca-trust"), "{text}");

        let mut r = RecordingRunner::default();
        install(&[Store::Nss, Store::System], &ca(), &mut r).unwrap();
        assert_eq!(
            plan.steps.len(),
            r.calls.len(),
            "the printed plan and the executed steps disagree"
        );
    }

    #[test]
    fn a_failing_step_stops_the_run_and_reports_which_one() {
        #[derive(Default)]
        struct FailSecond {
            n: usize,
        }
        impl Runner for FailSecond {
            fn run(&mut self, program: &str, _args: &[String]) -> Result<()> {
                self.n += 1;
                if self.n == 2 {
                    return Err(Error::TrustStore(format!("{program} exploded")));
                }
                Ok(())
            }
        }
        let mut r = FailSecond::default();
        let err = install(&[Store::Nss, Store::System], &ca(), &mut r).unwrap_err();
        assert!(format!("{err}").contains("exploded"), "{err}");
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib cert::stores`
Expected: FAIL — `cannot find type Store in this scope`.

- [ ] **Step 3: Write the implementation**

Prepend to `crates/nlserver/src/cert/stores.rs`:

```rust
use crate::cert::generate::CA_NICKNAME;
use crate::error::{Error, Result};
use std::path::{Path, PathBuf};

/// Filename used for the system anchor. Constant so uninstall finds it again.
pub const SYSTEM_ANCHOR_FILE: &str = "smnld-local-ca.crt";
/// Arch Linux anchor directory. Debian's `/usr/local/share/ca-certificates` is wrong here.
pub const SYSTEM_ANCHOR_DIR: &str = "/etc/ca-certificates/trust-source/anchors";

/// A trust store the CA can be installed into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Store {
    /// The per-user NSS database Chrome and Chromium read.
    Nss,
    /// The system-wide p11-kit anchors. Needs root; affects every user and CLI tool.
    System,
    /// Every Firefox profile's own NSS database.
    Firefox,
}

impl Store {
    pub fn parse(s: &str) -> Result<Vec<Store>> {
        let t = s.trim();
        if t.eq_ignore_ascii_case("none") {
            return Ok(Vec::new());
        }
        if t.eq_ignore_ascii_case("default") {
            return Ok(vec![Store::Nss, Store::System]);
        }
        t.split(',')
            .map(|p| match p.trim().to_ascii_lowercase().as_str() {
                "nss" | "chrome" | "chromium" => Ok(Store::Nss),
                "system" => Ok(Store::System),
                "firefox" => Ok(Store::Firefox),
                other => Err(Error::TrustStore(format!("unknown store: {other}"))),
            })
            .collect()
    }
}

/// Runs external commands. Abstracted so tests can assert on command lines without
/// touching the machine's trust stores.
pub trait Runner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<()>;
}

/// Actually executes.
#[derive(Debug, Default)]
pub struct RealRunner;

impl Runner for RealRunner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<()> {
        let status = std::process::Command::new(program)
            .args(args)
            .status()
            .map_err(|e| Error::TrustStore(format!("{program}: {e}")))?;
        if !status.success() {
            return Err(Error::TrustStore(format!(
                "{program} {} exited with {status}",
                args.join(" ")
            )));
        }
        Ok(())
    }
}

/// Records instead of executing.
#[derive(Debug, Default)]
pub struct RecordingRunner {
    pub calls: Vec<(String, Vec<String>)>,
}

impl Runner for RecordingRunner {
    fn run(&mut self, program: &str, args: &[String]) -> Result<()> {
        self.calls.push((program.to_string(), args.to_vec()));
        Ok(())
    }
}

/// An ordered list of commands, printable before it is run.
#[derive(Debug, Default, Clone)]
pub struct Plan {
    pub steps: Vec<(String, Vec<String>)>,
}

impl Plan {
    pub fn describe(&self) -> String {
        self.steps
            .iter()
            .map(|(p, a)| format!("  {p} {}", a.join(" ")))
            .collect::<Vec<_>>()
            .join("\n")
    }
}

fn s(v: &str) -> String {
    v.to_string()
}

/// The per-user NSS database Chrome reads.
pub fn nss_dir() -> PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    PathBuf::from(home).join(".pki/nssdb")
}

/// Every Firefox profile directory that has an NSS database.
pub fn firefox_profiles() -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    let root = PathBuf::from(home).join(".mozilla/firefox");
    let Ok(entries) = std::fs::read_dir(&root) else {
        return Vec::new();
    };
    entries
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.join("cert9.db").exists())
        .collect()
}

fn certutil_add(db: &Path, ca_path: &Path) -> (String, Vec<String>) {
    (
        s("certutil"),
        vec![
            s("-d"),
            format!("sql:{}", db.display()),
            s("-A"),
            s("-t"),
            s("C,,"),
            s("-n"),
            s(CA_NICKNAME),
            s("-i"),
            ca_path.display().to_string(),
        ],
    )
}

fn certutil_del(db: &Path) -> (String, Vec<String>) {
    (
        s("certutil"),
        vec![
            s("-d"),
            format!("sql:{}", db.display()),
            s("-D"),
            s("-n"),
            s(CA_NICKNAME),
        ],
    )
}

pub fn plan_install(stores: &[Store], ca_path: &Path) -> Plan {
    let mut steps = Vec::new();
    for store in stores {
        match store {
            Store::Nss => steps.push(certutil_add(&nss_dir(), ca_path)),
            Store::Firefox => {
                for p in firefox_profiles() {
                    steps.push(certutil_add(&p, ca_path));
                }
            }
            Store::System => {
                steps.push((
                    s("sudo"),
                    vec![
                        s("install"),
                        s("-m"),
                        s("0644"),
                        ca_path.display().to_string(),
                        format!("{SYSTEM_ANCHOR_DIR}/{SYSTEM_ANCHOR_FILE}"),
                    ],
                ));
                steps.push((s("sudo"), vec![s("update-ca-trust")]));
            }
        }
    }
    Plan { steps }
}

pub fn plan_uninstall(stores: &[Store]) -> Plan {
    let mut steps = Vec::new();
    for store in stores {
        match store {
            Store::Nss => steps.push(certutil_del(&nss_dir())),
            Store::Firefox => {
                for p in firefox_profiles() {
                    steps.push(certutil_del(&p));
                }
            }
            Store::System => {
                steps.push((
                    s("sudo"),
                    vec![
                        s("rm"),
                        s("-f"),
                        format!("{SYSTEM_ANCHOR_DIR}/{SYSTEM_ANCHOR_FILE}"),
                    ],
                ));
                steps.push((s("sudo"), vec![s("update-ca-trust")]));
            }
        }
    }
    Plan { steps }
}

fn execute(plan: Plan, runner: &mut dyn Runner) -> Result<()> {
    for (prog, args) in plan.steps {
        runner.run(&prog, &args)?;
    }
    Ok(())
}

pub fn install(stores: &[Store], ca_path: &Path, runner: &mut dyn Runner) -> Result<()> {
    execute(plan_install(stores, ca_path), runner)
}

pub fn uninstall(stores: &[Store], runner: &mut dyn Runner) -> Result<()> {
    execute(plan_uninstall(stores), runner)
}
```

Update `crates/nlserver/src/cert/mod.rs`:

```rust
pub mod generate;
pub mod stores;

pub use generate::{data_dir, generate, load_or_generate, CaBundle, CA_NICKNAME};
pub use stores::{install, plan_install, plan_uninstall, uninstall, RealRunner, Store};
```

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib cert`
Expected: PASS, 13 tests (6 generate + 7 stores).

- [ ] **Step 5: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): trust-store install and uninstall with a printable plan"
```

---

### Task 10: The discovery endpoint

**Files:**
- Create: `crates/nlserver/src/discovery.rs`
- Modify: `crates/nlserver/src/lib.rs`

**Interfaces:**
- Consumes: nothing from earlier tasks beyond `crate::DEFAULT_WS_PORT`.
- Produces: `discovery::{Request, respond, SERVER_NAME, VERSION}`.
  - `Request::parse(head: &str) -> Option<Request>` with fields
    `method: String, path: String, origin: Option<String>, upgrade_websocket: bool`.
  - `respond(req: &Request, ws_port: u16) -> String` — a complete HTTP/1.1 response.

**Behaviour, from the protocol doc §2.3.** `GET /3dconnexion/nlproxy` answers
`{"port": <ws port>, "version": "..."}`. The `Access-Control-Allow-Origin` header **echoes**
the request `Origin` rather than consulting an allowlist — that is what the real server does
and Onshape depends on it. The port in the body is read from configuration, never hardcoded,
so `--port` cannot desynchronise discovery from the socket it advertises.

Both 8181 and the WebSocket port serve this endpoint. Only the presence of
`Upgrade: websocket` routes a request to the WebSocket handler instead.

- [ ] **Step 1: Write the failing tests**

`crates/nlserver/src/discovery.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    const REAL_REQUEST: &str = "GET /3dconnexion/nlproxy HTTP/1.1\r\n\
        Host: 127.51.68.120:8181\r\n\
        Accept: application/json; charset=utf-8\r\n\
        Origin: https://cad.onshape.com\r\n\
        \r\n";

    #[test]
    fn parses_the_real_discovery_request() {
        let r = Request::parse(REAL_REQUEST).unwrap();
        assert_eq!(r.method, "GET");
        assert_eq!(r.path, "/3dconnexion/nlproxy");
        assert_eq!(r.origin.as_deref(), Some("https://cad.onshape.com"));
        assert!(!r.upgrade_websocket);
    }

    #[test]
    fn detects_a_websocket_upgrade_case_insensitively() {
        let head = "GET /3dconnexion/3dmouse HTTP/1.1\r\n\
            Connection: Upgrade\r\n\
            UPGRADE: WebSocket\r\n\
            Sec-WebSocket-Protocol: wamp\r\n\r\n";
        let r = Request::parse(head).unwrap();
        assert!(r.upgrade_websocket);
        assert_eq!(r.header("sec-websocket-protocol").unwrap(), "wamp");
    }

    #[test]
    fn the_response_advertises_the_configured_port_not_a_constant() {
        let r = Request::parse(REAL_REQUEST).unwrap();
        let body_of = |p: u16| {
            let resp = respond(&r, p);
            resp.split("\r\n\r\n").nth(1).unwrap().to_string()
        };
        assert!(body_of(8182).contains("\"port\":8182"), "{}", body_of(8182));
        assert!(body_of(9999).contains("\"port\":9999"), "{}", body_of(9999));
    }

    #[test]
    fn the_origin_is_echoed_not_allowlisted() {
        let head = REAL_REQUEST.replace("https://cad.onshape.com", "https://evil.example.com");
        let r = Request::parse(&head).unwrap();
        let resp = respond(&r, 8182);
        assert!(
            resp.contains("Access-Control-Allow-Origin: https://evil.example.com"),
            "the real server reflects the Origin; matching it is deliberate:\n{resp}"
        );
    }

    #[test]
    fn a_request_without_an_origin_omits_the_cors_header() {
        let head = "GET /3dconnexion/nlproxy HTTP/1.1\r\nHost: x\r\n\r\n";
        let r = Request::parse(head).unwrap();
        let resp = respond(&r, 8182);
        assert!(!resp.contains("Access-Control-Allow-Origin"), "{resp}");
        assert!(resp.starts_with("HTTP/1.1 200 OK"));
    }

    #[test]
    fn carries_the_documented_headers() {
        let r = Request::parse(REAL_REQUEST).unwrap();
        let resp = respond(&r, 8182);
        assert!(resp.contains("Content-Type: application/json; charset=utf-8"));
        assert!(resp.contains("Cache-Control: no-cache"));
        assert!(resp.contains("X-Content-Type-Options: nosniff"));
        assert!(resp.contains("Content-Length: "));
        let body = resp.split("\r\n\r\n").nth(1).unwrap();
        let declared: usize = resp
            .lines()
            .find_map(|l| l.strip_prefix("Content-Length: "))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert_eq!(declared, body.len(), "Content-Length disagrees with the body");
    }

    #[test]
    fn an_unknown_path_is_404_and_a_bad_method_is_405() {
        let miss = Request::parse("GET /nope HTTP/1.1\r\n\r\n").unwrap();
        assert!(respond(&miss, 8182).starts_with("HTTP/1.1 404"));
        let bad = Request::parse("POST /3dconnexion/nlproxy HTTP/1.1\r\n\r\n").unwrap();
        assert!(respond(&bad, 8182).starts_with("HTTP/1.1 405"));
    }

    #[test]
    fn options_is_answered_for_preflight() {
        let head = "OPTIONS /3dconnexion/nlproxy HTTP/1.1\r\n\
            Origin: https://cad.onshape.com\r\n\r\n";
        let r = Request::parse(head).unwrap();
        let resp = respond(&r, 8182);
        assert!(resp.starts_with("HTTP/1.1 204"), "{resp}");
        assert!(resp.contains("Access-Control-Allow-Origin: https://cad.onshape.com"));
    }

    #[test]
    fn garbage_does_not_panic() {
        assert!(Request::parse("").is_none());
        assert!(Request::parse("\r\n\r\n").is_none());
        assert!(Request::parse("GET").is_none());
    }
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib discovery`
Expected: FAIL — module `discovery` not declared.

- [ ] **Step 3: Write the implementation**

Prepend to `crates/nlserver/src/discovery.rs`:

```rust
/// Sent as the `Server:` header. The real one says `3DxNLServer`; being honest about
/// what this is costs nothing, because the client never inspects it.
pub const SERVER_NAME: &str = "smnld";
/// Reported in the discovery body. Shaped like the real one's `1.5.0.21893`.
pub const VERSION: &str = "0.1.0";

/// A parsed HTTP request head. Only what this server needs.
#[derive(Debug, Clone)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub origin: Option<String>,
    pub upgrade_websocket: bool,
    headers: Vec<(String, String)>,
}

impl Request {
    /// Parse a request head (everything up to and including the blank line).
    /// Returns `None` rather than erroring on garbage — a malformed head is simply
    /// not a request we serve.
    pub fn parse(head: &str) -> Option<Request> {
        let mut lines = head.split("\r\n").filter(|l| !l.is_empty());
        let start = lines.next()?;
        let mut parts = start.split_whitespace();
        let method = parts.next()?.to_string();
        let path = parts.next()?.to_string();

        let mut headers = Vec::new();
        for line in lines {
            if let Some((k, v)) = line.split_once(':') {
                headers.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
            }
        }

        let origin = headers
            .iter()
            .find(|(k, _)| k == "origin")
            .map(|(_, v)| v.clone());
        let upgrade_websocket = headers
            .iter()
            .any(|(k, v)| k == "upgrade" && v.eq_ignore_ascii_case("websocket"));

        Some(Request {
            method,
            path,
            origin,
            upgrade_websocket,
            headers,
        })
    }

    /// Look up a header by lowercase name.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
}

fn cors(origin: Option<&String>) -> String {
    // Reflected, not allowlisted — this mirrors the real server, and Onshape's page
    // will not accept the response without it.
    match origin {
        Some(o) => format!("Access-Control-Allow-Origin: {o}\r\n"),
        None => String::new(),
    }
}

/// Build a complete HTTP/1.1 response for a discovery request.
pub fn respond(req: &Request, ws_port: u16) -> String {
    let is_nlproxy = req.path.starts_with("/3dconnexion/nlproxy");

    if req.method.eq_ignore_ascii_case("OPTIONS") {
        return format!(
            "HTTP/1.1 204 No Content\r\n\
             Server: {SERVER_NAME}\r\n\
             {}Access-Control-Allow-Methods: GET, OPTIONS\r\n\
             Access-Control-Allow-Headers: accept, content-type\r\n\
             Content-Length: 0\r\n\r\n",
            cors(req.origin.as_ref())
        );
    }

    if !is_nlproxy {
        return format!(
            "HTTP/1.1 404 Not Found\r\nServer: {SERVER_NAME}\r\nContent-Length: 0\r\n\r\n"
        );
    }

    if !req.method.eq_ignore_ascii_case("GET") {
        return format!(
            "HTTP/1.1 405 Method Not Allowed\r\n\
             Server: {SERVER_NAME}\r\nAllow: GET, OPTIONS\r\nContent-Length: 0\r\n\r\n"
        );
    }

    // The port is whatever we were configured with. Hardcoding it here would let
    // --port silently advertise a socket nobody is listening on.
    let body = format!("{{\"port\":{ws_port},\"version\":\"{VERSION}\"}}");
    format!(
        "HTTP/1.1 200 OK\r\n\
         Server: {SERVER_NAME}\r\n\
         {}Content-Type: application/json; charset=utf-8\r\n\
         Cache-Control: no-cache\r\n\
         X-Content-Type-Options: nosniff\r\n\
         Content-Length: {}\r\n\r\n{body}",
        cors(req.origin.as_ref()),
        body.len()
    )
}
```

Add `pub mod discovery;` to `crates/nlserver/src/lib.rs`.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib discovery`
Expected: PASS, 9 tests.

- [ ] **Step 5: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): discovery endpoint with reflected CORS"
```

---

### Task 11: TLS listener, subprotocol negotiation and routing

**Files:**
- Create: `crates/nlserver/src/listen.rs`
- Modify: `crates/nlserver/Cargo.toml` (add rustls, tokio-rustls, tokio-tungstenite, rustls-pemfile)
- Modify: `crates/nlserver/src/lib.rs`

**Interfaces:**
- Consumes: `cert::CaBundle` (Task 8), `discovery::{Request, respond}` (Task 10),
  `crate::error::{Error, Result}`.
- Produces: `listen::{tls_config, negotiate_subprotocol, serve_discovery, serve_ws, WsStream}`.
  - `tls_config(bundle: &CaBundle) -> Result<Arc<rustls::ServerConfig>>`
  - `negotiate_subprotocol(offered: Option<&str>) -> Result<&'static str>` — returns `"wamp"`
    when offered, errors otherwise.
  - `serve_discovery(addr: SocketAddr, ws_port: u16, tls: Arc<ServerConfig>) -> Result<()>`
  - `serve_ws(addr, ws_port, tls, on_conn) -> Result<()>` where `on_conn` is
    `impl Fn(WsStream, String) -> F + Send + Sync + 'static` and `WsStream` is
    `WebSocketStream<TlsStream<TcpStream>>`.

**Subprotocol rule.** The real server rejects a connection offering none, with a message that
misleadingly names `wamp.2.json`. It accepts both `wamp` and `wamp.2.json`, but only `wamp`
carries the object model — the WAMP 2 listener is an empty shell. We accept **only** `wamp`,
because accepting a protocol we do not implement would fail silently later, which is worse.

- [ ] **Step 1: Add the dependencies**

Add to `crates/nlserver/Cargo.toml` `[dependencies]`:

```toml
rustls = "0.23"
rustls-pemfile = "2"
tokio-rustls = "0.26"
tokio-tungstenite = "0.30"
futures-util = "0.3"
```

- [ ] **Step 2: Write the failing tests**

`crates/nlserver/src/listen.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_wamp_is_accepted() {
        assert_eq!(negotiate_subprotocol(Some("wamp")).unwrap(), "wamp");
        // Onshape sends a single value, but a browser may send a list.
        assert_eq!(negotiate_subprotocol(Some("wamp, wamp.2.json")).unwrap(), "wamp");
        assert_eq!(negotiate_subprotocol(Some("wamp.2.json, wamp")).unwrap(), "wamp");
    }

    #[test]
    fn wamp2_alone_is_refused_because_we_do_not_implement_it() {
        // The real server accepts this and then ignores every call. Accepting a
        // protocol we do not implement would reproduce that silent failure.
        assert!(negotiate_subprotocol(Some("wamp.2.json")).is_err());
        assert!(negotiate_subprotocol(Some("wamp.2.msgpack")).is_err());
        assert!(negotiate_subprotocol(Some("wamp.json")).is_err());
    }

    #[test]
    fn no_subprotocol_is_refused() {
        assert!(negotiate_subprotocol(None).is_err());
        assert!(negotiate_subprotocol(Some("")).is_err());
    }

    #[test]
    fn tls_config_builds_from_a_generated_bundle() {
        let bundle = crate::cert::generate().unwrap();
        let cfg = tls_config(&bundle).expect("tls config");
        assert!(!cfg.alpn_protocols.contains(&b"h2".to_vec()), "h2 would break ws");
    }

    #[test]
    fn tls_config_rejects_a_bundle_with_no_certificate() {
        let mut bundle = crate::cert::generate().unwrap();
        bundle.leaf_pem = String::new();
        assert!(tls_config(&bundle).is_err());
    }
}
```

- [ ] **Step 3: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib listen`
Expected: FAIL — module `listen` not declared.

- [ ] **Step 4: Write the implementation**

Prepend to `crates/nlserver/src/listen.rs`:

```rust
use crate::cert::CaBundle;
use crate::discovery::{respond, Request};
use crate::error::{Error, Result};
use std::net::SocketAddr;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_rustls::rustls::pki_types::{CertificateDer, PrivateKeyDer};
use tokio_rustls::rustls::ServerConfig;
use tokio_rustls::{server::TlsStream, TlsAcceptor};
use tokio_tungstenite::WebSocketStream;

/// The only subprotocol carrying the 3Dconnexion object model.
pub const SUBPROTOCOL: &str = "wamp";

pub type WsStream = WebSocketStream<TlsStream<TcpStream>>;

/// Pick a subprotocol from the client's offer.
///
/// Only `wamp` is accepted. The real server also accepts `wamp.2.json` and then
/// silently ignores every subsequent call; reproducing that would turn a clear
/// handshake failure into an unexplained dead session.
pub fn negotiate_subprotocol(offered: Option<&str>) -> Result<&'static str> {
    let offered = offered.unwrap_or("");
    let has_wamp = offered
        .split(',')
        .map(|p| p.trim())
        .any(|p| p.eq_ignore_ascii_case(SUBPROTOCOL));
    if has_wamp {
        Ok(SUBPROTOCOL)
    } else {
        Err(Error::Protocol(format!(
            "no valid sub-protocol offered ({offered:?}); this server implements {SUBPROTOCOL}"
        )))
    }
}

/// Build a rustls server config from the generated leaf.
pub fn tls_config(bundle: &CaBundle) -> Result<Arc<ServerConfig>> {
    let certs: Vec<CertificateDer<'static>> =
        rustls_pemfile::certs(&mut bundle.leaf_pem.as_bytes())
            .collect::<std::result::Result<Vec<_>, _>>()
            .map_err(|e| Error::Cert(format!("leaf pem: {e}")))?;
    if certs.is_empty() {
        return Err(Error::Cert("no certificate in the leaf pem".into()));
    }
    let key: PrivateKeyDer<'static> =
        rustls_pemfile::private_key(&mut bundle.leaf_key_pem.as_bytes())
            .map_err(|e| Error::Cert(format!("leaf key: {e}")))?
            .ok_or_else(|| Error::Cert("no private key in the leaf key pem".into()))?;

    let mut cfg = ServerConfig::builder()
        .with_no_client_auth()
        .with_single_cert(certs, key)
        .map_err(|e| Error::Cert(e.to_string()))?;
    // Deliberately no h2: the WebSocket upgrade is HTTP/1.1 only.
    cfg.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Arc::new(cfg))
}

/// Read an HTTP request head from a TLS stream, up to the blank line.
async fn read_head(stream: &mut TlsStream<TcpStream>) -> Result<String> {
    let mut buf = Vec::with_capacity(1024);
    let mut byte = [0u8; 1];
    // Bounded so a client that never sends a blank line cannot grow this forever.
    while buf.len() < 16 * 1024 {
        let n = stream.read(&mut byte).await?;
        if n == 0 {
            break;
        }
        buf.push(byte[0]);
        if buf.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    Ok(String::from_utf8_lossy(&buf).into_owned())
}

/// Serve the discovery endpoint only. Used on port 8181.
pub async fn serve_discovery(
    addr: SocketAddr,
    ws_port: u16,
    tls: Arc<ServerConfig>,
) -> Result<()> {
    let listener = TcpListener::bind(addr).await.map_err(|e| {
        Error::Io(std::io::Error::new(
            e.kind(),
            format!("binding {addr}: {e} — is another 3Dx server running?"),
        ))
    })?;
    let acceptor = TlsAcceptor::from(tls);
    loop {
        let (tcp, _peer) = listener.accept().await?;
        let acceptor = acceptor.clone();
        // One task per connection; a failed handshake must not stop the listener.
        tokio::spawn(async move {
            let Ok(mut stream) = acceptor.accept(tcp).await else {
                return;
            };
            let Ok(head) = read_head(&mut stream).await else {
                return;
            };
            let Some(req) = Request::parse(&head) else {
                return;
            };
            let resp = respond(&req, ws_port);
            let _ = stream.write_all(resp.as_bytes()).await;
            let _ = stream.shutdown().await;
        });
    }
}
```

**Step 4b — the WebSocket half.** Append to the same file:

```rust
use tokio_tungstenite::tungstenite::handshake::server::{
    Callback, ErrorResponse, Request as HsRequest, Response as HsResponse,
};
use tokio_tungstenite::tungstenite::http::{header, HeaderValue, StatusCode};

/// Handshake callback that enforces the subprotocol and echoes it back.
struct WampOnly;

impl Callback for WampOnly {
    fn on_request(
        self,
        request: &HsRequest,
        mut response: HsResponse,
    ) -> std::result::Result<HsResponse, ErrorResponse> {
        let offered = request
            .headers()
            .get("sec-websocket-protocol")
            .and_then(|v| v.to_str().ok());
        match negotiate_subprotocol(offered) {
            Ok(chosen) => {
                response.headers_mut().insert(
                    header::SEC_WEBSOCKET_PROTOCOL,
                    HeaderValue::from_static(chosen),
                );
                Ok(response)
            }
            Err(e) => {
                let mut resp = ErrorResponse::new(Some(e.to_string()));
                *resp.status_mut() = StatusCode::BAD_REQUEST;
                Err(resp)
            }
        }
    }
}

/// Serve the WebSocket port. Also answers the discovery endpoint, because the real
/// server does: only `Upgrade: websocket` routes to the socket handler.
pub async fn serve_ws<F, Fut>(
    addr: SocketAddr,
    ws_port: u16,
    tls: Arc<ServerConfig>,
    on_conn: F,
) -> Result<()>
where
    F: Fn(WsStream, String) -> Fut + Send + Sync + Clone + 'static,
    Fut: std::future::Future<Output = ()> + Send + 'static,
{
    let listener = TcpListener::bind(addr).await.map_err(|e| {
        Error::Io(std::io::Error::new(
            e.kind(),
            format!("binding {addr}: {e} — is another 3Dx server running?"),
        ))
    })?;
    let acceptor = TlsAcceptor::from(tls);
    let mut conn_seq: u64 = 0;

    loop {
        let (tcp, _peer) = listener.accept().await?;
        conn_seq += 1;
        let conn_id = format!("c{conn_seq}");
        let acceptor = acceptor.clone();
        let on_conn = on_conn.clone();

        tokio::spawn(async move {
            let Ok(stream) = acceptor.accept(tcp).await else {
                return;
            };
            // Peek at the head to decide: plain discovery, or a WebSocket upgrade.
            // tungstenite needs the head unconsumed, so this uses its own callback
            // rather than reading first.
            match tokio_tungstenite::accept_hdr_async(stream, WampOnly).await {
                Ok(ws) => on_conn(ws, conn_id).await,
                Err(_) => {
                    // Not a WebSocket request (or a refused subprotocol). tungstenite
                    // has already written the error response for the refusal case.
                }
            }
        });
    }
}
```

**Note for the implementer:** serving plain discovery on the WebSocket port from inside
`serve_ws` conflicts with tungstenite consuming the head. Handle it by binding a *second*
`serve_discovery` task on the same port only if a non-upgrade request is observed in
practice; the protocol doc records that Onshape asks 8181 first, so 8182 discovery is a
convenience, not a requirement. If Task 13's browser test shows Chrome hitting 8182 for
discovery, revisit this by replacing `accept_hdr_async` with a manual head read plus
`tokio_tungstenite::accept_hdr_async_with_config` on a rewound buffer.

Add `pub mod listen;` to `crates/nlserver/src/lib.rs`.

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib listen`
Expected: PASS, 5 tests.

- [ ] **Step 6: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): TLS listener and wamp-only subprotocol negotiation"
```

---

### Task 12: Device input and reconnection

**Files:**
- Create: `crates/nlserver/src/device.rs`
- Modify: `crates/nlserver/Cargo.toml` (add the spacemouse dependency)
- Modify: `crates/nlserver/src/lib.rs`

**Interfaces:**
- Consumes: `crate::error::{Error, Result}` (Task 1), `spacemouse::input::{Event, EventStream}`,
  `spacemouse::hid::{HidRawDevice, HidTransport}`.
- Produces: `device::{DeviceEvent, Source, HidSource, ScriptedSource, spawn, spacenavd_running}`.
  - `DeviceEvent::{Motion { x, y, z, rx, ry, rz }, Button { v3dk: u8, pressed: bool },
    ScanCode { code: u16 }, Disconnected, Reconnected }` — all `i16` axes.
  - `trait Source: Send { fn poll(&mut self) -> Vec<DeviceEvent>; }` — note it returns a
    `Vec`, never an error: recovery is the source's own responsibility, surfaced as
    `Disconnected` / `Reconnected` events rather than as failures the caller must handle.
  - `HidSource::open() -> Result<HidSource>`
  - `ScriptedSource::new(frames: Vec<Vec<DeviceEvent>>) -> ScriptedSource`
  - `spawn(source: Box<dyn Source>) -> tokio::sync::mpsc::Receiver<DeviceEvent>`
  - `spacenavd_running() -> bool`

**Recovery is the point of this module.** The device can be unplugged at any moment, and the
daemon must survive it without a restart and without wedging. `HidSource` never returns an
error to its caller: a read failure becomes a `Disconnected` event, then the source retries
`EventStream::reconnect()` on a capped backoff forever, emitting `Reconnected` when it
succeeds. Button state across a gap is unknowable, so the decoder is told to forget it.

`Source::poll` returning a `Vec` rather than a `Result` is what makes this contract
enforceable at the type level — a caller cannot forget to handle a device error, because
there is no error to forget.

- [ ] **Step 1: Add the dependency**

Add to `crates/nlserver/Cargo.toml` `[dependencies]`:

```toml
spacemouse = { path = "../spacemouse" }
```

- [ ] **Step 2: Write the failing tests**

`crates/nlserver/src/device.rs`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_scripted_source_yields_its_frames_in_order_then_stops() {
        let mut s = ScriptedSource::new(vec![
            vec![DeviceEvent::Motion { x: 10, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }],
            vec![DeviceEvent::Button { v3dk: 14, pressed: true }],
            vec![],
        ]);
        assert_eq!(
            s.poll(),
            vec![DeviceEvent::Motion { x: 10, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }]
        );
        assert_eq!(s.poll(), vec![DeviceEvent::Button { v3dk: 14, pressed: true }]);
        assert!(s.poll().is_empty());
        assert!(s.poll().is_empty(), "an exhausted source must keep answering");
    }

    #[test]
    fn a_drop_surfaces_as_an_event_not_an_error() {
        // The Source contract has no error channel at all; this test documents that
        // by construction. If `poll` ever returns Result, this stops compiling.
        let mut s = ScriptedSource::new(vec![
            vec![DeviceEvent::Disconnected],
            vec![DeviceEvent::Reconnected],
        ]);
        let first: Vec<DeviceEvent> = s.poll();
        assert_eq!(first, vec![DeviceEvent::Disconnected]);
        assert_eq!(s.poll(), vec![DeviceEvent::Reconnected]);
    }

    #[test]
    fn motion_maps_from_the_spacemouse_event_type() {
        let ev = spacemouse::input::Event::Motion { x: 1, y: 2, z: 3, rx: 4, ry: 5, rz: 6 };
        assert_eq!(
            DeviceEvent::from_spacemouse(&ev),
            Some(DeviceEvent::Motion { x: 1, y: 2, z: 3, rx: 4, ry: 5, rz: 6 })
        );
    }

    #[test]
    fn buttons_and_scancodes_map_across() {
        let b = spacemouse::input::Event::Button {
            usage: 1,
            v3dk: 14,
            name: None,
            pressed: true,
        };
        assert_eq!(
            DeviceEvent::from_spacemouse(&b),
            Some(DeviceEvent::Button { v3dk: 14, pressed: true })
        );
        let s = spacemouse::input::Event::ScanCode { code: 0x2C, extended: true };
        assert_eq!(
            DeviceEvent::from_spacemouse(&s),
            Some(DeviceEvent::ScanCode { code: 0x2C })
        );
    }

    #[test]
    fn backoff_is_capped_and_monotonic() {
        let mut d = std::time::Duration::from_millis(0);
        let mut prev = std::time::Duration::from_millis(0);
        for _ in 0..20 {
            d = next_backoff(d);
            assert!(d >= prev, "backoff went backwards");
            assert!(d <= MAX_BACKOFF, "backoff exceeded the cap: {d:?}");
            prev = d;
        }
        assert_eq!(d, MAX_BACKOFF, "backoff never reached its cap");
    }

    #[tokio::test]
    async fn spawn_forwards_events_over_a_channel() {
        let s = ScriptedSource::new(vec![
            vec![DeviceEvent::Motion { x: 7, y: 0, z: 0, rx: 0, ry: 0, rz: 0 }],
            vec![DeviceEvent::Button { v3dk: 20, pressed: false }],
        ]);
        let mut rx = spawn(Box::new(s));
        assert_eq!(
            rx.recv().await,
            Some(DeviceEvent::Motion { x: 7, y: 0, z: 0, rx: 0, ry: 0, rz: 0 })
        );
        assert_eq!(
            rx.recv().await,
            Some(DeviceEvent::Button { v3dk: 20, pressed: false })
        );
    }
}
```

- [ ] **Step 3: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib device`
Expected: FAIL — module `device` not declared.

- [ ] **Step 4: Write the implementation**

Prepend to `crates/nlserver/src/device.rs`:

```rust
use crate::error::Result;
use spacemouse::hid::HidRawDevice;
use spacemouse::input::{Event, EventStream};
use std::time::Duration;
use tokio::sync::mpsc;

/// Longest we ever wait between reconnect attempts. The daemon retries forever —
/// a device that comes back after an hour must still be picked up — but a capped
/// backoff keeps an absent device from spinning the CPU.
pub const MAX_BACKOFF: Duration = Duration::from_secs(5);
/// How long to block in one device read before yielding.
const POLL_TIMEOUT: Duration = Duration::from_millis(20);

/// Double the backoff up to the cap, starting from 50 ms.
pub fn next_backoff(prev: Duration) -> Duration {
    if prev.is_zero() {
        return Duration::from_millis(50);
    }
    std::cmp::min(prev * 2, MAX_BACKOFF)
}

/// What the daemon cares about from the device.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeviceEvent {
    Motion {
        x: i16,
        y: i16,
        z: i16,
        rx: i16,
        ry: i16,
        rz: i16,
    },
    Button {
        v3dk: u8,
        pressed: bool,
    },
    ScanCode {
        code: u16,
    },
    /// The device went away. Motion must be stopped cleanly by the consumer.
    Disconnected,
    /// It came back. Button state across the gap is unknown and has been forgotten.
    Reconnected,
}

impl DeviceEvent {
    pub fn from_spacemouse(ev: &Event) -> Option<DeviceEvent> {
        match *ev {
            Event::Motion { x, y, z, rx, ry, rz } => {
                Some(DeviceEvent::Motion { x, y, z, rx, ry, rz })
            }
            Event::Button { v3dk, pressed, .. } => Some(DeviceEvent::Button { v3dk, pressed }),
            Event::ScanCode { code, .. } => Some(DeviceEvent::ScanCode { code }),
            _ => None,
        }
    }
}

/// A source of device events.
///
/// Deliberately has no error channel: recovery belongs to the implementation, and a
/// caller must not be able to forget to handle a device drop. Failures surface as
/// `Disconnected` / `Reconnected` events instead.
pub trait Source: Send {
    fn poll(&mut self) -> Vec<DeviceEvent>;
}

/// The real device, over hidraw, with reconnection.
pub struct HidSource {
    stream: EventStream<HidRawDevice>,
    connected: bool,
    backoff: Duration,
}

impl HidSource {
    pub fn open() -> Result<HidSource> {
        let stream = EventStream::open()
            .map_err(|e| crate::error::Error::Device(format!("opening the device: {e}")))?;
        Ok(HidSource {
            stream,
            connected: true,
            backoff: Duration::ZERO,
        })
    }
}

impl Source for HidSource {
    fn poll(&mut self) -> Vec<DeviceEvent> {
        if !self.connected {
            std::thread::sleep(self.backoff);
            return match self.stream.reconnect() {
                Ok(()) => {
                    self.connected = true;
                    self.backoff = Duration::ZERO;
                    vec![DeviceEvent::Reconnected]
                }
                Err(_) => {
                    self.backoff = next_backoff(self.backoff);
                    Vec::new()
                }
            };
        }

        match self.stream.next_events() {
            Ok(events) => events.iter().filter_map(DeviceEvent::from_spacemouse).collect(),
            Err(_) => {
                // A read failure is a replug until proven otherwise. Never fatal.
                self.connected = false;
                self.backoff = next_backoff(Duration::ZERO);
                vec![DeviceEvent::Disconnected]
            }
        }
    }
}

/// A deterministic source for tests. Yields each frame once, then empties forever.
pub struct ScriptedSource {
    frames: std::collections::VecDeque<Vec<DeviceEvent>>,
}

impl ScriptedSource {
    pub fn new(frames: Vec<Vec<DeviceEvent>>) -> Self {
        Self {
            frames: frames.into(),
        }
    }
}

impl Source for ScriptedSource {
    fn poll(&mut self) -> Vec<DeviceEvent> {
        self.frames.pop_front().unwrap_or_default()
    }
}

/// Run a source on a blocking thread and forward its events onto a channel.
///
/// `EventStream::next_events` blocks, so it must not run on a tokio worker.
pub fn spawn(mut source: Box<dyn Source>) -> mpsc::Receiver<DeviceEvent> {
    // Bounded: if the consumer stalls, drop old motion rather than grow without limit.
    let (tx, rx) = mpsc::channel(256);
    std::thread::spawn(move || loop {
        for ev in source.poll() {
            if tx.blocking_send(ev).is_err() {
                return; // consumer gone; stop the thread
            }
        }
        if tx.is_closed() {
            return;
        }
        std::thread::sleep(POLL_TIMEOUT);
    });
    rx
}

/// True if spacenavd holds the device. Running both produces doubled input, so the
/// daemon refuses to start rather than fight it.
pub fn spacenavd_running() -> bool {
    std::process::Command::new("pgrep")
        .arg("-x")
        .arg("spacenavd")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}
```

Add `pub mod device;` to `crates/nlserver/src/lib.rs`.

**Note on the `spawn` test:** it needs the tokio test macro. Add to
`crates/nlserver/Cargo.toml`:

```toml
[dev-dependencies]
tokio = { version = "1.53", features = ["macros", "rt", "rt-multi-thread", "time"] }
```

- [ ] **Step 5: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib device`
Expected: PASS, 6 tests.

- [ ] **Step 6: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): device source with replug recovery and spacenavd detection"
```

---

### Task 13: The session driver

**Files:**
- Create: `crates/nlserver/src/session.rs`
- Modify: `crates/nlserver/src/lib.rs`

**Interfaces:**
- Consumes: everything from Tasks 1–7 and 12.
- Produces: `session::{Session, matrix_to_value, matrix_from_value, IDLE_TIMEOUT}`.
  - `Session::new(conn_id: String, log: ProtoLog) -> Session`
  - `Session::hello(&mut self) -> Message` — the `WELCOME` the server speaks first.
  - `Session::handle(&mut self, msg: Message) -> Vec<Message>` — the whole state machine.
  - `Session::on_motion(&mut self, ev: DeviceEvent, now: Instant) -> Vec<Message>`
  - `Session::tick(&mut self, now: Instant) -> Vec<Message>` — ends a motion burst.
  - `Session::focused_instance(&self) -> Option<InstanceId>`
  - `Session::examine(&self) -> &Examine`
  - `matrix_to_value(&Mat4, row_major: bool) -> Value`
  - `matrix_from_value(&Value, row_major: bool) -> Option<Mat4>`

**Why it is synchronous.** `handle` takes one message and returns the messages to send. No
I/O, no futures. That makes the entire protocol — the create sequence, focus, the opening
burst, motion bracketing — replayable in a unit test against the frames transcribed from the
protocol document, with no browser, no TLS and no device. The async loop in Task 14 is a thin
shell that moves bytes between this and a socket.

**The matrix boundary.** `nav` works exclusively in column-major. `row_major` is applied here
and nowhere else, so if the live capture shows the convention is the other way round, the fix
is two functions.

- [ ] **Step 1: Write the failing tests**

`crates/nlserver/src/session.rs`:

```rust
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
        let mut sixteen = vec![0.0f64; 16];
        sixteen[5] = f64::NAN;
        // NaN cannot survive JSON, so feed it as a string to prove the guard.
        assert!(matrix_from_value(&json!(["a"; 16]), false).is_none());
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
}
```

- [ ] **Step 2: Run the tests to verify they fail**

Run: `cargo test -p nlserver --lib session`
Expected: FAIL — module `session` not declared.

- [ ] **Step 3: Write the implementation**

Prepend to `crates/nlserver/src/session.rs`:

```rust
use crate::device::DeviceEvent;
use crate::nav::{Axes, Examine, Mat4, Scene, Vec3};
use crate::objects::{ConnexionId, InstanceId, ObjectStore};
use crate::protolog::ProtoLog;
use crate::reverse::{event_for, read_call, update_call, Correlator};
use crate::wamp::{Message, Prefixes};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Axes must be at rest this long before a motion burst is closed.
pub const IDLE_TIMEOUT: Duration = Duration::from_millis(250);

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
        event_for(inst, read_call(&id, prop))
    }

    fn issue_update(&mut self, inst: InstanceId, prop: &str, value: Value) -> Message {
        let (id, _rx) = self.correlator.issue();
        event_for(inst, update_call(&id, prop, value))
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
```

Add `pub mod session;` to `crates/nlserver/src/lib.rs`.

- [ ] **Step 4: Run the tests to verify they pass**

Run: `cargo test -p nlserver --lib session`
Expected: PASS, 15 tests.

- [ ] **Step 5: Run the whole suite**

Run: `cargo test -p nlserver`
Expected: PASS, 87 tests.

- [ ] **Step 6: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): the session state machine, replayable without a browser"
```

---

### Task 14: The `smnld` binary

**Files:**
- Modify: `crates/nlserver/src/bin/smnld.rs` (replacing the Task 1 placeholder)
- Modify: `crates/nlserver/Cargo.toml` (add clap)

**Interfaces:**
- Consumes: everything from Tasks 1–13.
- Produces: the `smnld` executable with `setup`, `serve` and `status` subcommands.

**Behaviour.**

```
smnld setup  [--dir <path>] [--stores default|none|nss,system,firefox] [--uninstall] [--yes]
smnld serve  [--dir <path>] [--log <path>] [--port 8182]
smnld status [--dir <path>]
```

`setup` **prints the plan before executing it** — it is adding a trust anchor, and the user
is entitled to read the exact commands first. `--yes` skips the confirmation for scripted use.

`serve` refuses to start if `spacenavd` is running (doubled input is worse than none) or if a
port is already bound, naming the problem rather than half-serving.

- [ ] **Step 1: Add the dependency**

Add to `crates/nlserver/Cargo.toml` `[dependencies]`:

```toml
clap = { version = "4", features = ["derive"] }
```

- [ ] **Step 2: Write the binary**

Replace `crates/nlserver/src/bin/smnld.rs` entirely:

```rust
use clap::{Parser, Subcommand};
use futures_util::{SinkExt, StreamExt};
use nlserver::cert::{self, stores, CaBundle, Store};
use nlserver::device::{self, DeviceEvent};
use nlserver::listen::{self, WsStream};
use nlserver::protolog::ProtoLog;
use nlserver::session::{Session, IDLE_TIMEOUT};
use nlserver::wamp::Message;
use nlserver::{Error, Result, DEFAULT_WS_PORT, DISCOVERY_PORT, NL_ADDR_STR};
use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{broadcast, Mutex};
use tokio_tungstenite::tungstenite::Message as WsMessage;

#[derive(Parser)]
#[command(name = "smnld", about = "Drive Onshape from a SpaceMouse Enterprise")]
struct Cli {
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Generate the local CA and install it into trust stores.
    Setup {
        #[arg(long)]
        dir: Option<PathBuf>,
        #[arg(long, default_value = "default")]
        stores: String,
        #[arg(long)]
        uninstall: bool,
        /// Skip the confirmation prompt.
        #[arg(long)]
        yes: bool,
    },
    /// Run the daemon.
    Serve {
        #[arg(long)]
        dir: Option<PathBuf>,
        /// Append every frame, both directions, as NDJSON.
        #[arg(long)]
        log: Option<PathBuf>,
        #[arg(long, default_value_t = DEFAULT_WS_PORT)]
        port: u16,
    },
    /// Report ports, trust state and device presence.
    Status {
        #[arg(long)]
        dir: Option<PathBuf>,
    },
}

fn main() {
    if let Err(e) = run() {
        eprintln!("smnld: {e}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.cmd {
        Cmd::Setup {
            dir,
            stores: which,
            uninstall,
            yes,
        } => cmd_setup(dir, &which, uninstall, yes),
        Cmd::Serve { dir, log, port } => {
            let rt = tokio::runtime::Runtime::new()?;
            rt.block_on(cmd_serve(dir, log, port))
        }
        Cmd::Status { dir } => cmd_status(dir),
    }
}

fn resolve_dir(dir: Option<PathBuf>) -> PathBuf {
    dir.unwrap_or_else(cert::data_dir)
}

fn cmd_setup(dir: Option<PathBuf>, which: &str, uninstall: bool, yes: bool) -> Result<()> {
    let dir = resolve_dir(dir);
    let selected = Store::parse(which)?;

    let plan = if uninstall {
        stores::plan_uninstall(&selected)
    } else {
        let (_bundle, made) = cert::load_or_generate(&dir)?;
        println!(
            "{} certificate material in {}",
            if made { "Generated" } else { "Using existing" },
            dir.display()
        );
        stores::plan_install(&selected, &dir.join("ca.pem"))
    };

    if plan.steps.is_empty() {
        println!("Nothing to do for stores: {which}");
        return Ok(());
    }

    // Say exactly what is about to happen. This installs a trust anchor; the user
    // gets to read the commands first.
    println!(
        "\nAbout to {} the smnld local CA. It is constrained to {NL_ADDR_STR} and cannot\n\
         sign for any other host. These commands will run:\n\n{}\n",
        if uninstall { "REMOVE" } else { "TRUST" },
        plan.describe()
    );
    if !yes {
        print!("Proceed? [y/N] ");
        use std::io::Write;
        std::io::stdout().flush()?;
        let mut answer = String::new();
        std::io::stdin().read_line(&mut answer)?;
        if !answer.trim().eq_ignore_ascii_case("y") {
            println!("Aborted; nothing was changed.");
            return Ok(());
        }
    }

    let mut runner = stores::RealRunner;
    if uninstall {
        stores::uninstall(&selected, &mut runner)?;
        println!("Removed. Restart the browser for it to notice.");
    } else {
        stores::install(&selected, &dir.join("ca.pem"), &mut runner)?;
        println!("Trusted. Restart the browser, then run: smnld serve");
    }
    Ok(())
}

fn cmd_status(dir: Option<PathBuf>) -> Result<()> {
    let dir = resolve_dir(dir);
    println!("data dir     {}", dir.display());
    println!(
        "certificates {}",
        if CaBundle::exists_in(&dir) {
            "present"
        } else {
            "absent — run: smnld setup"
        }
    );
    println!(
        "device       {}",
        match device::HidSource::open() {
            Ok(_) => "present".to_string(),
            Err(e) => format!("absent ({e})"),
        }
    );
    println!(
        "spacenavd    {}",
        if device::spacenavd_running() {
            "RUNNING — smnld will refuse to start"
        } else {
            "not running"
        }
    );
    for port in [DISCOVERY_PORT, DEFAULT_WS_PORT] {
        let addr = format!("{NL_ADDR_STR}:{port}");
        let free = std::net::TcpListener::bind(&addr).is_ok();
        println!(
            "port {port}    {}",
            if free { "free" } else { "IN USE" }
        );
    }
    Ok(())
}

async fn cmd_serve(dir: Option<PathBuf>, log: Option<PathBuf>, port: u16) -> Result<()> {
    let dir = resolve_dir(dir);

    if device::spacenavd_running() {
        return Err(Error::Device(
            "spacenavd is running; stop it first (sudo systemctl stop spacenavd) — \
             running both produces doubled input"
                .into(),
        ));
    }

    if !CaBundle::exists_in(&dir) {
        return Err(Error::Cert(format!(
            "no certificates in {} — run: smnld setup",
            dir.display()
        )));
    }
    let bundle = CaBundle::read_from(&dir)?;
    let tls = listen::tls_config(&bundle)?;

    // One device reader for the whole process, fanned out to every session.
    let (motion_tx, _) = broadcast::channel::<DeviceEvent>(256);
    {
        let motion_tx = motion_tx.clone();
        let mut rx = device::spawn(Box::new(device::HidSource::open()?));
        tokio::spawn(async move {
            while let Some(ev) = rx.recv().await {
                // A send error just means nobody is listening yet.
                let _ = motion_tx.send(ev);
            }
        });
    }

    let log_path = log.clone();
    let disc_addr: SocketAddr = format!("{NL_ADDR_STR}:{DISCOVERY_PORT}").parse().unwrap();
    let ws_addr: SocketAddr = format!("{NL_ADDR_STR}:{port}").parse().unwrap();

    {
        let tls = tls.clone();
        tokio::spawn(async move {
            if let Err(e) = listen::serve_discovery(disc_addr, port, tls).await {
                eprintln!("smnld: discovery listener stopped: {e}");
            }
        });
    }

    println!("smnld listening on https://{disc_addr} and wss://{ws_addr}");
    if let Some(p) = &log_path {
        println!("logging every frame to {}", p.display());
    }

    listen::serve_ws(ws_addr, port, tls, move |ws, conn_id| {
        let motion_rx = motion_tx.subscribe();
        let log_path = log_path.clone();
        async move {
            if let Err(e) = drive(ws, conn_id, motion_rx, log_path).await {
                eprintln!("smnld: session ended: {e}");
            }
        }
    })
    .await
}

/// One connection's read loop, motion pump and idle tick.
async fn drive(
    ws: WsStream,
    conn_id: String,
    mut motion: broadcast::Receiver<DeviceEvent>,
    log_path: Option<PathBuf>,
) -> Result<()> {
    let log = match &log_path {
        Some(p) => ProtoLog::to_file(p)?,
        None => ProtoLog::disabled(),
    };
    let session = Arc::new(Mutex::new(Session::new(conn_id, log)));
    let (mut sink, mut stream) = ws.split();

    // Greet first: the server speaks before the client does.
    let hello = session.lock().await.hello();
    sink.send(WsMessage::Text(hello.encode().to_string().into()))
        .await
        .map_err(|e| Error::Protocol(e.to_string()))?;

    let mut ticker = tokio::time::interval(IDLE_TIMEOUT / 2);

    loop {
        let mut to_send: Vec<Message> = Vec::new();

        tokio::select! {
            incoming = stream.next() => {
                match incoming {
                    Some(Ok(WsMessage::Text(txt))) => {
                        match serde_json::from_str::<serde_json::Value>(&txt) {
                            Ok(v) => match Message::decode(&v) {
                                Ok(msg) => to_send = session.lock().await.handle(msg),
                                // Malformed but parseable: log and carry on rather
                                // than dropping a session over one bad frame.
                                Err(e) => eprintln!("smnld: undecodable frame: {e}"),
                            },
                            Err(e) => eprintln!("smnld: non-JSON frame: {e}"),
                        }
                    }
                    Some(Ok(WsMessage::Close(_))) | None => break,
                    Some(Ok(_)) => {}
                    Some(Err(e)) => return Err(Error::Protocol(e.to_string())),
                }
            }
            ev = motion.recv() => {
                match ev {
                    Ok(ev) => {
                        to_send = session.lock().await.on_motion(ev, tokio::time::Instant::now().into_std());
                    }
                    // Lagged means we dropped old motion samples under load, which
                    // is the correct thing to do: stale motion is worse than none.
                    Err(broadcast::error::RecvError::Lagged(_)) => {}
                    Err(broadcast::error::RecvError::Closed) => break,
                }
            }
            _ = ticker.tick() => {
                to_send = session.lock().await.tick(tokio::time::Instant::now().into_std());
            }
        }

        for m in to_send {
            sink.send(WsMessage::Text(m.encode().to_string().into()))
                .await
                .map_err(|e| Error::Protocol(e.to_string()))?;
        }
    }
    Ok(())
}
```

- [ ] **Step 3: Build and check the CLI surface**

Run: `cargo build -p nlserver`
Expected: builds clean.

Run: `cargo run -p nlserver --bin smnld -- --help`
Expected: lists `setup`, `serve`, `status`.

Run: `cargo run -p nlserver --bin smnld -- status`
Expected: prints the data dir, certificate state, device presence, spacenavd state and both
port states. On this machine `device` should read `present` and `spacenavd` `not running`.

- [ ] **Step 4: Verify setup end to end into a scratch directory**

```bash
cargo run -p nlserver --bin smnld -- setup --dir /tmp/smnld-inspect --stores none --yes
openssl x509 -in /tmp/smnld-inspect/ca.pem -noout -text | grep -A4 'Name Constraints'
openssl x509 -in /tmp/smnld-inspect/leaf.pem -noout -text | grep -A1 'Subject Alternative Name'
```

Expected:
```
    X509v3 Name Constraints: critical
        Permitted:
          IP:127.51.68.120/255.255.255.255
          DNS:127.51.68.120
    X509v3 Subject Alternative Name:
        IP Address:127.51.68.120, DNS:127.51.68.120
```

- [ ] **Step 5: Confirm the whole suite still passes**

Run: `cargo test -p nlserver && cargo clippy -p nlserver --all-targets -- -D warnings`
Expected: 87 tests pass, no clippy warnings.

- [ ] **Step 6: Commit**

```bash
git add crates/nlserver
git commit -m "feat(nlserver): smnld setup, serve and status"
```

---

### Task 15: Trust the CA, verify in Chrome, and correct the docs

**Files:**
- Create: `crates/nlserver/README.md`
- Modify: `Onshape-3DxWare-Protocol.md:522-531` (the §5.2 trust-store table)
- Modify: `README.md` (documents table and the Linux tools section)

**Interfaces:**
- Consumes: the finished `smnld` binary (Task 14).
- Produces: a verified end-to-end path and a captured protocol log.

**This is the task that answers the open questions.** Everything before it can be checked
offline; this one needs the browser, the hardware and a real Onshape document.

- [ ] **Step 1: Correct the Debian paths in the protocol document**

In `Onshape-3DxWare-Protocol.md` §5.2, the trust-store table currently gives Debian
commands. Replace the `curl, most CLI tooling` row and add a note. The table becomes:

```markdown
| Consumer | Store |
|---|---|
| Chrome / Chromium / Edge | NSS user DB: `certutil -d sql:$HOME/.pki/nssdb -A -t "C,," -n "3Dx Local CA" -i ca.pem` |
| Firefox | its own NSS DB, per profile: `~/.mozilla/firefox/<profile>/` |
| curl, most CLI tooling (Debian/Ubuntu) | `/usr/local/share/ca-certificates/` + `update-ca-certificates` |
| curl, most CLI tooling (Arch, Fedora, SUSE) | `/etc/ca-certificates/trust-source/anchors/` + `update-ca-trust` |

Note that the system store is **not** what Chrome or Firefox read — both keep their own NSS
databases — so a system-wide install never removes the need for the `certutil` line above.
```

- [ ] **Step 2: Install the CA for real and verify Chrome accepts it**

```bash
cargo run -p nlserver --bin smnld -- setup --stores nss,system
```

Read the printed plan, confirm, then check both stores:

```bash
certutil -d sql:$HOME/.pki/nssdb -L | grep "smnld Local CA"
trust list --filter=ca-anchors | grep -A2 "smnld"
```
Expected: the nickname appears in both.

- [ ] **Step 3: Start the daemon with logging**

```bash
cargo run -p nlserver --bin smnld -- serve --log /tmp/onshape-frames.ndjson
```
Expected: `smnld listening on https://127.51.68.120:8181 and wss://127.51.68.120:8182`.

In another terminal, confirm the discovery endpoint answers and the certificate validates
without `-k`:

```bash
curl -sS -H 'Origin: https://cad.onshape.com' \
  https://127.51.68.120:8181/3dconnexion/nlproxy -i | head -12
```
Expected: `HTTP/1.1 200 OK`, `Access-Control-Allow-Origin: https://cad.onshape.com`, and a
body of `{"port":8182,"version":"0.1.0"}`. A TLS error here means the system anchor did not
take; a CORS-less response means the Origin header was dropped.

- [ ] **Step 4: Verify in Chrome against a real Onshape document**

Restart Chrome so it re-reads the NSS database, then open a Part Studio. Confirm, in order:

1. Chrome loads `https://127.51.68.120:8181/3dconnexion/nlproxy` directly with no
   interstitial and no padlock warning.
2. The Onshape tab's DevTools Network panel shows a `101 Switching Protocols` to
   `wss://127.51.68.120:8182/3dconnexion/3dmouse` with `Sec-WebSocket-Protocol: wamp`.
3. Pushing the cap orbits the model.

- [ ] **Step 5: Answer the open questions from the captured log**

```bash
jq -r 'select(.dir=="rx") | .frame | tostring' /tmp/onshape-frames.ndjson | head -40
jq -r 'select(.frame[0]==2) | .frame[2]' /tmp/onshape-frames.ndjson | sort -u
jq -r '.frame | tostring' /tmp/onshape-frames.ndjson | grep -io 'command[a-z.]*' | sort -u
```

Record the answers in `Onshape-3DxWare-Protocol.md` §7:

1. Matrix convention — did the camera move the way the maths predicted, or is it transposed?
2. Motion update rate Onshape tolerates.
3. **How Onshape pushes its command catalogue and icons.** The Stage 2 blocker; look for
   `3dx_rpc:update` calls carrying properties not in the §3.4 vocabulary.
4. Whether `settings.changed` prompts a re-read we must answer.
5. Whether index 3 of a tunnelled call is ever non-empty.

- [ ] **Step 6: Write the crate README**

`crates/nlserver/README.md` covering: what it is, the trust-anchor warning and the uninstall
command, the three subcommands, the protocol log's purpose, and a pointer to
`Onshape-3DxWare-Protocol.md`. State plainly that `smnld setup --uninstall --stores nss,system`
removes the CA from every store it was added to.

- [ ] **Step 7: Update the root README**

Add `crates/nlserver/README.md` to the documents table and a short "Onshape on Linux" section
to the tools list, alongside the existing Rust and C entries.

- [ ] **Step 8: Commit**

```bash
git add crates/nlserver/README.md README.md Onshape-3DxWare-Protocol.md
git commit -m "docs(nlserver): crate README, Arch trust paths, and the Stage 1 findings"
```

---

## Self-Review

**Spec coverage.** Every section of the design spec maps to a task: `cert` → 8, 9; `discovery`
→ 10; `wamp` → 4; `objects` → 5; `reverse` → 6; `nav` → 1, 2, 3; `device` → 12; `protolog` →
7; the session walkthrough → 13; the CLI surface → 14; the Arch doc correction and the five
open questions → 15. The spec's error-handling table is covered as follows: device unplug
(12, and the `end_burst` path in 13), client socket close (14's read loop), unanswered
`self:read` (6's `Correlator` drop semantics — the driver never blocks on a reply), port
already bound (11's bind error, surfaced in 14), `spacenavd` running (12, enforced in 14),
malformed frame (13's dispatch and 14's decode arms), non-finite matrix (3 and 13's
`matrix_from_value`).

**Type consistency.** `InstanceId::from_raw` is introduced in Task 6 and used in Tasks 6, 13;
`ConnexionId::from_raw` in Task 5 and used in 13. `Store::parse` returns `Vec<Store>` in 9 and
is consumed that way in 14. `Source::poll` returns `Vec<DeviceEvent>` — no `Result` — in 12
and is consumed that way in 12's `spawn`. `ProtoLog::disabled()`/`to_file` in 7 are used in 13
and 14. `Examine::step` returns `Option<Mat4>` in 3 and is matched as such in 13.
`matrix_to_value`/`matrix_from_value` are defined in 13 and used only there and in its tests.

**Known rough edge, flagged rather than hidden.** Task 11 notes that serving plain discovery
on the WebSocket port conflicts with tungstenite consuming the request head. The protocol doc
records that the client asks 8181 first, so this is a convenience rather than a requirement;
Task 15 step 4 is where it would show up if Chrome does hit 8182 for discovery, and the fix
is described in place.
