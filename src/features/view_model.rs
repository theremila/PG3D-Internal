use std::collections::BTreeSet;

pub fn is_skin_only(textures: &[usize], skin_textures: &BTreeSet<usize>) -> bool {
    !textures.is_empty()
        && textures
            .iter()
            .all(|texture| *texture != 0 && skin_textures.contains(texture))
}

#[cfg(test)]
#[path = "../../tests/visuals/view_model.rs"]
mod tests;

#[cfg(test)]
#[path = "../../tests/visuals/held_arms.rs"]
mod held_arms_tests;

/// Replace the locomotion arms only once the entire weapon grip is available.
pub fn use_held_arms(expected: usize, drawn: usize, weapons: usize) -> bool {
    expected > 0 && drawn == expected && weapons > 0
}
