mod matrix;
mod quaternion;
mod types;
mod vector;

pub use matrix::Mat4;
pub use quaternion::Quat;
pub use types::{Bounds, Ray, Vec2};
pub use vector::Vec3;

#[cfg(test)]
#[path = "../../tests/math/operations.rs"]
mod tests;
