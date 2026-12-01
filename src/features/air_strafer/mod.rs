use crate::unity::Vec3;

const AIR_ACCELERATION: f32 = 50.0;

pub struct AirMoveInput {
    pub direction: Vec3,
    pub dt: f32,
    pub frame: i32,
    pub grounded: bool,
    pub jump_held: bool,
    pub speed_limit: f32,
}

#[derive(Default)]
pub struct AirStrafer {
    frame: Option<i32>,
    speed: f32,
}

impl AirStrafer {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn apply(&mut self, motion: Vec3, input: AirMoveInput) -> Vec3 {
        let AirMoveInput {
            direction,
            dt,
            frame,
            grounded,
            jump_held,
            speed_limit,
        } = input;
        let distance = motion.x.hypot(motion.z);
        // Controllers can issue separate gravity and horizontal moves in one frame.
        // A gravity-only move must not consume the air step or reset its momentum.
        if !dt.is_finite()
            || dt <= 0.0
            || dt > 0.1
            || !distance.is_finite()
            || distance < 1e-5
            || self.frame == Some(frame)
        {
            return motion;
        }
        self.frame = Some(frame);
        if grounded && motion.y <= 0.0 {
            if !jump_held {
                self.speed = 0.0;
            }
            return motion;
        }
        if direction.x.hypot(direction.z) < 1e-5 {
            self.speed = 0.0;
            return motion;
        }
        let base_speed = distance / dt;
        let limit = if speed_limit.is_finite() {
            speed_limit.clamp(1.0, 40.0)
        } else {
            40.0
        };
        let retained_speed = self.speed.max(base_speed).min(limit);
        let steered = motion.steer_horizontal(direction);
        let retained = Vec3 {
            x: steered.x * retained_speed / base_speed,
            y: motion.y,
            z: steered.z * retained_speed / base_speed,
        };
        let result = retained.accelerate_horizontal(AIR_ACCELERATION, limit, dt);
        self.speed = result.x.hypot(result.z) / dt;
        result
    }
}

mod jump_gate;
pub use jump_gate::JumpGate;

#[cfg(test)]
#[path = "../../../tests/movement/air_strafer.rs"]
mod tests;
