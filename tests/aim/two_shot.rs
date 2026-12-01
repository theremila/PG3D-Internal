use super::damage::planned_shot_damage;

#[test]
fn pair_only_counts_when_it_can_finish_known_health() {
    assert_eq!(planned_shot_damage(Some(60.0), 100.0, true), Some(120.0));
    assert_eq!(planned_shot_damage(Some(60.0), 120.0, true), Some(120.0));
    assert_eq!(planned_shot_damage(Some(60.0), 121.0, true), Some(60.0));
    assert_eq!(planned_shot_damage(Some(60.0), 60.0, true), Some(60.0));
    assert_eq!(planned_shot_damage(Some(60.0), 100.0, false), Some(60.0));
}

#[test]
fn pair_never_invents_unknown_or_invalid_damage() {
    for hp in [f32::NAN, f32::INFINITY, 0.0, -1.0] {
        assert_eq!(planned_shot_damage(Some(60.0), hp, true), Some(60.0));
    }
    assert_eq!(planned_shot_damage(None, 100.0, true), None);
    for damage in [0.0, -1.0, f32::INFINITY, f32::MAX] {
        assert_eq!(planned_shot_damage(Some(damage), 100.0, true), Some(damage));
    }
}

#[test]
fn pair_relaxes_damage_threshold_without_bypassing_visibility() {
    use super::damage::accepts_rage_hit;
    let pair = planned_shot_damage(Some(60.0), 100.0, true);
    assert!(accepts_rage_hit(false, true, pair, 100.0, 100.0));
    assert!(!accepts_rage_hit(false, false, pair, 100.0, 100.0));
    let single = planned_shot_damage(Some(60.0), 100.0, false);
    assert!(!accepts_rage_hit(false, true, single, 100.0, 100.0));
    let insufficient = planned_shot_damage(Some(40.0), 100.0, true);
    assert!(!accepts_rage_hit(true, true, insufficient, 100.0, 100.0));
}
