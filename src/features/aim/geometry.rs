use crate::unity::Vec3;

pub(super) fn angle_between_deg(origin: Vec3, forward: Vec3, target: Vec3) -> f32 {
    let Some(dir) = target.sub(origin).normalize() else {
        return 0.0;
    };
    let Some(fwd) = forward.normalize() else {
        return 180.0;
    };
    fwd.dot(dir).clamp(-1.0, 1.0).acos().to_degrees()
}

pub(super) fn angular_fov_to_screen_radius(
    fov_deg: f32,
    cam_vfov_deg: f32,
    screen_h: f32,
) -> Option<f32> {
    if fov_deg <= 0.0 || fov_deg >= 89.0 || cam_vfov_deg <= 1.0 || screen_h <= 0.0 {
        return None;
    }
    let denom = (cam_vfov_deg * 0.5).to_radians().tan();
    if denom <= 1e-4 {
        return None;
    }
    let r = (screen_h * 0.5) * (fov_deg.to_radians().tan() / denom);
    if r.is_finite() && r > 2.0 {
        Some(r)
    } else {
        None
    }
}

#[cfg(test)]
#[path = "../../../tests/aim/geometry.rs"]
mod tests;
