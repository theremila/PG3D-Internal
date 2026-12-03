use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TargetKind {
    #[default]
    Player,
    Pet,
    Tower,
    Mob,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(default)]
pub struct TargetMask {
    pub players: bool,
    pub pets: bool,
    pub towers: bool,
    pub mobs: bool,
}

impl Default for TargetMask {
    fn default() -> Self {
        Self {
            players: true,
            pets: false,
            towers: false,
            mobs: false,
        }
    }
}

impl TargetMask {
    pub fn allows(self, kind: TargetKind) -> bool {
        match kind {
            TargetKind::Player => self.players,
            TargetKind::Pet => self.pets,
            TargetKind::Tower => self.towers,
            TargetKind::Mob => self.mobs,
        }
    }
}
