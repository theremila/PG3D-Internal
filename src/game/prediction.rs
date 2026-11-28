use crate::unity::Vec3;

pub fn extrapolate(position: Vec3, velocity: Vec3, seconds: f32) -> Vec3 {
    if !seconds.is_finite() || !velocity.len().is_finite() {
        return position;
    }
    position.add(velocity.scale(seconds.clamp(0.0, 0.2)))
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
}
