//! Extra jumps own only their added vertical impulse; ground movement stays native.
#[derive(Default)]
pub struct InfiniteJump {
    held: bool,
    airborne_velocity: Option<f32>,
    last_frame: Option<i32>,
    impulse: f32,
}
impl InfiniteJump {
    pub fn reset(&mut self) {
        *self = Self::default();
    }
    pub fn apply(&mut self, motion_y: f32, dt: f32, frame: i32, grounded: bool, held: bool) -> f32 {
        if !dt.is_finite() || dt <= 0.0 || dt > 0.1 || self.last_frame == Some(frame) {
            return motion_y;
        }
        self.last_frame = Some(frame);
        let pressed = held && !self.held;
        self.held = held;
        if grounded {
            self.airborne_velocity = None;
        }
        let native_velocity = motion_y / dt;
        if native_velocity > 1.0 && self.airborne_velocity.is_none() {
            self.impulse = native_velocity.clamp(2.0, 20.0);
        }
        if pressed && !grounded {
            self.airborne_velocity = Some(if self.impulse > 0.0 {
                self.impulse
            } else {
                7.0
            });
        }
        if let Some(velocity) = self.airborne_velocity.as_mut() {
            let result = *velocity * dt;
            *velocity -= 9.81 * dt;
            result
        } else {
            motion_y
        }
    }
}
#[cfg(test)]
#[path = "../../tests/movement/infinite_jump.rs"]
mod tests;
