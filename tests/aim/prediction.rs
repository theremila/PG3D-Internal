use super::*;

#[test]
fn accelerated_ballistic_intercept_matches_forward_simulated_projectile() {
    let origin = Vec3::default();
    let target = Vec3 {
        x: 40.0,
        y: 0.0,
        z: 0.0,
    };
    let velocity = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 3.0,
    };
    let acceleration = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 2.0,
    };
    let aim = predict_intercept_accelerated(origin, target, velocity, acceleration, 40.0, 9.81);
    let time = aim.distance(origin) / 40.0;
    let horizon = time.min(0.35);
    let expected = target
        .add(velocity.scale(time))
        .add(acceleration.scale(horizon * (time - 0.5 * horizon)));
    let mut simulated = origin;
    let mut bullet_velocity = aim.normalize().unwrap().scale(40.0);
    let step = time / 1000.0;
    for _ in 0..1000 {
        simulated = simulated
            .add(bullet_velocity.scale(step))
            .add_y(-0.5 * 9.81 * step * step);
        bullet_velocity.y -= 9.81 * step;
    }
    assert!(simulated.distance(expected) < 0.005);
}

#[test]
fn extrapolates_constant_velocity() {
    let result = extrapolate(
        Vec3 {
            x: 10.0,
            y: 2.0,
            z: 3.0,
        },
        Vec3 {
            x: 4.0,
            y: -2.0,
            z: 0.0,
        },
        0.1,
    );
    assert!((result.x - 10.4).abs() < 1e-5);
    assert!((result.y - 1.8).abs() < 1e-5);
    assert_eq!(result.z, 3.0);
}

#[test]
fn limits_stale_samples_and_rejects_invalid_time() {
    let position = Vec3::default();
    let velocity = Vec3 {
        x: 10.0,
        y: 0.0,
        z: 0.0,
    };
    assert_eq!(extrapolate(position, velocity, 10.0).x, 2.0);
    assert_eq!(extrapolate(position, velocity, f32::NAN).x, 0.0);
    assert_eq!(extrapolate(position, velocity, -1.0).x, 0.0);
}

#[test]
fn quadratic_intercept_hits_crossing_target_exactly() {
    let origin = Vec3::default();
    let target = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 40.0,
    };
    let vel = Vec3 {
        x: 10.0,
        y: 0.0,
        z: 0.0,
    };
    let speed = 50.0;
    let pred = predict_intercept(origin, target, vel, speed, 0.0);
    let t = pred.distance(origin) / speed;
    let target_at_t = target.add(vel.scale(t));
    assert!(pred.distance(target_at_t) < 1e-3);
}

#[test]
fn infinite_speed_hitscan_returns_target_unchanged() {
    let target = Vec3 {
        x: 5.0,
        y: 2.0,
        z: 20.0,
    };
    let vel = Vec3 {
        x: 8.0,
        y: 0.0,
        z: 0.0,
    };
    let pred = predict_intercept(Vec3::default(), target, vel, f32::INFINITY, 9.81);
    assert_eq!(pred.x, target.x);
    assert_eq!(pred.y, target.y);
    assert_eq!(pred.z, target.z);
}

#[test]
fn gravity_prediction_aims_above_moving_target() {
    let origin = Vec3::default();
    let target = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 40.0,
    };
    let vel = Vec3 {
        x: 6.0,
        y: 0.0,
        z: 0.0,
    };
    let pred = predict_intercept(origin, target, vel, 40.0, 9.81);
    assert!(pred.x > 5.0);
    assert!(pred.y > 4.0);
}

#[test]
fn redirects_initial_and_wallbreak_continuation_rays_but_ignores_unrelated_rays() {
    let shot_origin = Vec3 {
        x: 0.0,
        y: 1.5,
        z: 0.0,
    };
    let target = Vec3 {
        x: 0.0,
        y: 1.5,
        z: 40.0,
    };
    assert!(should_redirect_ray(
        Vec3 {
            x: 0.2,
            y: 1.8,
            z: -3.0
        },
        shot_origin,
        target
    ));
    assert!(should_redirect_ray(
        Vec3 {
            x: 0.15,
            y: 1.4,
            z: 18.0
        },
        shot_origin,
        target
    ));
    assert!(!should_redirect_ray(
        Vec3 {
            x: 6.0,
            y: 1.5,
            z: 18.0
        },
        shot_origin,
        target
    ));
    assert!(!should_redirect_ray(
        Vec3 {
            x: 0.0,
            y: 1.5,
            z: 45.0
        },
        shot_origin,
        target
    ));
}
