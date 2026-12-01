use super::*;

#[test]
fn angular_fov_matches_3d_vector_angle() {
    let origin = Vec3::default();
    let forward = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 1.0,
    };
    let straight = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 10.0,
    };
    let right = Vec3 {
        x: 10.0,
        y: 0.0,
        z: 0.0,
    };
    let behind = Vec3 {
        x: 0.0,
        y: 0.0,
        z: -10.0,
    };

    assert!(angle_between_deg(origin, forward, straight) < 1e-3);
    assert!((angle_between_deg(origin, forward, right) - 90.0).abs() < 1e-2);
    assert!((angle_between_deg(origin, forward, behind) - 180.0).abs() < 1e-2);
}

#[test]
fn screen_radius_scales_with_camera_fov() {
    let r = angular_fov_to_screen_radius(30.0, 60.0, 1080.0).unwrap();
    assert!((r - 540.0).abs() < 1e-2);
    assert!(angular_fov_to_screen_radius(120.0, 60.0, 1080.0).is_none());
}
