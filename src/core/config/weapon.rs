use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct DebuffConfig {
    pub poison: bool,
    pub slowdown: bool,
    pub charm: bool,
    pub curse: bool,
    pub stun: bool,
    pub lightning: bool,
}

impl DebuffConfig {
    pub fn any_active(&self) -> bool {
        self.poison || self.slowdown || self.charm || self.curse || self.stun || self.lightning
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct WeaponConfig {
    pub no_spread: bool,
    pub no_recoil: bool,
    pub xray_scopes: bool,
    pub better_scope: bool,
    pub instant_charge: bool,
    pub infinite_ammo: bool,
    pub criticals: bool,
    pub anti_barrier: bool,
    pub debuffs: DebuffConfig,
    pub double_jump: bool,
    pub speed_boost: bool,
    pub speed_mult: f32,
    pub anti_headshot: bool,
    pub immunities: bool,
}

impl Default for WeaponConfig {
    fn default() -> Self {
        Self {
            no_spread: false,
            no_recoil: false,
            xray_scopes: false,
            better_scope: false,
            instant_charge: false,
            infinite_ammo: false,
            criticals: false,
            anti_barrier: false,
            debuffs: DebuffConfig::default(),
            double_jump: false,
            speed_boost: false,
            speed_mult: 1.5,
            anti_headshot: false,
            immunities: false,
        }
    }
}

impl WeaponConfig {
    pub fn any_active(&self) -> bool {
        self.no_spread
            || self.no_recoil
            || self.xray_scopes
            || self.better_scope
            || self.instant_charge
            || self.infinite_ammo
            || self.criticals
            || self.anti_barrier
            || self.debuffs.any_active()
            || self.double_jump
            || self.speed_boost
            || self.anti_headshot
            || self.immunities
    }
}
