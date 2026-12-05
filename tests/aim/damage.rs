use super::*;

fn weapon(penetration: WallPenetration) -> WeaponDamageProfile {
    WeaponDamageProfile {
        base_damage: 100.0,
        penetration,
        ..Default::default()
    }
}

#[test]
fn unattainable_minimum_uses_mean_enabled_hitbox_damage() {
    let nominal = [Some(100.0), Some(60.0), Some(60.0), Some(60.0)];
    assert_eq!(effective_min_damage(200.0, nominal), 70.0);
    assert_eq!(effective_min_damage(80.0, nominal), 80.0);
    assert_eq!(effective_min_damage(100.0, nominal), 100.0);
    assert_eq!(effective_min_damage(20.0, nominal), 20.0);
    assert_eq!(
        effective_min_damage(200.0, [None, Some(60.0), None, None]),
        60.0
    );
    assert_eq!(effective_min_damage(200.0, [None; 4]), 200.0);
    assert_eq!(
        effective_min_damage(200.0, [Some(f32::NAN), Some(-1.0), None, None]),
        200.0
    );
    assert!(effective_min_damage(f32::NAN, nominal).is_nan());
    assert!(meets_min_damage(
        Some(30.0),
        effective_min_damage(200.0, nominal),
        30.0
    ));
    assert!(!meets_min_damage(
        Some(0.0),
        effective_min_damage(200.0, nominal),
        30.0
    ));
}
#[test]
fn rage_auto_wall_off_blocks_hidden_targets_and_enforces_min_damage_on_visible() {
    assert!(!accepts_rage_hit(false, false, Some(200.0), 20.0, 100.0));
    assert!(accepts_rage_hit(false, true, Some(100.0), 80.0, 200.0));
    assert!(!accepts_rage_hit(false, true, Some(20.0), 80.0, 200.0));
    // Lethal override still fires when enemy HP <= shot damage.
    assert!(accepts_rage_hit(false, true, Some(25.0), 150.0, 25.0));
    assert!(!accepts_rage_hit(true, true, None, 20.0, 100.0));
    assert!(accepts_rage_hit(true, false, Some(50.0), 20.0, 100.0));
}

#[test]
fn wallbang_through_many_walls_rejects_low_damage_shots() {
    let profile = WeaponDamageProfile {
        base_damage: 150.0,
        penetration: WallPenetration::Breakout,
        ..Default::default()
    };
    // 4 walls: 150 * 1.4 * 0.5^4 = 13.125 dmg -> must NOT pass min_damage = 150 on 200 HP!
    let damage = profile.estimate(
        true,
        Some(ShotPath {
            walls: 4,
            ..ShotPath::default()
        }),
    );
    assert!((damage.unwrap() - 13.125).abs() < 0.01);
    assert!(!accepts_rage_hit(true, false, damage, 150.0, 200.0));
    // 1 wall: 150 * 1.4 * 0.5 = 105 dmg -> passes min_damage = 100, rejects 150 on 200 HP.
    let one_wall = profile.estimate(
        true,
        Some(ShotPath {
            walls: 1,
            ..ShotPath::default()
        }),
    );
    assert!(accepts_rage_hit(true, false, one_wall, 100.0, 200.0));
    assert!(!accepts_rage_hit(true, false, one_wall, 150.0, 200.0));
}

#[test]
fn blocked_or_ten_wall_paths_always_deal_zero_damage() {
    let profile = weapon(WallPenetration::SuperBreakout);
    assert_eq!(
        profile.estimate(
            true,
            Some(ShotPath {
                walls: 1,
                blocked: true,
                ..ShotPath::default()
            })
        ),
        Some(0.0)
    );
    assert_eq!(
        profile.estimate(
            true,
            Some(ShotPath {
                walls: MAX_WALL_HITS,
                ..ShotPath::default()
            })
        ),
        Some(0.0)
    );
}

#[test]
fn missing_damage_and_non_finite_values_never_authorize_fire() {
    assert_eq!(
        WeaponDamageProfile::default().estimate(false, Some(ShotPath::default())),
        None
    );
    for value in [f32::NAN, f32::INFINITY, -1.0, 0.0] {
        let mut profile = weapon(WallPenetration::None);
        profile.base_damage = value;
        assert_eq!(profile.estimate(false, Some(ShotPath::default())), None);
    }
}

#[test]
fn barriers_are_not_walls_and_barrier_bypass_never_bypasses_walls() {
    let mut profile = weapon(WallPenetration::SuperBreakout);
    let shield = Some(ShotPath {
        barriers: 1,
        ..ShotPath::default()
    });
    assert_eq!(profile.estimate(false, shield), Some(0.0));
    profile.ignores_barriers = true;
    assert_eq!(profile.estimate(false, shield), Some(100.0));
    profile.penetration = WallPenetration::None;
    assert_eq!(
        profile.estimate(
            false,
            Some(ShotPath {
                walls: 1,
                barriers: 1,
                ..ShotPath::default()
            })
        ),
        Some(0.0)
    );
}

