//! Infinite jump using PG3D's native double-jump physics (measured jump impulse,
//! measured gravity, and `FirstPersonControlSharp` rise/fall multipliers and clamps).

const DEFAULT_JUMP_IMPULSE: f32 = 9.5;
const DEFAULT_GRAVITY: f32 = 20.0;

#[derive(Debug, Clone, Copy)]
pub struct JumpPhysics {
    pub jump_up_mult: f32,
    pub fall_mult: f32,
    pub max_neg_vy: f32,
    pub max_pos_vy: f32,
}

impl Default for JumpPhysics {
    fn default() -> Self {
        Self {
            jump_up_mult: 1.0,
            fall_mult: 1.0,
            max_neg_vy: -35.0,
            max_pos_vy: 35.0,
        }
    }
}

impl JumpPhysics {
    fn sanitized(self) -> Self {
        Self {
            jump_up_mult: if self.jump_up_mult.is_finite() {
                self.jump_up_mult.clamp(0.1, 2.0)
            } else {
                1.0
            },
            fall_mult: if self.fall_mult.is_finite() {
                self.fall_mult.clamp(0.1, 2.0)
            } else {
                1.0
            },
            max_neg_vy: if self.max_neg_vy.is_finite() && self.max_neg_vy < -1.0 {
                self.max_neg_vy.clamp(-60.0, -5.0)
            } else {
                -35.0
            },
            max_pos_vy: if self.max_pos_vy.is_finite() && self.max_pos_vy > 1.0 {
                self.max_pos_vy.clamp(5.0, 60.0)
            } else {
                35.0
            },
        }
    }
}

#[derive(Default)]
pub struct InfiniteJump {
    held: bool,
    airborne_velocity: Option<f32>,
    last_frame: Option<i32>,
    prev_native_vy: Option<f32>,
    impulse: f32,
    gravity: f32,
}

impl InfiniteJump {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    pub fn apply(
        &mut self,
        motion_y: f32,
        dt: f32,
        frame: i32,
        grounded: bool,
        held: bool,
        physics: JumpPhysics,
    ) -> f32 {
        if !dt.is_finite() || dt <= 0.0 || dt > 0.1 || self.last_frame == Some(frame) {
            return motion_y;
        }
        self.last_frame = Some(frame);
        let pressed = held && !self.held;
        self.held = held;
        let phys = physics.sanitized();

        if grounded {
            self.airborne_velocity = None;
            self.prev_native_vy = None;
        }

        let native_vy = motion_y / dt;
        if self.airborne_velocity.is_none() {
            if native_vy > 1.5 {
                self.impulse = self.impulse.max(native_vy.clamp(3.0, phys.max_pos_vy));
            }
            // Measure actual game gravity during native airborne frames so infinite jumps
            // match PG3D's exact double-jump arc instead of floating at 9.81 m/s^2.
            if !grounded
                && let Some(prev) = self.prev_native_vy
                && native_vy < prev - 0.05
            {
                let sampled_g = (prev - native_vy) / dt;
                if (8.0..=50.0).contains(&sampled_g) {
                    self.gravity = if self.gravity > 0.0 {
                        self.gravity * 0.7 + sampled_g * 0.3
                    } else {
                        sampled_g
                    };
                }
            }
            self.prev_native_vy = (!grounded).then_some(native_vy);
        }

        if pressed && !grounded {
            let base_impulse = if self.impulse > 0.0 {
                self.impulse
            } else {
                DEFAULT_JUMP_IMPULSE
            };
            let launch = (base_impulse * phys.jump_up_mult).clamp(2.0, phys.max_pos_vy);
            self.airborne_velocity = Some(launch);
        }

        if let Some(velocity) = self.airborne_velocity.as_mut() {
            let g = if self.gravity > 0.0 {
                self.gravity
            } else {
                DEFAULT_GRAVITY
            };
            let decel = if *velocity >= 0.0 {
                g
            } else {
                g * phys.fall_mult
            };
            let result = *velocity * dt;
            *velocity = (*velocity - decel * dt).clamp(phys.max_neg_vy, phys.max_pos_vy);
            result
        } else {
            motion_y
        }
    }
}

#[cfg(test)]
#[path = "../../tests/movement/infinite_jump.rs"]
mod tests;
