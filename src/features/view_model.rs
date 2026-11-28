use std::collections::BTreeSet;

pub fn is_skin_only(textures: &[usize], skin_textures: &BTreeSet<usize>) -> bool {
    !textures.is_empty()
        && textures
            .iter()
            .all(|texture| *texture != 0 && skin_textures.contains(texture))
}

#[cfg(test)]
mod tests {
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
}

#[cfg(test)]
mod held_arms_tests {
    use super::*;
    #[test]
    fn replace_running_arms_only_with_a_complete_visible_weapon_grip() {
        assert!(use_held_arms(2, 2, 1));
        assert!(!use_held_arms(2, 1, 1));
        assert!(!use_held_arms(2, 2, 0));
        assert!(!use_held_arms(0, 0, 1));
    }
}

/// Replace the locomotion arms only once the entire weapon grip is available.
pub fn use_held_arms(expected: usize, drawn: usize, weapons: usize) -> bool {
    expected > 0 && drawn == expected && weapons > 0
}
