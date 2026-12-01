use super::*;
#[test]
fn early_table_and_unknown_reward_state_never_leave() {
    assert_eq!(ResultUi::default().step(), ResultStep::Wait);
    let mut ui = ResultUi {
        advance: Some(false),
        accept: Some(false),
        continue_ready: Some(true),
        reward_window: None,
        tournament_continue: None,
    };
    assert_eq!(ui.step(), ResultStep::Wait);
    ui.reward_window = Some(true);
    assert_eq!(ui.step(), ResultStep::Wait);
}
#[test]
fn reward_confirmation_precedes_exit_even_if_continue_is_visible() {
    let mut ui = ResultUi {
        advance: Some(true),
        accept: Some(true),
        continue_ready: Some(true),
        reward_window: Some(false),
        tournament_continue: None,
    };
    assert_eq!(ui.step(), ResultStep::AcceptReward);
    ui.accept = Some(false);
    assert_eq!(ui.step(), ResultStep::AdvanceReward);
    ui.advance = Some(false);
    assert_eq!(ui.step(), ResultStep::Leave);
}

#[test]
fn tournament_continue_advances_rewards_instead_of_exiting_match() {
    let mut ui = ResultUi {
        tournament_continue: Some(false),
        continue_ready: Some(true),
        advance: Some(false),
        accept: Some(false),
        reward_window: Some(false),
    };
    assert_eq!(ui.step(), ResultStep::Wait);
    ui.tournament_continue = Some(true);
    assert_eq!(ui.step(), ResultStep::AdvanceTournament);
    ui.tournament_continue = None;
    assert_eq!(ui.step(), ResultStep::Leave);
}

#[test]
fn tournament_never_advances_under_a_reward_overlay() {
    let mut ui = ResultUi {
        advance: Some(false),
        accept: Some(true),
        reward_window: Some(true),
        tournament_continue: Some(true),
        ..Default::default()
    };
    assert_eq!(ui.step(), ResultStep::AcceptReward);
    ui.accept = Some(false);
    ui.advance = Some(true);
    assert_eq!(ui.step(), ResultStep::AdvanceReward);
    ui.advance = Some(false);
    assert_eq!(ui.step(), ResultStep::Wait);
    ui.reward_window = None;
    assert_eq!(ui.step(), ResultStep::Wait);
    ui.reward_window = Some(false);
    assert_eq!(ui.step(), ResultStep::AdvanceTournament);
}
