use crate::unity::Vec3;

const MAX_FLIGHT_TIME: f32 = 3.0;

pub fn extrapolate(position: Vec3, velocity: Vec3, seconds: f32) -> Vec3 {
    if !seconds.is_finite() || !velocity.len().is_finite() {
        return position;
    }
    position.add(velocity.scale(seconds.clamp(0.0, 0.2)))
}

/// Solves exact projectile intercept time `t` for a linearly moving target (`|d + v*t| = s*t`)
/// and refines `t` for optional vertical gravity drop (`+0.5 * g * t^2`).
pub fn predict_intercept(
    origin: Vec3,
    target: Vec3,
    velocity: Vec3,
    speed: f32,
    gravity: f32,
) -> Vec3 {
    if !speed.is_finite() || speed <= 1e-3 || !velocity.len().is_finite() {
        return target;
    }

    let d = target.sub(origin);
    let mut t = solve_linear_intercept_time(d, velocity, speed)
        .unwrap_or_else(|| d.len() / speed)
        .clamp(0.0, MAX_FLIGHT_TIME);

    let g = if gravity.is_finite() && gravity > 0.0 {
        gravity
    } else {
        0.0
    };

    if g > 0.0 {
        // Refine time-of-flight along the compensated parabolic arc (6 steps handles steep lobs).
        for _ in 0..6 {
            let mut aim = target.add(velocity.scale(t));
            aim.y += 0.5 * g * t * t;
            t = (origin.distance(aim) / speed).clamp(0.0, MAX_FLIGHT_TIME);
        }
    }

    let mut predicted = target.add(velocity.scale(t));
    if g > 0.0 {
        predicted.y += 0.5 * g * t * t;
    }
    predicted
}

fn solve_linear_intercept_time(rel_pos: Vec3, vel: Vec3, speed: f32) -> Option<f32> {
    let a = vel.len_sq() - speed * speed;
    let b = 2.0 * rel_pos.dot(vel);
    let c = rel_pos.len_sq();

    if c <= 1e-8 {
        return Some(0.0);
    }

    if a.abs() < 1e-6 {
        return if b < -1e-6 { Some(-c / b) } else { None };
    }

    let disc = b * b - 4.0 * a * c;
    if disc < 0.0 {
        return None;
    }

    let sqrt_disc = disc.sqrt();
    let t1 = (-b - sqrt_disc) / (2.0 * a);
    let t2 = (-b + sqrt_disc) / (2.0 * a);

    match (t1 > 0.0, t2 > 0.0) {
        (true, true) => Some(t1.min(t2)),
        (true, false) => Some(t1),
        (false, true) => Some(t2),
        (false, false) => None,
    }
}

/// Maximum distance between a shot ray's initial origin (camera/muzzle) and local head.
const INITIAL_ORIGIN_RADIUS: f32 = 4.5;
/// Maximum perpendicular drift for wallbreak continuation rays along `shot_origin -> target`.
const WALLBREAK_CORRIDOR_RADIUS: f32 = 0.75;

/// Returns `true` if a game raycast at `ray_origin` belongs to the local player's shot:
/// either an initial camera/muzzle ray near `shot_origin`, or a wallbreak continuation
/// ray stepped forward along the `shot_origin -> target` segment.
pub fn should_redirect_ray(ray_origin: Vec3, shot_origin: Vec3, target: Vec3) -> bool {
    if ray_origin.distance(shot_origin) <= INITIAL_ORIGIN_RADIUS {
        return true;
    }
    let seg = target.sub(shot_origin);
    let seg_len = seg.len();
    if !seg_len.is_finite() || seg_len <= INITIAL_ORIGIN_RADIUS {
        return false;
    }
    let seg_dir = seg.scale(1.0 / seg_len);
    let rel = ray_origin.sub(shot_origin);
    let proj = rel.dot(seg_dir);
    if proj <= 0.0 || proj >= seg_len {
        return false;
    }
    let closest = shot_origin.add(seg_dir.scale(proj));
    ray_origin.distance(closest) <= WALLBREAK_CORRIDOR_RADIUS
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
