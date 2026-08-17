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

    // Named to match the brief's interface rather than `std::ops::Add`/`Sub`; these
    // are plain inherent methods (Vec3 implements neither trait), so the name only
    // looks ambiguous to clippy's heuristic, not to the compiler.
    #[allow(clippy::should_implement_trait)]
    pub fn add(self, o: Vec3) -> Vec3 {
        Vec3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }

    #[allow(clippy::should_implement_trait)]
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
