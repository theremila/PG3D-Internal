use crate::unity::Quat;
use std::sync::atomic::{AtomicBool, Ordering};

static NETWORK_AVAILABLE: AtomicBool = AtomicBool::new(false);
pub fn network_available() -> bool {
    NETWORK_AVAILABLE.load(Ordering::Acquire)
}
pub fn set_network_available(available: bool) {
    NETWORK_AVAILABLE.store(available, Ordering::Release);
}
/// Yaw is relative to real facing. Pitch belongs to the serialized camera pivot.
pub fn network_pose(
    body: Quat,
    camera: Quat,
    pitch: Option<f32>,
    yaw: f32,
) -> Option<(Quat, Quat)> {
    if pitch.is_some_and(|value| !value.is_finite()) || !yaw.is_finite() {
        return None;
    }
    Some((
        body.compose(Quat::from_euler_deg(0.0, yaw.rem_euclid(360.0))),
        pitch.map_or(camera, |pitch| {
            Quat::from_euler_deg(pitch.clamp(-89.0, 89.0), 0.0)
        }),
    ))
}
#[cfg(test)]
#[path = "../../tests/visuals/anti_aim.rs"]
mod tests;
