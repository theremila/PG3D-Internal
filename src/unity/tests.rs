use super::*;

use super::{Quat, Vec3};

fn assert_same_rotation(actual: Quat, expected: Quat) {
    let dot = actual.x * expected.x
        + actual.y * expected.y
        + actual.z * expected.z
        + actual.w * expected.w;
    assert!((dot.abs() - 1.0).abs() < 1e-5, "rotation dot = {dot}");
}

#[test]
fn native_view_delta_takes_short_yaw_path_and_correct_pitch() {
    let current = Quat::from_euler_deg(20.0, 179.0);
    let target = Quat::from_euler_deg(-10.0, -179.0);
    let (pitch, yaw) = current.angle_delta_to(target);
    assert!((pitch + 30.0).abs() < 1e-4);
    assert!((yaw - 2.0).abs() < 1e-4);
}

#[test]
fn local_anti_aim_offsets_preserve_model_bind_rotation() {
    let base = Quat::from_euler_deg(0.0, 90.0);
    let backwards = base.compose(Quat::from_euler_deg(0.0, 180.0));
    assert_same_rotation(backwards, Quat::from_euler_deg(0.0, 270.0));
    assert_same_rotation(base.compose(Quat::default()), base);
}

#[test]
fn acceleration_increases_air_speed_and_preserves_vertical_motion() {
    let motion = Vec3 {
        x: 0.0,
        y: -0.2,
        z: 0.1,
    };
    let result = motion.accelerate_horizontal(20.0, 15.0, 0.02);
    assert!((result.z / 0.02 - 5.4).abs() < 1e-5);
    assert_eq!(result.y, motion.y);
}

#[test]
fn acceleration_respects_speed_limit_and_existing_faster_movement() {
    let near_limit = Vec3 {
        x: 0.0,
        y: 0.1,
        z: 0.298,
    };
    let result = near_limit.accelerate_horizontal(50.0, 15.0, 0.02);
    assert!((result.z / 0.02 - 15.0).abs() < 1e-5);
    let faster = Vec3 {
        z: 0.5,
        ..near_limit
    };
    assert_eq!(faster.accelerate_horizontal(50.0, 15.0, 0.02).z, faster.z);
}

#[test]
fn acceleration_ignores_invalid_frame_times() {
    let motion = Vec3 {
        x: 0.1,
        y: -0.2,
        z: 0.1,
    };
    for dt in [0.0, -0.01, 1.0, f32::NAN] {
        let result = motion.accelerate_horizontal(20.0, 15.0, dt);
        assert_eq!(
            (result.x, result.y, result.z),
            (motion.x, motion.y, motion.z)
        );
    }
}

#[test]
fn orbit_changes_camera_height_with_pitch() {
    let pivot = Vec3 {
        x: 0.0,
        y: 1.5,
        z: 0.0,
    };
    let flat = pivot.sub(Quat::from_euler_deg(0.0, 0.0).forward().scale(3.5));
    let pitched = pivot.sub(Quat::from_euler_deg(45.0, 0.0).forward().scale(3.5));
    assert!((flat.y - 1.5).abs() < 1e-5);
    assert!(pitched.y > flat.y);
    assert!((pitched.distance(pivot) - 3.5).abs() < 1e-5);
}

#[test]
fn air_steering_preserves_horizontal_distance_and_vertical_motion() {
    let motion = Vec3 {
        x: 3.0,
        y: -2.0,
        z: 4.0,
    };
    let result = motion.steer_horizontal(Vec3 {
        x: -1.0,
        y: 10.0,
        z: 1.0,
    });
    assert!((result.x.hypot(result.z) - 5.0).abs() < 1e-5);
    assert_eq!(result.y, -2.0);
    assert!(result.x < 0.0 && result.z > 0.0);
}

#[test]
fn air_steering_without_input_preserves_motion() {
    let motion = Vec3 {
        x: 3.0,
        y: 2.0,
        z: 4.0,
    };
    let result = motion.steer_horizontal(Vec3::default());
    assert_eq!((result.x, result.y, result.z), (3.0, 2.0, 4.0));
}

#[test]
fn view_interpolation_preserves_endpoints() {
    let current = Quat::from_euler_deg(30.0, 170.0);
    let target = Quat::look_rotation(Vec3 {
        x: -1.0,
        y: 1.0,
        z: -1.0,
    })
    .unwrap();
    assert_same_rotation(current.interpolate(target, 0.0), current);
    assert_same_rotation(current.interpolate(target, 1.0), target);
}

#[test]
fn view_interpolation_uses_short_arc_across_yaw_boundary() {
    let left = Quat::from_euler_deg(0.0, 179.0);
    let right = Quat::from_euler_deg(0.0, -179.0);
    assert_same_rotation(
        left.interpolate(right, 0.5),
        Quat::from_euler_deg(0.0, 180.0),
    );
}

#[test]
fn equivalent_quaternion_signs_do_not_cancel() {
    let rotation = Quat::from_euler_deg(-80.0, 42.0);
    let opposite = Quat {
        x: -rotation.x,
        y: -rotation.y,
        z: -rotation.z,
        w: -rotation.w,
    };
    assert_same_rotation(rotation.interpolate(opposite, 0.5), rotation);
}
#[cfg(test)]
mod visual_pose_tests {
    use super::*;
    #[test]
    fn jitter_yaw_does_not_change_pitch() {
        for actor_yaw in [0.0, 47.0, -133.0] {
            let actor = Quat::from_euler_deg(0.0, actor_yaw);
            for yaw in [135.0, 225.0, 180.0] {
                let f = actor.visual_offset(actor, 89.0, yaw).forward();
                assert!((f.y + 89.0_f32.to_radians().sin()).abs() < 1e-5);
            }
        }
    }
    #[test]
    fn imported_bone_axes_are_preserved() {
        let bind = Quat::from_euler_deg(30.0, 80.0);
        let q = bind.visual_offset(Quat::default(), 0.0, 180.0);
        let f = bind.forward();
        let g = q.forward();
        assert!((f.y - g.y).abs() < 1e-5);
        assert!((f.x + g.x).abs() < 1e-5);
        assert!((f.z + g.z).abs() < 1e-5);
    }
}

#[cfg(test)]
mod matrix_tests {
    use super::*;
    #[test]
    fn weapon_socket_mapping_preserves_relative_translation_and_scale() {
        let mut socket = Mat4::identity();
        socket.0[12] = 10.0;
        let mut inverse_fps = Mat4::identity();
        inverse_fps.0[12] = -2.0;
        let mut renderer = Mat4::identity();
        renderer.0[12] = 3.0;
        renderer.0[0] = 0.5;
        let result = socket.multiply(inverse_fps).multiply(renderer);
        assert_eq!(result.0[12], 11.0);
        assert_eq!(result.0[0], 0.5);
    }
    #[test]
    fn identity_does_not_change_a_non_symmetric_matrix() {
        let a = Mat4(std::array::from_fn(|i| i as f32));
        assert_eq!(Mat4::identity().multiply(a).0, a.0);
        assert_eq!(a.multiply(Mat4::identity()).0, a.0);
    }
}
