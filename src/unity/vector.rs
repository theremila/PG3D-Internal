#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub fn steer_horizontal(self, direction: Self) -> Self {
        let Some(direction) = (Self {
            y: 0.0,
            ..direction
        })
        .normalize() else {
            return self;
        };
        let distance = self.x.hypot(self.z);
        Self {
            x: direction.x * distance,
            y: self.y,
            z: direction.z * distance,
        }
    }

    pub fn accelerate_horizontal(self, acceleration: f32, max_speed: f32, dt: f32) -> Self {
        let distance = self.x.hypot(self.z);
        if !dt.is_finite()
            || dt <= 0.0
            || dt > 0.1
            || distance < 1e-5
            || !acceleration.is_finite()
            || !max_speed.is_finite()
        {
            return self;
        }
        let speed = distance / dt;
        let increased = (speed + acceleration.clamp(0.0, 50.0) * dt)
            .min(max_speed.clamp(1.0, 40.0))
            .max(speed);
        let factor = increased / speed;
        Self {
            x: self.x * factor,
            y: self.y,
            z: self.z * factor,
        }
    }

    pub fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs.z,
        }
    }

    pub fn sub(self, rhs: Self) -> Self {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }

    pub fn scale(self, s: f32) -> Self {
        Self {
            x: self.x * s,
            y: self.y * s,
            z: self.z * s,
        }
    }

    pub fn add_y(self, dy: f32) -> Self {
        Self {
            x: self.x,
            y: self.y + dy,
            z: self.z,
        }
    }

    pub fn len(self) -> f32 {
        (self.x * self.x + self.y * self.y + self.z * self.z).sqrt()
    }

    pub fn dot(self, rhs: Self) -> f32 {
        self.x * rhs.x + self.y * rhs.y + self.z * rhs.z
    }

    pub fn len_sq(self) -> f32 {
        self.dot(self)
    }

    pub fn normalize(self) -> Option<Self> {
        let len = self.len();
        if len <= 1e-5 {
            None
        } else {
            Some(self.scale(1.0 / len))
        }
    }

    pub fn distance(self, other: Self) -> f32 {
        self.sub(other).len()
    }

    pub fn lerp(self, other: Self, t: f32) -> Self {
        Self {
            x: self.x + (other.x - self.x) * t,
            y: self.y + (other.y - self.y) * t,
            z: self.z + (other.z - self.z) * t,
        }
    }
}
