use super::Vec3;

#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Vec2 {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Ray {
    pub origin: Vec3,
    pub direction: Vec3,
}

#[derive(Debug, Clone, Copy, Default)]
#[repr(C)]
pub struct Bounds {
    pub center: Vec3,
    pub extents: Vec3,
}
