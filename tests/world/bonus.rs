use super::*;
#[test]
fn classic_pickups_use_their_own_enum() {
    assert_eq!(classic_kind(0), Some(BonusKind::Ammo));
    for value in [1, 11, 12, 13] {
        assert_eq!(classic_kind(value), Some(BonusKind::Health));
    }
    for value in [2, 14, 15, 16] {
        assert_eq!(classic_kind(value), Some(BonusKind::Armor));
    }
    assert_eq!(classic_kind(10), Some(BonusKind::Weapon));
    for value in [-1, 3, 4, 5, 6, 7, 8, 9, 17, 18, 19] {
        assert_eq!(classic_kind(value), None);
    }
}
