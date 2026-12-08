use std::ops::{Add, AddAssign, Mul, MulAssign, Neg, Sub, SubAssign};

/// Vetor 3D em precisão dupla (`f64`) para o solver interno de física (`FixedUpdate`).
/// Possui a mesma API de `bevy::math::DVec3`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct DVec3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl DVec3 {
    pub const ZERO: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };
    pub const X: Self = Self {
        x: 1.0,
        y: 0.0,
        z: 0.0,
    };
    pub const Y: Self = Self {
        x: 0.0,
        y: 1.0,
        z: 0.0,
    };
    pub const Z: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };

    #[inline]
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }

    #[inline]
    pub fn dot(self, rhs: Self) -> f64 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    #[inline]
    pub fn cross(self, rhs: Self) -> Self {
        Self {
            x: self.y * rhs.z - self.z * rhs.y,
            y: self.z * rhs.x - self.x * rhs.z,
            z: self.x * rhs.y - self.y * rhs.x,
        }
    }

    #[inline]
    pub fn length_squared(self) -> f64 {
        self.dot(self)
    }

    #[inline]
    pub fn length(self) -> f64 {
        self.length_squared().sqrt()
    }

    #[inline]
    pub fn normalize_or_zero(self) -> Self {
        let len = self.length();
        if len > 1e-12 {
            self * (1.0 / len)
        } else {
            Self::ZERO
        }
    }

    #[inline]
    pub fn lerp(self, rhs: Self, s: f64) -> Self {
        self + (rhs - self) * s
    }
}

impl Add for DVec3 {
    type Output = Self;
    #[inline]
    fn add(self, rhs: Self) -> Self {
        Self::new(self.x + rhs.x, self.y + rhs.y, self.z + rhs.z)
    }
}

impl AddAssign for DVec3 {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

impl Sub for DVec3 {
    type Output = Self;
    #[inline]
    fn sub(self, rhs: Self) -> Self {
        Self::new(self.x - rhs.x, self.y - rhs.y, self.z - rhs.z)
    }
}

impl SubAssign for DVec3 {
    #[inline]
    fn sub_assign(&mut self, rhs: Self) {
        self.x -= rhs.x;
        self.y -= rhs.y;
        self.z -= rhs.z;
    }
}

impl Mul<f64> for DVec3 {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: f64) -> Self {
        Self::new(self.x * rhs, self.y * rhs, self.z * rhs)
    }
}

impl MulAssign<f64> for DVec3 {
    #[inline]
    fn mul_assign(&mut self, rhs: f64) {
        self.x *= rhs;
        self.y *= rhs;
        self.z *= rhs;
    }
}

impl Neg for DVec3 {
    type Output = Self;
    #[inline]
    fn neg(self) -> Self {
        Self::new(-self.x, -self.y, -self.z)
    }
}

/// Quatérnion unitário em precisão dupla (`f64`) para integração rotacional sem gimble lock.
/// Possui a mesma API de `bevy::math::DQuat`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DQuat {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub w: f64,
}

impl Default for DQuat {
    fn default() -> Self {
        Self::IDENTITY
    }
}

