//! Pure shot-damage decisions shared by the snapshot builder and target selector.

/// Matches PG3D's iterative wallbreak raycast cap (`Player_move_c` stops at 10 hits).
pub const MAX_WALL_HITS: u8 = 10;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WallPenetration {
    #[default]
    None,
    Breakout,
    SuperBreakout,
}

impl WallPenetration {
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "No WallBreak",
            Self::Breakout => "WallBreak (50%/wall)",
            Self::SuperBreakout => "Super WallBreak (90%/wall)",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShotPath {
    pub walls: u8,
    pub barriers: u8,
    pub charge_shields: u8,
    pub blocked: bool,
}

impl ShotPath {
    pub const fn is_visible(self) -> bool {
        !self.blocked && self.walls == 0 && self.barriers == 0 && self.charge_shields == 0
    }
}

#[derive(Debug, Clone, Copy)]
pub struct WeaponDamageProfile {
    pub base_damage: f32,
    pub headshot_mult: f32,
    pub penetration: WallPenetration,
    pub ignores_barriers: bool,
    pub ignores_charge_shields: bool,
}

impl Default for WeaponDamageProfile {
    fn default() -> Self {
        Self {
            base_damage: 0.0,
            headshot_mult: 1.4,
            penetration: WallPenetration::None,
            ignores_barriers: false,
            ignores_charge_shields: false,
        }
    }
}

impl WeaponDamageProfile {
    pub fn estimate(&self, headshot: bool, path: Option<ShotPath>) -> Option<f32> {
        let path = path?;
        if !self.base_damage.is_finite()
            || self.base_damage <= 0.0
            || !self.headshot_mult.is_finite()
            || self.headshot_mult < 0.0
        {
            return None;
        }
        if path.blocked
            || path.walls >= MAX_WALL_HITS
            || (path.barriers > 0 && !self.ignores_barriers)
            || (path.charge_shields > 0 && !self.ignores_charge_shields)
        {
            return Some(0.0);
        }
        let mult = if headshot { self.headshot_mult } else { 1.0 };
        let penetration = if path.walls == 0 {
            1.0
        } else {
            match self.penetration {
                WallPenetration::None => 0.0,
                WallPenetration::Breakout => 0.5_f32.powi(path.walls as i32),
                WallPenetration::SuperBreakout => 0.9_f32.powi((path.walls - 1) as i32),
            }
        };
        Some(self.base_damage * mult * penetration)
    }
}

/// Evaluates whether a Ragebot hitbox passes Auto-Wall and Min Damage checks.
pub fn accepts_rage_hit(
    auto_wall: bool,
    visible: bool,
    damage: Option<f32>,
    min_damage: f32,
    effective_hp: f32,
) -> bool {
    if !auto_wall && !visible {
        return false;
    }
    meets_min_damage(damage, min_damage, effective_hp)
}

/// Requires at least `min(min_damage, target_effective_hp)`
/// so lethal shots fire even when `min_damage` exceeds the target's remaining HP.
pub fn meets_min_damage(damage: Option<f32>, min_damage: f32, effective_hp: f32) -> bool {
    if !min_damage.is_finite() {
        return false;
    }
    let configured = min_damage.clamp(1.0, 200.0);
    let required = if effective_hp.is_finite() && effective_hp >= 1.0 {
        configured.min(effective_hp)
    } else {
        configured
    };
    damage.is_some_and(|damage| damage.is_finite() && damage > 0.0 && damage + 0.0001 >= required)
}

/// Candidate ranking for Ragebot target/hitbox selection.
#[derive(Debug, Clone, Copy)]
pub struct RageScore {
    pub visible: bool,
    pub lethal: bool,
    pub damage: f32,
    pub hitbox_rank: usize,
    pub angle_deg: f32,
}

impl RageScore {
    pub fn new(
        visible: bool,
        damage: f32,
        effective_hp: f32,
        hitbox_rank: usize,
        angle_deg: f32,
    ) -> Self {
        let lethal = effective_hp.is_finite()
            && effective_hp >= 1.0
            && damage.is_finite()
            && damage + 0.0001 >= effective_hp;
        Self {
            visible,
            lethal,
            damage,
            hitbox_rank,
            angle_deg,
        }
    }

    const fn tier(self) -> u8 {
        match (self.visible, self.lethal) {
            (true, true) => 3,
            (true, false) => 2,
            (false, true) => 1,
            (false, false) => 0,
        }
    }

    /// Candidate priority:
    /// 1. Visible + Lethal > Visible > Wallbang + Lethal > Wallbang
    /// 2. Higher estimated damage (> 1.0 HP difference)
    /// 3. Preferred hitbox priority (Head < Chest < Stomach < Legs)
    /// 4. Smaller FOV angle to crosshair
    pub fn is_better_than(self, other: Self) -> bool {
        let t_self = self.tier();
        let t_other = other.tier();
        if t_self != t_other {
            return t_self > t_other;
        }
        if (self.damage - other.damage).abs() > 1.0 {
            return self.damage > other.damage;
        }
        if self.hitbox_rank != other.hitbox_rank {
            return self.hitbox_rank < other.hitbox_rank;
        }
        self.angle_deg < other.angle_deg
    }
}

#[derive(Clone, Copy)]
pub enum Obstacle {
    Wall,
    Barrier,
    ChargeShield,
}

/// Accumulator for iterative `Physics.Raycast` wallbang traces matching PG3D's
/// 10-hit penetration cap. Counts every surface hit (no collider-pointer deduplication,
/// because PG3D map geometry merges multiple walls into shared `MeshCollider`s).
#[derive(Debug, Clone, Copy, Default)]
pub struct PathTrace {
    total_hits: u8,
    path: ShotPath,
}

impl PathTrace {
    /// Records an obstacle hit along the ray. Returns `false` once the bullet hits
    /// PG3D's 10-hit ceiling (marking the path blocked so tracing can stop).
    pub fn record(&mut self, obstacle: Obstacle) -> bool {
        self.total_hits = self.total_hits.saturating_add(1);
        match obstacle {
            Obstacle::Wall => self.path.walls = self.path.walls.saturating_add(1),
            Obstacle::Barrier => self.path.barriers = self.path.barriers.saturating_add(1),
            Obstacle::ChargeShield => {
                self.path.charge_shields = self.path.charge_shields.saturating_add(1)
            }
        }
        if self.total_hits >= MAX_WALL_HITS {
            self.path.blocked = true;
            return false;
        }
        true
    }

    pub fn block(&mut self) {
        self.path.blocked = true;
    }

    pub fn finish(self) -> ShotPath {
        self.path
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn weapon(penetration: WallPenetration) -> WeaponDamageProfile {
        WeaponDamageProfile {
            base_damage: 100.0,
            penetration,
            ..Default::default()
        }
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
}
