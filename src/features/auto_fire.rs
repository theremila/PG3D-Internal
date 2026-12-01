use std::time::{Duration, Instant};

#[derive(Default)]
pub struct AutoFire {
    owner: usize,
    weapon: usize,
    pressed: bool,
    release_pending: bool,
    pressed_at: Option<Instant>,
    active_since: Option<Instant>,
}

impl AutoFire {
    pub fn next_action(
        &mut self,
        owner: usize,
        weapon: usize,
        active: bool,
        charge_time: Option<f32>,
        confirm_delay: Duration,
        now: Instant,
    ) -> Option<bool> {
        let changed = self.owner != owner || self.weapon != weapon;
        self.owner = owner;
        self.weapon = weapon;

        if !active || changed {
            self.active_since = None;
        }

        let charged = charge_time
            .filter(|time| time.is_finite() && *time > 0.0)
            .zip(self.pressed_at)
            .is_some_and(|(time, start)| {
                now.duration_since(start) >= Duration::from_secs_f32(time.clamp(0.02, 10.0))
            });
        if self.release_pending || (self.pressed && (!active || changed || charged)) {
            self.release_pending = true;
            return Some(false);
        }
        if self.pressed {
            return Some(true);
        }
        if active {
            let since = *self.active_since.get_or_insert(now);
            if now.duration_since(since) >= confirm_delay {
                return Some(true);
            }
        }
        None
    }

    /// Only acknowledged native transitions may change held/charge state. Failure
    /// preserves confirmation time and pending release so the next tick retries.
    pub fn record_result(&mut self, action: bool, success: bool, now: Instant) {
        if !success {
            return;
        }
        if action {
            self.pressed = true;
            self.pressed_at.get_or_insert(now);
        } else {
            self.pressed = false;
            self.pressed_at = None;
            self.release_pending = false;
        }
    }
}

#[cfg(test)]
#[path = "../../tests/aim/fire_state.rs"]
mod tests;

#[cfg(test)]
#[path = "../../tests/aim/fire_dispatch.rs"]
mod dispatch_tests;
