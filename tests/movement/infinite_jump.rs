use super::*;

#[test]
fn every_new_press_adds_a_jump_without_requiring_ground() {
    let mut jump = InfiniteJump::default();
    let phys = JumpPhysics::default();
    assert!(jump.apply(-0.2, 0.02, 1, false, true, phys) > 0.0);
    jump.apply(-0.2, 0.02, 2, false, false, phys);
    assert!(jump.apply(-0.2, 0.02, 3, false, true, phys) > 0.0);
}

#[test]
fn ground_and_duplicate_moves_preserve_native_motion() {
    let mut jump = InfiniteJump::default();
    let phys = JumpPhysics::default();
    assert_eq!(jump.apply(0.01, 0.02, 1, true, true, phys), 0.01);
    assert_eq!(jump.apply(-0.2, 0.02, 1, false, true, phys), -0.2);
}

#[test]
fn double_jump_physics_measures_native_gravity_and_respects_multipliers() {
    let mut jump = InfiniteJump::default();
    let phys = JumpPhysics {
        jump_up_mult: 1.2,
        fall_mult: 1.5,
        max_neg_vy: -25.0,
        max_pos_vy: 25.0,
    };
    let dt = 0.02;
    // Observe native jump launch at 10 m/s and gravity at 20 m/s^2.
    assert_eq!(jump.apply(10.0 * dt, dt, 1, false, false, phys), 10.0 * dt);
    assert_eq!(jump.apply(9.6 * dt, dt, 2, false, false, phys), 9.6 * dt);
    // Air press launches at 10.0 * 1.2 = 12.0 m/s.
    let launch = jump.apply(-0.1, dt, 3, false, true, phys);
    assert!((launch / dt - 12.0).abs() < 0.05);
    // Next frame decelerates by measured 20 m/s^2 -> 11.6 m/s.
    let next = jump.apply(-0.1, dt, 4, false, false, phys);
    assert!((next / dt - 11.6).abs() < 0.05);
}
