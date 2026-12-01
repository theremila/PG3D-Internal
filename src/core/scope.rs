//! Cancel only the known scope multiplier, preserving all other modifiers.
pub fn without_penalty(value: f32, factor: f32) -> f32 {
    if !value.is_finite() || !factor.is_finite() || factor <= 0.0 {
        return value;
    }
    let result = value / factor;
    if result.is_finite() { result } else { value }
}
#[cfg(test)]
#[path = "../../tests/visuals/scope.rs"]
mod tests;
