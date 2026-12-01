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
