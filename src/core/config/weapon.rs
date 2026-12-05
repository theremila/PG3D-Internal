use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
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
    pub const fn any_active(&self) -> bool {
        self.poison || self.slowdown || self.charm || self.curse || self.stun || self.lightning
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct WeaponConfig {
    pub double_tap: bool,
    pub wallbang: bool,
    pub no_spread: bool,
    pub no_recoil: bool,
    pub xray_scopes: bool,
    pub better_scope: bool,
    pub instant_charge: bool,
    pub infinite_ammo: bool,
    pub criticals: bool,
    pub anti_barrier: bool,
    pub debuffs: DebuffConfig,
}

impl WeaponConfig {
    pub const fn any_active(&self) -> bool {
        self.double_tap
            || self.wallbang
            || self.no_spread
            || self.no_recoil
            || self.xray_scopes
            || self.better_scope
            || self.instant_charge
            || self.infinite_ammo
            || self.criticals
            || self.anti_barrier
            || self.debuffs.any_active()
    }
}
