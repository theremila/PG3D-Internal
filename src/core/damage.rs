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
    let configured = min_damage.max(1.0);
    let required = if effective_hp.is_finite() && effective_hp >= 1.0 {
        configured.min(effective_hp)
    } else {
        configured
    };
    damage.is_some_and(|damage| damage.is_finite() && damage > 0.0 && damage + 0.0001 >= required)
}

/// Count a second shot only for a known two-shot kill with an available simultaneous pair.
pub fn planned_shot_damage(
    damage: Option<f32>,
    effective_hp: f32,
    pair_available: bool,
) -> Option<f32> {
    damage.map(|single| {
        let pair = single * 2.0;
        if pair_available
            && single.is_finite()
            && single > 0.0
            && pair.is_finite()
            && effective_hp.is_finite()
            && effective_hp >= 1.0
            && single < effective_hp
            && pair >= effective_hp
        {
            pair
        } else {
            single
        }
    })
}

/// Keep the configured threshold if an enabled hitbox can reach it. Otherwise
/// use the mean nominal damage of the enabled hitboxes for this weapon/target.
/// Unknown damage never lowers the threshold; lethal-health handling stays separate.
pub fn effective_min_damage(configured: f32, nominal: [Option<f32>; 4]) -> f32 {
    if !configured.is_finite() {
        return configured;
    }
    let mut maximum = 0.0_f32;
    let mut total = 0.0_f64;
    let mut count = 0;
    for damage in nominal
        .into_iter()
        .flatten()
        .filter(|d| d.is_finite() && *d > 0.0)
    {
        maximum = maximum.max(damage);
        total += f64::from(damage);
        count += 1;
    }
    if count > 0 && maximum < configured {
        (total / f64::from(count)) as f32
    } else {
        configured
    }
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
#[path = "../../tests/aim/damage.rs"]
mod tests;
