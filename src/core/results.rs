#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultStep {
    Wait,
    AdvanceReward,
    AdvanceTournament,
    AcceptReward,
    Leave,
}

#[derive(Debug, Default)]
pub struct ResultUi {
    pub advance: Option<bool>,
    pub accept: Option<bool>,
    pub continue_ready: Option<bool>,
    pub reward_window: Option<bool>,
    /// Some means the Tournament result page is active; its value is button readiness.
    pub tournament_continue: Option<bool>,
}
impl ResultUi {
    pub fn step(&self) -> ResultStep {
        if self.accept == Some(true) {
            return ResultStep::AcceptReward;
        }
        if self.advance == Some(true) {
            return ResultStep::AdvanceReward;
        }
        if self.reward_window != Some(false) {
            return ResultStep::Wait;
        }
        if let Some(ready) = self.tournament_continue {
            return if ready {
                ResultStep::AdvanceTournament
            } else {
                ResultStep::Wait
            };
        }
        if self.advance == Some(false)
            && self.accept == Some(false)
            && self.continue_ready == Some(true)
        {
            return ResultStep::Leave;
        }
        ResultStep::Wait
    }
}

#[cfg(test)]
#[path = "../../tests/automation/results.rs"]
mod tests;
