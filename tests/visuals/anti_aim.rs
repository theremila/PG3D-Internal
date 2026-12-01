use super::*;
#[test]
fn backward_offsets_real_facing_and_pitch_stays_on_camera_pivot() {
    let body = Quat::from_euler_deg(0.0, 45.0);
    let (turned, camera) = network_pose(body, Quat::default(), Some(70.0), 180.0).unwrap();
    assert!(turned.forward().dot(body.forward()) < -0.999);
    assert!(turned.forward().y.abs() < 0.001);
    assert!(camera.forward().y.abs() > 0.9);
    assert!(body.forward().y.abs() < 0.001);
}
#[test]
fn angles_are_bounded_and_invalid_inputs_do_not_enter_the_network() {
    assert!(network_pose(Quat::default(), Quat::default(), Some(f32::NAN), 0.0).is_none());
    let (a, p) = network_pose(Quat::default(), Quat::default(), Some(999.0), 1080.0).unwrap();
    assert!(a.forward().z > 0.999);
    assert!(p.forward().z > 0.0);
}
#[test]
fn pitch_off_preserves_real_view_instead_of_forcing_horizontal_aim() {
    let camera = Quat::from_euler_deg(37.0, 0.0);
    let (_, sent) = network_pose(Quat::default(), camera, None, 180.0).unwrap();
    assert!(sent.forward().dot(camera.forward()) > 0.9999);
}
