use super::*;
use std::time::Duration;
#[test]
fn fast_callbacks_accumulate_time_instead_of_freezing_npc_velocity() {
    let start = Instant::now();
    let mut motion = Motion::default();
    for frame in 0..20 {
        let time = frame as f32 * 0.008;
        motion.observe(
            Vec3 {
                x: time * 5.0,
                y: 0.0,
                z: 0.0,
            },
            start + Duration::from_millis(frame * 8),
        );
    }
    assert!(motion.velocity.x > 4.0 && motion.velocity.x <= 5.0);
}
#[test]
fn teleports_and_missing_samples_clear_stale_prediction() {
    let start = Instant::now();
    let mut motion = Motion::default();
    motion.observe(Vec3::default(), start);
    motion.observe(
        Vec3 {
            x: 0.1,
            y: 0.0,
            z: 0.0,
        },
        start + Duration::from_millis(20),
    );
    assert!(motion.velocity.x > 0.0);
    motion.observe(
        Vec3 {
            x: 50.0,
            y: 0.0,
            z: 0.0,
        },
        start + Duration::from_millis(40),
    );
    assert_eq!(motion.velocity.len_sq(), 0.0);
    assert_eq!(motion.acceleration.len_sq(), 0.0);
    motion.observe(
        Vec3 {
            x: 50.1,
            y: 0.0,
            z: 0.0,
        },
        start + Duration::from_secs(1),
    );
    assert_eq!(motion.velocity.len_sq(), 0.0);
}
