//! Small vector, affine-matrix and random-number helpers.
use std::ops::{Add, Mul, Sub};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}
pub const fn v3(x: f32, y: f32, z: f32) -> V3 {
    V3 { x, y, z }
}
impl Add for V3 {
    type Output = V3;
    fn add(self, o: V3) -> V3 {
        v3(self.x + o.x, self.y + o.y, self.z + o.z)
    }
}
impl Sub for V3 {
    type Output = V3;
    fn sub(self, o: V3) -> V3 {
        v3(self.x - o.x, self.y - o.y, self.z - o.z)
    }
}
impl Mul<f32> for V3 {
    type Output = V3;
    fn mul(self, k: f32) -> V3 {
        v3(self.x * k, self.y * k, self.z * k)
    }
}
impl V3 {
    pub fn dot(self, o: V3) -> f32 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        v3(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f32 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        self * (1.0 / self.len().max(1e-6))
    }
    /// Distance on the ground plane.
    pub fn flat(self, o: V3) -> f32 {
        ((self.x - o.x).powi(2) + (self.z - o.z).powi(2)).sqrt()
    }
}

/// Affine transform stored as three rows of four.
#[derive(Clone, Copy, Debug)]
pub struct M(pub [f32; 12]);
impl M {
    pub const ID: M = M([1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0.]);
    pub fn at(x: f32, y: f32, z: f32) -> M {
        M([1., 0., 0., x, 0., 1., 0., y, 0., 0., 1., z])
    }
    pub fn mul(&self, b: &M) -> M {
        let (a, b) = (&self.0, &b.0);
        let mut o = [0.0; 12];
        for r in 0..3 {
            for c in 0..4 {
                o[r * 4 + c] = a[r * 4] * b[c] + a[r * 4 + 1] * b[4 + c] + a[r * 4 + 2] * b[8 + c];
            }
            o[r * 4 + 3] += a[r * 4 + 3];
        }
        M(o)
    }
    pub fn mv(&self, x: f32, y: f32, z: f32) -> M {
        self.mul(&M::at(x, y, z))
    }
    /// Yaw. Forward at zero is +Z, so forward is (sin, 0, cos).
    pub fn ry(&self, a: f32) -> M {
        let (s, c) = a.sin_cos();
        self.mul(&M([c, 0., s, 0., 0., 1., 0., 0., -s, 0., c, 0.]))
    }
    /// Pitch. Positive tips the nose down.
    pub fn rx(&self, a: f32) -> M {
        let (s, c) = a.sin_cos();
        self.mul(&M([1., 0., 0., 0., 0., c, -s, 0., 0., s, c, 0.]))
    }
    pub fn rz(&self, a: f32) -> M {
        let (s, c) = a.sin_cos();
        self.mul(&M([c, -s, 0., 0., s, c, 0., 0., 0., 0., 1., 0.]))
    }
    pub fn sc(&self, x: f32, y: f32, z: f32) -> M {
        self.mul(&M([x, 0., 0., 0., 0., y, 0., 0., 0., 0., z, 0.]))
    }
    pub fn s1(&self, k: f32) -> M {
        self.sc(k, k, k)
    }
    pub fn p(&self, v: V3) -> V3 {
        let m = &self.0;
        v3(
            m[0] * v.x + m[1] * v.y + m[2] * v.z + m[3],
            m[4] * v.x + m[5] * v.y + m[6] * v.z + m[7],
            m[8] * v.x + m[9] * v.y + m[10] * v.z + m[11],
        )
    }
    pub fn d(&self, v: V3) -> V3 {
        let m = &self.0;
        v3(
            m[0] * v.x + m[1] * v.y + m[2] * v.z,
            m[4] * v.x + m[5] * v.y + m[6] * v.z,
            m[8] * v.x + m[9] * v.y + m[10] * v.z,
        )
    }
}

/// Column-major 4x4, as WebGL wants it.
pub type M4 = [f32; 16];
pub fn m4mul(a: &M4, b: &M4) -> M4 {
    let mut o = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            o[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    o
}
pub fn persp(fovy: f32, aspect: f32, n: f32, f: f32) -> M4 {
    let t = 1.0 / (fovy / 2.0).tan();
    let mut m = [0.0; 16];
    m[0] = t / aspect;
    m[5] = t;
    m[10] = (f + n) / (n - f);
    m[11] = -1.0;
    m[14] = 2.0 * f * n / (n - f);
    m
}
pub fn ortho(hw: f32, hh: f32, n: f32, f: f32) -> M4 {
    let mut m = [0.0; 16];
    m[0] = 1.0 / hw;
    m[5] = 1.0 / hh;
    m[10] = 2.0 / (n - f);
    m[14] = (f + n) / (n - f);
    m[15] = 1.0;
    m
}
/// Returns the view matrix with the camera's right and up vectors.
pub fn look(eye: V3, at: V3) -> (M4, V3, V3) {
    let f = (at - eye).norm();
    let r = f.cross(v3(0., 1., 0.)).norm();
    let u = r.cross(f);
    (
        [
            r.x, u.x, -f.x, 0., r.y, u.y, -f.y, 0., r.z, u.z, -f.z, 0., -r.dot(eye), -u.dot(eye), f.dot(eye), 1.,
        ],
        r,
        u,
    )
}

#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E3779B97F4A7C15) ^ 0xD1B54A32D192ED03 | 1)
    }
    pub fn u(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as u32
    }
    /// 0..1
    pub fn f(&mut self) -> f32 {
        (self.u() >> 8) as f32 / 16777216.0
    }
    pub fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
    pub fn i(&mut self, n: usize) -> usize {
        (self.u() as usize) % n.max(1)
    }
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
pub fn mix3(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [lerp(a[0], b[0], t), lerp(a[1], b[1], t), lerp(a[2], b[2], t)]
}
/// Turns `a` toward `b` by at most `step` radians.
pub fn turn(a: f32, b: f32, step: f32) -> f32 {
    use std::f32::consts::{PI, TAU};
    let d = (b - a + PI).rem_euclid(TAU) - PI;
    a + d.clamp(-step, step)
}
fn hash(x: i32, y: i32) -> f32 {
    let mut h = (x.wrapping_mul(374761393)).wrapping_add(y.wrapping_mul(668265263)) as u32;
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65535.0
}
pub fn noise(x: f32, y: f32) -> f32 {
    let (ix, iy) = (x.floor(), y.floor());
    let (fx, fy) = (x - ix, y - iy);
    let (sx, sy) = (fx * fx * (3. - 2. * fx), fy * fy * (3. - 2. * fy));
    let (i, j) = (ix as i32, iy as i32);
    lerp(
        lerp(hash(i, j), hash(i + 1, j), sx),
        lerp(hash(i, j + 1), hash(i + 1, j + 1), sx),
        sy,
    )
}
pub fn fbm(x: f32, y: f32) -> f32 {
    noise(x, y) * 0.55 + noise(x * 2.1 + 7., y * 2.1) * 0.28 + noise(x * 4.3, y * 4.3 + 3.) * 0.17
}