impl DQuat {
    pub const IDENTITY: Self = Self {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    #[inline]
    pub fn from_axis_angle(axis: DVec3, angle: f64) -> Self {
        let half = angle * 0.5;
        let (s, c) = det::sin_cos(half);
        let a = axis.normalize_or_zero();
        Self {
            x: a.x * s,
            y: a.y * s,
            z: a.z * s,
            w: c,
        }
    }

    #[inline]
    pub fn mul_quat(self, rhs: Self) -> Self {
        Self {
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
        }
    }

    #[inline]
    pub fn normalize(self) -> Self {
        let mag =
            (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if mag > 1e-12 {
            Self {
                x: self.x / mag,
                y: self.y / mag,
                z: self.z / mag,
                w: self.w / mag,
            }
        } else {
            Self::IDENTITY
        }
    }

    /// Rotação inversa de um quatérnion unitário.
    #[inline]
    pub fn conjugate(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    #[inline]
    pub fn mul_vec3(self, v: DVec3) -> DVec3 {
        let u = DVec3::new(self.x, self.y, self.z);
        let s = self.w;
        u * (2.0 * u.dot(v)) + v * (s * s - u.dot(u)) + u.cross(v) * (2.0 * s)
    }

    #[inline]
    pub fn from_rotation_x(angle: f64) -> Self {
        Self::from_axis_angle(DVec3::X, angle)
    }

    #[inline]
    pub fn from_rotation_y(angle: f64) -> Self {
        Self::from_axis_angle(DVec3::Y, angle)
    }

    #[inline]
    pub fn from_rotation_z(angle: f64) -> Self {
        Self::from_axis_angle(DVec3::Z, angle)
    }

    #[inline]
    pub fn integrate_angular_velocity(self, omega: DVec3, dt: f64) -> Self {
        let w_mag = omega.length();
        if w_mag < 1e-12 {
            return self;
        }
        let dq = Self::from_axis_angle(omega * (1.0 / w_mag), w_mag * dt);
        dq.mul_quat(self).normalize()
    }
}

impl Mul<DQuat> for DQuat {
    type Output = Self;
    #[inline]
    fn mul(self, rhs: Self) -> Self {
        self.mul_quat(rhs)
    }
}

impl Mul<DVec3> for DQuat {
    type Output = DVec3;
    #[inline]
    fn mul(self, rhs: DVec3) -> DVec3 {
        self.mul_vec3(rhs)
    }
}

/// Transcendentais do núcleo (DIR-ADR-008-02): o único lugar onde o núcleo calcula seno, cosseno,
/// potência, exponencial, logaritmo, arco tangente, hipotenusa e raiz cúbica.
///
/// Soma, multiplicação, divisão e raiz quadrada são exatas pelo IEEE 754 em qualquer alvo. As
/// transcendentais de `f64` da `std` não: chamam a biblioteca matemática do sistema (glibc no Linux,
/// a libm embutida no wasm32), e o LLVM pode calculá-las na compilação com a da máquina que compila.
/// Um último bit diferente muda o sorteio, que é caótico. Aqui tudo passa pela crate `libm` (Rust
/// puro), igual no desktop, no navegador e no servidor. O `clippy.toml` do núcleo proíbe as versões
/// da `std`.
pub mod det {
    #[inline]
    pub fn sin(x: f64) -> f64 {
        libm::sin(x)
    }

    #[inline]
    pub fn cos(x: f64) -> f64 {
        libm::cos(x)
    }

    /// `(sin(x), cos(x))`, com os mesmos bits de [`sin`] e [`cos`] separados.
    #[inline]
    pub fn sin_cos(x: f64) -> (f64, f64) {
        (libm::sin(x), libm::cos(x))
    }

    #[inline]
    pub fn asin(x: f64) -> f64 {
        libm::asin(x)
    }

    #[inline]
    pub fn acos(x: f64) -> f64 {
        libm::acos(x)
    }

    #[inline]
    pub fn atan(x: f64) -> f64 {
        libm::atan(x)
    }

    /// Ângulo de `(x, y)`, como `y.atan2(x)`.
    #[inline]
    pub fn atan2(y: f64, x: f64) -> f64 {
        libm::atan2(y, x)
    }

    #[inline]
    pub fn exp(x: f64) -> f64 {
        libm::exp(x)
    }

    /// Logaritmo natural.
    #[inline]
    pub fn ln(x: f64) -> f64 {
        libm::log(x)
    }

    #[inline]
    pub fn powf(x: f64, y: f64) -> f64 {
        libm::pow(x, y)
    }

    #[inline]
    pub fn hypot(x: f64, y: f64) -> f64 {
        libm::hypot(x, y)
    }

    #[inline]
    pub fn cbrt(x: f64) -> f64 {
        libm::cbrt(x)
    }

    /// Potência inteira só com multiplicações, na ordem do `__powidf2` do compilador (quadrados
    /// sucessivos): `powi(x, 2)` é `x * x` e `powi(x, 3)` é `x * (x * x)`. Multiplicar é exato e
    /// igual em todo alvo; a `f64::powi` da `std` não promete a mesma precisão em todos.
    #[inline]
    pub fn powi(x: f64, n: i32) -> f64 {
        let mut base = x;
        let mut resto = n.unsigned_abs();
        let mut produto = 1.0;
        loop {
            if resto & 1 != 0 {
                produto *= base;
            }
            resto >>= 1;
            if resto == 0 {
                break;
            }
            base *= base;
        }
        if n < 0 { 1.0 / produto } else { produto }
    }
}

#[cfg(test)]
mod tests {
    use super::det;

    #[test]
    fn powi_so_multiplica_na_ordem_do_compilador() {
        for &x in &[0.0, -0.0, 1.0, -1.5, 0.1, 3.7e-5, 123.456, -9.87e12, f64::MIN_POSITIVE, 1.0 / 3.0] {
            assert_eq!(det::powi(x, 2).to_bits(), (x * x).to_bits(), "x = {x}");
            assert_eq!(det::powi(x, 3).to_bits(), (x * (x * x)).to_bits(), "x = {x}");
            assert_eq!(det::powi(x, 1).to_bits(), x.to_bits(), "x = {x}");
            assert_eq!(det::powi(x, 0), 1.0);
        }
        assert_eq!(det::powi(2.0, -2), 0.25);
    }

    #[test]
    fn det_usa_a_libm() {
        for &x in &[0.0, 0.5, 1.0, -2.25, 3.0, 1e-8, 7.5e3] {
            assert_eq!(det::sin(x).to_bits(), libm::sin(x).to_bits());
            assert_eq!(det::cos(x).to_bits(), libm::cos(x).to_bits());
            assert_eq!(det::exp(x).to_bits(), libm::exp(x).to_bits());
            assert_eq!(det::hypot(x, 1.5).to_bits(), libm::hypot(x, 1.5).to_bits());
            assert_eq!(det::powf(x.abs(), 1.7).to_bits(), libm::pow(x.abs(), 1.7).to_bits());
            let (s, c) = det::sin_cos(x);
            assert_eq!((s.to_bits(), c.to_bits()), (det::sin(x).to_bits(), det::cos(x).to_bits()));
        }
    }
}
