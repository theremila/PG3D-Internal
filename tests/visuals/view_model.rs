use super::*;
#[test]
fn skin_only_renderer_matches() {
    assert!(is_skin_only(&[7, 7], &BTreeSet::from([7])));
}
#[test]
fn mixed_weapon_and_skin_materials_preserve_weapon_renderer() {
    assert!(!is_skin_only(&[7, 9], &BTreeSet::from([7])));
}
#[test]
fn missing_materials_never_match() {
    assert!(!is_skin_only(&[], &BTreeSet::from([7])));
    assert!(!is_skin_only(&[0], &BTreeSet::from([7])));
}
