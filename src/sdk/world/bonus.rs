//! BonusItem.type is Rilisoft::丂丁丁与丘不且丘东, distinct from BonusPickup.myType.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BonusKind {
    Health,
    Armor,
    Ammo,
    Weapon,
}
pub fn classic_kind(value: i32) -> Option<BonusKind> {
    match value {
        0 => Some(BonusKind::Ammo),
        1 | 11..=13 => Some(BonusKind::Health),
        2 | 14..=16 => Some(BonusKind::Armor),
        10 => Some(BonusKind::Weapon),
        _ => None,
    }
}
#[cfg(test)]
#[path = "../../../tests/world/bonus.rs"]
mod tests;
