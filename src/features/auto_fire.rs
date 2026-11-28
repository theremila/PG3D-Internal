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
mod tests {
    use super::*;
    fn step(
        fire: &mut AutoFire,
        owner: usize,
        weapon: usize,
        active: bool,
        charge_time: Option<f32>,
        confirm_delay: Duration,
        now: Instant,
    ) -> Option<bool> {
        let action = fire.next_action(owner, weapon, active, charge_time, confirm_delay, now);
        if let Some(pressed) = action {
            fire.record_result(pressed, true, now);
        }
        action
    }

    #[test]
    fn ordinary_auto_fire_continuously_requests_an_idempotent_native_hold() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        assert_eq!(
            step(&mut fire, 1, 2, true, None, Duration::ZERO, now),
            Some(true)
        );
        for millis in 1..1000 {
            assert_eq!(
                step(
                    &mut fire,
                    1,
                    2,
                    true,
                    None,
                    Duration::ZERO,
                    now + Duration::from_millis(millis)
                ),
                Some(true)
            );
        }
        assert_eq!(
            step(
                &mut fire,
                1,
                2,
                false,
                None,
                Duration::ZERO,
                now + Duration::from_secs(1)
            ),
            Some(false)
        );
    }

    #[test]
    fn switching_weapon_releases_before_pressing_again() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        step(&mut fire, 1, 2, true, None, Duration::ZERO, now);
        assert_eq!(
            step(&mut fire, 1, 3, true, None, Duration::ZERO, now),
            Some(false)
        );
        assert_eq!(
            step(&mut fire, 1, 3, true, None, Duration::ZERO, now),
            Some(true)
        );
    }

    #[test]
    fn charge_weapon_releases_after_charge_time() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        step(&mut fire, 1, 2, true, Some(1.0), Duration::ZERO, now);
        assert_eq!(
            step(
                &mut fire,
                1,
                2,
                true,
                Some(1.0),
                Duration::ZERO,
                now + Duration::from_millis(999)
            ),
            Some(true)
        );
        assert_eq!(
            step(
                &mut fire,
                1,
                2,
                true,
                Some(1.0),
                Duration::ZERO,
                now + Duration::from_secs(1)
            ),
            Some(false)
        );
    }

    #[test]
    fn confirm_delay_filters_early_transient_true_states() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        let delay = Duration::from_millis(50);

        // Brief 30ms spike must not trigger fire.
        assert_eq!(step(&mut fire, 1, 2, true, None, delay, now), None);
        assert_eq!(
            step(
                &mut fire,
                1,
                2,
                true,
                None,
                delay,
                now + Duration::from_millis(30)
            ),
            None
        );
        assert_eq!(
            step(
                &mut fire,
                1,
                2,
                false,
                None,
                delay,
                now + Duration::from_millis(35)
            ),
            None
        );

        // Sustained target lock for >= 50ms triggers fire cleanly.
        let t0 = now + Duration::from_millis(100);
        assert_eq!(step(&mut fire, 1, 2, true, None, delay, t0), None);
        assert_eq!(
            step(
                &mut fire,
                1,
                2,
                true,
                None,
                delay,
                t0 + Duration::from_millis(49)
            ),
            None
        );
        assert_eq!(
            step(
                &mut fire,
                1,
                2,
                true,
                None,
                delay,
                t0 + Duration::from_millis(50)
            ),
            Some(true)
        );
    }
}

#[cfg(test)]
mod dispatch_tests {
    use super::*;
    #[test]
    fn failed_press_retries_without_restarting_the_confirmation_delay() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        let delay = Duration::from_millis(50);
        assert_eq!(fire.next_action(1, 2, true, None, delay, now), None);
        let ready = now + delay;
        assert_eq!(fire.next_action(1, 2, true, None, delay, ready), Some(true));
        fire.record_result(true, false, ready);
        assert_eq!(
            fire.next_action(1, 2, true, None, delay, ready + Duration::from_millis(1)),
            Some(true)
        );
    }
    #[test]
    fn failed_press_does_not_start_the_charge_timer() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        assert_eq!(
            fire.next_action(1, 2, true, Some(1.0), Duration::ZERO, now),
            Some(true)
        );
        fire.record_result(true, false, now);
        let actual_press = now + Duration::from_secs(2);
        assert_eq!(
            fire.next_action(1, 2, true, Some(1.0), Duration::ZERO, actual_press),
            Some(true)
        );
        fire.record_result(true, true, actual_press);
        assert_eq!(
            fire.next_action(
                1,
                2,
                true,
                Some(1.0),
                Duration::ZERO,
                actual_press + Duration::from_millis(999)
            ),
            Some(true)
        );
        assert_eq!(
            fire.next_action(
                1,
                2,
                true,
                Some(1.0),
                Duration::ZERO,
                actual_press + Duration::from_secs(1)
            ),
            Some(false)
        );
    }

    #[test]
    fn failed_release_is_retried_instead_of_leaving_the_button_stuck() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        fire.next_action(1, 2, true, None, Duration::ZERO, now);
        fire.record_result(true, true, now);
        assert_eq!(
            fire.next_action(1, 2, false, None, Duration::ZERO, now),
            Some(false)
        );
        fire.record_result(false, false, now);
        assert_eq!(
            fire.next_action(1, 2, false, None, Duration::ZERO, now),
            Some(false)
        );
    }
}