#[test]
fn ordinary_barrier_bypass_does_not_imply_charge_shield_bypass() {
    let mut profile = weapon(WallPenetration::SuperBreakout);
    profile.ignores_barriers = true;
    let shield = Some(ShotPath {
        charge_shields: 1,
        ..ShotPath::default()
    });
    assert_eq!(profile.estimate(false, shield), Some(0.0));
    profile.ignores_charge_shields = true;
    assert_eq!(profile.estimate(false, shield), Some(100.0));
}

#[test]
fn multiple_walls_attenuate_per_wall_and_unknown_paths_stay_unknown() {
    let mut profile = weapon(WallPenetration::Breakout);
    assert_eq!(profile.estimate(false, None), None);
    assert_eq!(
        profile.estimate(
            false,
            Some(ShotPath {
                walls: 2,
                ..ShotPath::default()
            })
        ),
        Some(25.0)
    );
    profile.penetration = WallPenetration::SuperBreakout;
    assert!(
        (profile
            .estimate(
                false,
                Some(ShotPath {
                    walls: 2,
                    ..ShotPath::default()
                })
            )
            .unwrap()
            - 90.0)
            .abs()
            < 0.001
    );
}

#[test]
fn lethal_threshold_uses_health_plus_armor_and_tolerates_float_roundoff() {
    assert!(meets_min_damage(Some(29.999999), 30.0, 130.0));
    assert!(!meets_min_damage(Some(29.9), 30.0, 130.0));
    assert!(meets_min_damage(Some(25.0), 80.0, 25.0));
    assert!(!meets_min_damage(Some(25.0), 80.0, 125.0));
    assert!(!meets_min_damage(Some(f32::INFINITY), 20.0, 100.0));
    assert!(!meets_min_damage(None, 20.0, 100.0));
    // A missing health/armor sample cannot lower the configured threshold.
    assert!(!meets_min_damage(Some(25.0), 80.0, f32::NAN));
}

#[test]
fn rage_score_prefers_visible_then_lethal_then_higher_damage() {
    let vis_chest = RageScore::new(true, 120.0, 200.0, 1, 15.0);
    let wall_head = RageScore::new(false, 150.0, 200.0, 0, 2.0);
    assert!(vis_chest.is_better_than(wall_head));

    let vis_lethal = RageScore::new(true, 120.0, 100.0, 1, 20.0);
    let vis_nonlethal = RageScore::new(true, 180.0, 200.0, 0, 1.0);
    assert!(vis_lethal.is_better_than(vis_nonlethal));

    let wall_lethal = RageScore::new(false, 90.0, 80.0, 1, 25.0);
    let wall_high = RageScore::new(false, 120.0, 200.0, 0, 1.0);
    assert!(wall_lethal.is_better_than(wall_high));

    let wall_strong = RageScore::new(false, 110.0, 200.0, 1, 10.0);
    let wall_weak = RageScore::new(false, 40.0, 200.0, 0, 1.0);
    assert!(wall_strong.is_better_than(wall_weak));
}

#[test]
fn iterative_path_trace_counts_every_wall_and_blocks_at_ten_hits() {
    let mut trace = PathTrace::default();
    for _ in 0..4 {
        assert!(trace.record(Obstacle::Wall));
    }
    let path = trace.finish();
    assert_eq!(path.walls, 4);
    assert!(!path.blocked);

    let mut capped = PathTrace::default();
    for i in 0..MAX_WALL_HITS {
        let keep = capped.record(Obstacle::Wall);
        assert_eq!(keep, i + 1 < MAX_WALL_HITS);
    }
    let capped_path = capped.finish();
    assert_eq!(capped_path.walls, MAX_WALL_HITS);
    assert!(capped_path.blocked);
}

#[test]
fn full_penetration_preserves_damage_but_not_barrier_or_trace_failures() {
    let profile = weapon(WallPenetration::Full);
    for walls in 0..MAX_WALL_HITS {
        let path = ShotPath {
            walls,
            ..Default::default()
        };
        assert_eq!(profile.estimate(false, Some(path)), Some(100.0));
        assert_eq!(profile.estimate(true, Some(path)), Some(140.0));
        for blocked in [
            ShotPath {
                barriers: 1,
                ..path
            },
            ShotPath {
                charge_shields: 1,
                ..path
            },
            ShotPath {
                blocked: true,
                ..path
            },
        ] {
            assert_eq!(profile.estimate(false, Some(blocked)), Some(0.0));
        }
    }
    assert_eq!(profile.estimate(false, None), None);
    assert_eq!(
        profile.estimate(
            false,
            Some(ShotPath {
                walls: MAX_WALL_HITS,
                ..Default::default()
            })
        ),
        Some(0.0)
    );
}
