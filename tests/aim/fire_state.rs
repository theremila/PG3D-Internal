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
