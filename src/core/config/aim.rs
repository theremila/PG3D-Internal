use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WeaponCategory {
    Primary = 0,
    Backup = 1,
    Melee = 2,
    Special = 3,
    Sniper = 4,
    Heavy = 5,
}

impl WeaponCategory {
    pub const ALL: [Self; 6] = [
        Self::Primary,
        Self::Backup,
        Self::Melee,
        Self::Special,
        Self::Sniper,
        Self::Heavy,
    ];

    /// Maps `WeaponSounds.categoryNabor` (`1..=6`) to a `WeaponCategory`.
    pub const fn from_category_nabor(nabor: i32) -> Option<Self> {
        match nabor {
            1 => Some(Self::Primary),
            2 => Some(Self::Backup),
            3 => Some(Self::Melee),
            4 => Some(Self::Special),
            5 => Some(Self::Sniper),
            6 => Some(Self::Heavy),
            _ => None,
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Primary => "Primary",
            Self::Backup => "Backup",
            Self::Melee => "Melee",
            Self::Special => "Special",
            Self::Sniper => "Sniper",
            Self::Heavy => "Heavy",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AimMode {
    Legit,
    Rage,
}

impl AimMode {
    pub const ALL: [Self; 2] = [Self::Legit, Self::Rage];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Legit => "Legit",
            Self::Rage => "Ragebot",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum HitboxKind {
    Head = 0,
    Chest = 1,
    Stomach = 2,
    Legs = 3,
}

impl HitboxKind {
    pub const ALL: [Self; 4] = [Self::Head, Self::Chest, Self::Stomach, Self::Legs];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Head => "Head",
            Self::Chest => "Chest",
            Self::Stomach => "Stomach",
            Self::Legs => "Legs",
        }
    }

    pub const fn index(self) -> usize {
        self as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HitboxMask {
    pub head: bool,
    pub chest: bool,
    pub stomach: bool,
    pub legs: bool,
}

impl Default for HitboxMask {
    fn default() -> Self {
        Self {
            head: true,
            chest: true,
            stomach: false,
            legs: false,
        }
    }
}

impl HitboxMask {
    pub const fn is_enabled(&self, kind: HitboxKind) -> bool {
        match kind {
            HitboxKind::Head => self.head,
            HitboxKind::Chest => self.chest,
            HitboxKind::Stomach => self.stomach,
            HitboxKind::Legs => self.legs,
        }
    }

    pub fn flag_mut(&mut self, kind: HitboxKind) -> &mut bool {
        match kind {
            HitboxKind::Head => &mut self.head,
            HitboxKind::Chest => &mut self.chest,
            HitboxKind::Stomach => &mut self.stomach,
            HitboxKind::Legs => &mut self.legs,
        }
    }

    pub fn any_enabled(&self) -> bool {
        self.head || self.chest || self.stomach || self.legs
    }

    pub fn summary(&self) -> String {
        let mut parts = Vec::with_capacity(4);
        for kind in HitboxKind::ALL {
            if self.is_enabled(kind) {
                parts.push(kind.label());
            }
        }
        if parts.is_empty() {
            "Head".to_owned()
        } else {
            parts.join(", ")
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AimKey {
    Lmb,
    Rmb,
    Shift,
    Alt,
    Always,
}

impl AimKey {
    pub const ALL: [Self; 5] = [Self::Rmb, Self::Lmb, Self::Shift, Self::Alt, Self::Always];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Lmb => "Left Mouse",
            Self::Rmb => "Right Mouse",
            Self::Shift => "Left Shift",
            Self::Alt => "Left Alt",
            Self::Always => "Always",
        }
    }
}

/// Per-weapon Aim settings shared between Global and weapon category overrides.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct AimProfile {
    pub mode: AimMode,
    pub silent_aim: bool,
    pub auto_fire: bool,
    pub auto_fire_delay_ms: f32,
    pub fov: f32,
    pub speed: f32,
    pub hitboxes: HitboxMask,
    pub key: AimKey,
    pub vis_check: bool,
    pub min_damage: f32,
    pub auto_wall: bool,
    pub prediction: bool,
}

impl Default for AimProfile {
    fn default() -> Self {
        Self {
            mode: AimMode::Legit,
            silent_aim: false,
            auto_fire: false,
            auto_fire_delay_ms: 40.0,
            fov: 20.0,
            speed: 25.0,
            hitboxes: HitboxMask::default(),
            key: AimKey::Rmb,
            vis_check: true,
            min_damage: 20.0,
            auto_wall: true,
            prediction: true,
        }
    }
}

impl AimProfile {
    pub const fn is_rage(&self) -> bool {
        matches!(self.mode, AimMode::Rage)
    }

    pub const fn is_silent(&self) -> bool {
        self.is_rage() || self.silent_aim
    }

    pub const fn is_auto_fire(&self) -> bool {
        self.is_rage() || self.auto_fire
    }

    pub const fn uses_min_damage(&self) -> bool {
        self.is_rage()
    }

    pub const fn allows_wallbang(&self) -> bool {
        self.is_rage() && self.auto_wall
    }

    pub const fn effective_vis_check(&self) -> bool {
        if self.is_rage() {
            !self.auto_wall
        } else {
            self.vis_check
        }
    }
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct WeaponAimOverride {
    pub override_enabled: bool,
    pub disable_aim: bool,
    pub profile: AimProfile,
}

#[derive(Debug, Clone, Copy)]
pub struct ResolvedAim {
    pub active: bool,
    pub draw_fov: bool,
    pub team_check: bool,
    pub ignore_immune: bool,
    pub profile: AimProfile,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AimConfig {
    pub enabled: bool,
    pub draw_fov: bool,
    pub team_check: bool,
    pub ignore_immune: bool,
    #[serde(flatten)]
    pub global: AimProfile,
    pub weapon_profiles: [WeaponAimOverride; 6],
}

impl AimConfig {
    /// Resolves the effective Aim settings for the currently equipped weapon slot.
    /// Uses the slot's override when enabled, otherwise falls back to Global.
    pub fn resolve(&self, category: Option<WeaponCategory>) -> ResolvedAim {
        if let Some(cat) = category {
            let ov = self.weapon_profiles[cat.index()];
            if ov.override_enabled {
                return ResolvedAim {
                    active: self.enabled && !ov.disable_aim,
                    draw_fov: self.draw_fov,
                    team_check: self.team_check,
                    ignore_immune: self.ignore_immune,
                    profile: ov.profile,
                };
            }
        }
        ResolvedAim {
            active: self.enabled,
            draw_fov: self.draw_fov,
            team_check: self.team_check,
            ignore_immune: self.ignore_immune,
            profile: self.global,
        }
    }

    pub fn copy_global_to(&mut self, category: WeaponCategory) {
        self.weapon_profiles[category.index()].profile = self.global;
    }
}

impl Default for AimConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            draw_fov: true,
            team_check: true,
            ignore_immune: true,
            global: AimProfile::default(),
            weapon_profiles: [WeaponAimOverride::default(); 6],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rage_auto_wall_and_min_damage_survive_profile_copy() {
        let mut config = AimConfig {
            enabled: true,
            global: AimProfile {
                mode: AimMode::Rage,
                min_damage: 150.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let rage = config.resolve(Some(WeaponCategory::Sniper)).profile;
        assert!(rage.uses_min_damage());
        assert!(rage.allows_wallbang());
        assert!(!rage.effective_vis_check());

        config.global.auto_wall = false;
        let rage = config.resolve(Some(WeaponCategory::Sniper)).profile;
        assert!(rage.uses_min_damage());
        assert!(!rage.allows_wallbang());
        assert!(rage.effective_vis_check());

        let slot = &mut config.weapon_profiles[WeaponCategory::Sniper.index()];
        slot.override_enabled = true;
        slot.profile.mode = AimMode::Rage;
        slot.profile.auto_wall = true;
        assert!(
            config
                .resolve(Some(WeaponCategory::Sniper))
                .profile
                .allows_wallbang()
        );
        config.copy_global_to(WeaponCategory::Sniper);
        assert!(
            !config
                .resolve(Some(WeaponCategory::Sniper))
                .profile
                .allows_wallbang()
        );
    }

    #[test]
    fn legacy_flat_json_loads_with_auto_wall_on_and_roundtrips() {
        let config: AimConfig = serde_json::from_str(
            r#"{"enabled":true,"mode":"Rage","fov":120,"min_damage":150,"hitscan":false}"#,
        )
        .unwrap();
        assert!(config.enabled);
        assert_eq!(config.global.mode, AimMode::Rage);
        assert_eq!(config.global.fov, 120.0);
        assert_eq!(config.global.min_damage, 150.0);
        assert!(config.global.auto_wall);
        assert!(config.global.uses_min_damage());
        assert!(config.global.allows_wallbang());

        let mut updated = config;
        updated.global.auto_wall = false;
        let json = serde_json::to_string(&updated).unwrap();
        let restored: AimConfig = serde_json::from_str(&json).unwrap();
        assert!(!restored.global.allows_wallbang());
        assert!(restored.global.uses_min_damage());
    }

    #[test]
    fn weapon_profile_uses_global_until_override_enabled() {
        let mut cfg = AimConfig {
            enabled: true,
            global: AimProfile {
                fov: 15.0,
                mode: AimMode::Legit,
                ..Default::default()
            },
            ..Default::default()
        };
        let r = cfg.resolve(Some(WeaponCategory::Sniper));
        assert!(r.active);
        assert_eq!(r.profile.fov, 15.0);
        assert_eq!(r.profile.mode, AimMode::Legit);

        let ov = &mut cfg.weapon_profiles[WeaponCategory::Sniper.index()];
        ov.override_enabled = true;
        ov.profile.mode = AimMode::Rage;
        ov.profile.fov = 90.0;

        let r_sniper = cfg.resolve(Some(WeaponCategory::Sniper));
        assert!(r_sniper.active);
        assert_eq!(r_sniper.profile.mode, AimMode::Rage);
        assert_eq!(r_sniper.profile.fov, 90.0);

        let r_primary = cfg.resolve(Some(WeaponCategory::Primary));
        assert_eq!(r_primary.profile.mode, AimMode::Legit);
        assert_eq!(r_primary.profile.fov, 15.0);
    }

    #[test]
    fn weapon_profile_can_disable_aim_for_slot() {
        let mut cfg = AimConfig {
            enabled: true,
            ..Default::default()
        };
        let ov = &mut cfg.weapon_profiles[WeaponCategory::Melee.index()];
        ov.override_enabled = true;
        ov.disable_aim = true;

        assert!(!cfg.resolve(Some(WeaponCategory::Melee)).active);
        assert!(cfg.resolve(Some(WeaponCategory::Backup)).active);
    }
}
