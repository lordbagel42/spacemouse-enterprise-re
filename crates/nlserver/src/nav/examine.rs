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

    #[test]
    fn translation_uses_the_new_rotation_not_the_old() {
        // Rotation and translation in the SAME step() call -- the case that would
        // expose a "translate in the OLD camera frame" bug. The camera starts AT the
        // pivot, so the orbit term (which moves pos toward/around the pivot) is
        // exactly zero; any resulting displacement comes purely from mapping `v`
        // through a rotation. A quarter turn about z combined with translation along
        // local x gives two predictions that differ by more than rounding: the new
        // frame (R' = R*deltaR) puts the displacement on +y, the old frame (R) would
        // leave it on +x.
        let mut e = Examine::new();
        e.set_scene(Scene::new(Vec3::zero(), 1.0));
        e.set_camera(Mat4::identity()); // camera at the pivot, identity rotation
        let dt = 1.0;
        // Choose rz so that K_R * dt * rz is exactly a quarter turn.
        let rz = std::f64::consts::FRAC_PI_2 / (Examine::K_R * dt);
        e.step(Axes { tx: 1.0, rz, ..Default::default() }, dt);
        let pos = e.camera().position();
        // Correct (new-frame) prediction: local-x displacement of K_T*diagonal*dt =
        // 0.5, rotated by the quarter turn onto +y. Buggy (old-frame) code would
        // instead leave it at (0.5, 0.0, 0.0).
        assert!((pos.x - 0.0).abs() < 1e-9, "x was {}", pos.x);
        assert!((pos.y - 0.5).abs() < 1e-9, "y was {}", pos.y);
        assert!((pos.z - 0.0).abs() < 1e-9, "z was {}", pos.z);
    }
}
