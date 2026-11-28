use std::time::{Duration, Instant};

#[derive(Default)]
pub struct AutoFire {
    owner: usize,
    weapon: usize,
    pressed: bool,
    pressed_at: Option<Instant>,
}

impl AutoFire {
    pub fn next_action(
        &mut self,
        owner: usize,
        weapon: usize,
        active: bool,
        charge_time: Option<f32>,
        now: Instant,
    ) -> Option<bool> {
        let changed = self.owner != owner || self.weapon != weapon;
        self.owner = owner;
        self.weapon = weapon;
        let charged = charge_time
            .filter(|time| time.is_finite() && *time > 0.0)
            .zip(self.pressed_at)
            .is_some_and(|(time, start)| {
                now.duration_since(start) >= Duration::from_secs_f32(time.clamp(0.02, 10.0))
            });
        if self.pressed && (!active || changed || charged) {
            self.pressed = false;
            self.pressed_at = None;
            return Some(false);
        }
        if !self.pressed && active {
            self.pressed = true;
            self.pressed_at = Some(now);
            return Some(true);
        }
        None
    }
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ordinary_auto_fire_holds_native_button_instead_of_calling_shots() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        assert_eq!(fire.next_action(1, 2, true, None, now), Some(true));
        for millis in 1..1000 {
            assert_eq!(
                fire.next_action(1, 2, true, None, now + Duration::from_millis(millis)),
                None
            );
        }
        assert_eq!(
            fire.next_action(1, 2, false, None, now + Duration::from_secs(1)),
            Some(false)
        );
    }
    #[test]
    fn switching_weapon_releases_before_pressing_again() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        fire.next_action(1, 2, true, None, now);
        assert_eq!(fire.next_action(1, 3, true, None, now), Some(false));
        assert_eq!(fire.next_action(1, 3, true, None, now), Some(true));
    }
    #[test]
    fn charge_weapon_releases_after_charge_time() {
        let mut fire = AutoFire::default();
        let now = Instant::now();
        fire.next_action(1, 2, true, Some(1.0), now);
        assert_eq!(
            fire.next_action(1, 2, true, Some(1.0), now + Duration::from_millis(999)),
            None
        );
        assert_eq!(
            fire.next_action(1, 2, true, Some(1.0), now + Duration::from_secs(1)),
            Some(false)
        );
    }
}
