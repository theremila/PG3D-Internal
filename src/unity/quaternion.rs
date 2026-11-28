use super::Vec3;

#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Default for Quat {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            w: 1.0,
        }
    }
}

impl Quat {
    /// Builds a Unity left-handed quaternion from Euler angles (degrees, Y * X order).
    pub fn from_euler_deg(pitch_deg: f32, yaw_deg: f32) -> Self {
        let half_p = pitch_deg.to_radians() * 0.5;
        let half_y = yaw_deg.to_radians() * 0.5;
        let (sp, cp) = half_p.sin_cos();
        let (sy, cy) = half_y.sin_cos();
        Self {
            x: cy * sp,
            y: sy * cp,
            z: -sy * sp,
            w: cy * cp,
        }
    }

    pub fn compose(self, rhs: Self) -> Self {
        Self {
            x: self.w * rhs.x + self.x * rhs.w + self.y * rhs.z - self.z * rhs.y,
            y: self.w * rhs.y - self.x * rhs.z + self.y * rhs.w + self.z * rhs.x,
            z: self.w * rhs.z + self.x * rhs.y - self.y * rhs.x + self.z * rhs.w,
            w: self.w * rhs.w - self.x * rhs.x - self.y * rhs.y - self.z * rhs.z,
        }
    }

    pub fn conjugate(self) -> Self {
        Self {
            x: -self.x,
            y: -self.y,
            z: -self.z,
            w: self.w,
        }
    }

    /// Apply visual yaw about world up, and pitch about the turned actor's right.
    /// Conjugation preserves the imported skeleton's bind-axis convention.
    pub fn visual_offset(self, actor: Self, pitch: f32, yaw: f32) -> Self {
        let turn = Self::from_euler_deg(0.0, yaw);
        let facing = turn.compose(actor);
        let tilt = facing
            .compose(Self::from_euler_deg(pitch, 0.0))
            .compose(facing.conjugate());
        tilt.compose(turn).compose(self)
    }

    pub fn angle_delta_to(self, target: Self) -> (f32, f32) {
        let current = self.forward();
        let desired = target.forward();
        let pitch = (-desired.y.clamp(-1.0, 1.0)).asin().to_degrees()
            - (-current.y.clamp(-1.0, 1.0)).asin().to_degrees();
        let yaw = (desired.x.atan2(desired.z) - current.x.atan2(current.z)).to_degrees();
        (pitch, (yaw + 180.0).rem_euclid(360.0) - 180.0)
    }

    pub fn forward(self) -> Vec3 {
        Vec3 {
            x: 2.0 * (self.x * self.z + self.w * self.y),
            y: 2.0 * (self.y * self.z - self.w * self.x),
            z: 1.0 - 2.0 * (self.x * self.x + self.y * self.y),
        }
    }

    pub fn interpolate(self, mut target: Self, factor: f32) -> Self {
        let dot = self.x * target.x + self.y * target.y + self.z * target.z + self.w * target.w;
        if dot < 0.0 {
            target = Self {
                x: -target.x,
                y: -target.y,
                z: -target.z,
                w: -target.w,
            };
        }
        let t = factor.clamp(0.0, 1.0);
        let result = Self {
            x: self.x + (target.x - self.x) * t,
            y: self.y + (target.y - self.y) * t,
            z: self.z + (target.z - self.z) * t,
            w: self.w + (target.w - self.w) * t,
        };
        let length =
            (result.x * result.x + result.y * result.y + result.z * result.z + result.w * result.w)
                .sqrt();
        Self {
            x: result.x / length,
            y: result.y / length,
            z: result.z / length,
            w: result.w / length,
        }
    }

    /// Builds a Unity left-handed LookRotation quaternion pointing along `dir`.
    pub fn look_rotation(dir: Vec3) -> Option<Self> {
        let f = dir.normalize()?;
        let yaw = f.x.atan2(f.z).to_degrees();
        let pitch = (-f.y.clamp(-1.0, 1.0)).asin().to_degrees();
        Some(Self::from_euler_deg(pitch, yaw))
    }
}
