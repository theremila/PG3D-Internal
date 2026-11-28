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
mod jump_tests {
    use super::JumpGate;

    #[test]
    fn holding_space_does_not_rearm_double_jump_every_frame() {
        let mut gate = JumpGate::default();
        assert!(gate.allow_double_jump(1, true));
        assert!(gate.allow_double_jump(1, true));
        assert!(!gate.allow_double_jump(2, true));
        assert!(!gate.allow_double_jump(3, true));
        assert!(gate.allow_double_jump(4, false));
        assert!(gate.allow_double_jump(5, true));
        assert!(!gate.allow_double_jump(6, true));
    }
}
