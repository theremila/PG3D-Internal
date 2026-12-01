use super::*;
#[test]
fn respects_weapon_sensitivity_override() {
    assert_eq!(without_penalty(0.5, 0.25), 2.0);
    assert_eq!(without_penalty(4.0, 2.0), 2.0);
}
#[test]
fn invalid_factor_does_not_poison_game_calculation() {
    for factor in [0.0, -1.0, f32::INFINITY, f32::NAN] {
        assert_eq!(without_penalty(4.0, factor), 4.0);
    }
    assert_eq!(without_penalty(f32::MAX, 0.01), f32::MAX);
}
