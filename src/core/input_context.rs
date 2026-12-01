//! PGCompany input contexts (enum 丙丘且丝丁丂丟业丈).
pub fn is_gameplay_context(state: i32) -> bool {
    (0..=20).contains(&state) && state != 6 && state != 14
}
#[cfg(test)]
#[path = "../../tests/automation/input_context.rs"]
mod tests;
