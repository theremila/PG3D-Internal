use super::*;

#[test]
fn angles_respect_enabled_and_jitter_modes() {
    let mut cfg = AntiAimConfig::default();
    assert!(cfg.angles(1.0, false).is_none());

    cfg.enabled = true;
    cfg.pitch = AntiAimPitch::Jitter;
    cfg.yaw = AntiAimYaw::Jitter;
    assert_eq!(cfg.angles(0.0, false), Some((-89.0, 225.0)));
    assert_eq!(cfg.angles(0.0, true), Some((89.0, 135.0)));

    cfg.pitch = AntiAimPitch::Down;
    cfg.yaw = AntiAimYaw::Spin;
    cfg.spin_speed = 360.0;
    let (p, y) = cfg.angles(1.25, false).unwrap();
    assert_eq!(p, 89.0);
    assert!((y - 90.0).abs() < 1e-3);
}
