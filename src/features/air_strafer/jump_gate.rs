#[derive(Default)]
pub struct JumpGate {
    frame: Option<i32>,
    held: bool,
    allowed: bool,
}

impl JumpGate {
    pub fn allow_double_jump(&mut self, frame: i32, held: bool) -> bool {
        if self.frame != Some(frame) {
            self.allowed = !held || !self.held;
            self.held = held;
            self.frame = Some(frame);
        }
        self.allowed
    }
}

#[cfg(test)]
#[path = "../../../tests/movement/jump_gate.rs"]
mod jump_tests;
