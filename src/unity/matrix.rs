/// Unity Matrix4x4 is sixteen column-major floats at the managed ABI boundary.
#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Mat4(pub [f32; 16]);
impl Mat4 {
    #[cfg(test)]
    pub fn identity() -> Self {
        Self(std::array::from_fn(|i| if i % 5 == 0 { 1.0 } else { 0.0 }))
    }
    pub fn multiply(self, rhs: Self) -> Self {
        Self(std::array::from_fn(|i| {
            let row = i % 4;
            let col = i / 4;
            (0..4)
                .map(|k| self.0[k * 4 + row] * rhs.0[col * 4 + k])
                .sum()
        }))
    }
}
