use super::*;
#[test]
fn loaded_match_takes_precedence_over_persistent_hub() {
    let scene = classify_play_scene(PlayObservation {
        enabled: true,
        in_match: true,
        hub: true,
        lobby: true,
        ..Default::default()
    });
    assert_eq!(scene, PlayScene::Match);
    let mut a = Automation::default();
    assert_eq!(a.play_step(scene, 0), None);
    assert_eq!(a.play_step(scene, 60_000), None);
}
#[test]
fn active_connection_does_not_restart_matchmaking_from_hidden_hub() {
    let scene = classify_play_scene(PlayObservation {
        enabled: true,
        connecting: true,
        hub: true,
        lobby: true,
        ..Default::default()
    });
    let mut a = Automation::default();
    assert_eq!(a.play_step(scene, 0), None);
    assert_eq!(a.play_step(scene, 60_000), None);
}

#[test]
fn respawn_uses_edge_and_rearms() {
    let mut a = Automation::default();
    assert!(a.try_respawn(true));
    assert!(!a.try_respawn(true));
    assert!(!a.try_respawn(false));
    assert!(a.try_respawn(true));
    a.rearm_respawn();
    assert!(a.try_respawn(true));
}
#[test]
fn cursor_waits_for_completed_respawn_even_after_many_frames() {
    let mut a = Automation::default();
    a.request_cursor_enforce();
    for _ in 0..120 {
        assert!(!a.cursor_enforce_ready(true, false, false, false));
    }
    assert!(!a.cursor_enforce_ready(true, true, true, true));
    assert!(a.cursor_enforce_ready(true, true, true, false));
    a.cursor_restored();
    assert!(!a.cursor_enforce_ready(true, true, true, false));
}
#[test]
fn immediate_readback_does_not_acknowledge_cursor_restore() {
    let mut a = Automation::default();
    a.request_cursor_enforce();
    assert!(a.cursor_observed(10, false));
    assert!(!a.cursor_observed(10, true));
    assert!(a.cursor_pending());
    // A later game writer undid our lock: retry, without expiring a frame cap.
    assert!(a.cursor_observed(11, false));
    assert!(a.cursor_pending());
    assert!(!a.cursor_observed(12, true));
    assert!(!a.cursor_pending());
}

#[test]
fn leaving_match_cancels_pending_cursor_restore() {
    let mut a = Automation::default();
    a.request_cursor_enforce();
    assert!(!a.cursor_enforce_ready(false, true, true, false));
    assert!(!a.cursor_enforce_ready(true, true, true, false));
}
#[test]
fn plays_sequentially_without_spamming_search() {
    let mut a = Automation::default();
    assert_eq!(a.play_step(PlayScene::Hub, 0), Some(PlayAction::SelectMode));
    assert_eq!(a.play_step(PlayScene::Hub, 1), Some(PlayAction::SelectMap));
    assert_eq!(a.play_step(PlayScene::Hub, 2), Some(PlayAction::Start));
    assert_eq!(a.play_step(PlayScene::Hub, 100), None);
    assert_eq!(
        a.play_step(PlayScene::Hub, 15_002),
        Some(PlayAction::SelectMode)
    );
}
#[test]
fn result_exits_then_fresh_search_and_kick_rearms() {
    let mut a = Automation::default();
    assert_eq!(a.play_step(PlayScene::Match, 0), None);
    assert_eq!(
        a.play_step(PlayScene::Results, 1),
        Some(PlayAction::ProcessResults)
    );
    assert_eq!(a.play_step(PlayScene::Results, 2), None);
    assert_eq!(a.play_step(PlayScene::Transition, 3), None);
    assert_eq!(a.play_step(PlayScene::Hub, 4), Some(PlayAction::SelectMode));
    assert_eq!(a.play_step(PlayScene::Match, 5), None);
    assert_eq!(
        a.play_step(PlayScene::Recovery, 6),
        Some(PlayAction::Recover)
    );
    assert_eq!(a.play_step(PlayScene::Hub, 7), Some(PlayAction::SelectMode));
}
#[test]
fn lobby_opens_hub_without_repeating_every_frame() {
    let mut a = Automation::default();
    assert_eq!(a.play_step(PlayScene::Lobby, 0), Some(PlayAction::OpenHub));
    assert_eq!(a.play_step(PlayScene::Lobby, 1), None);
    assert_eq!(a.play_step(PlayScene::Hub, 2), Some(PlayAction::SelectMode));
}

#[test]
fn menu_map_edit_repeats_selection_before_starting() {
    let mut a = Automation::default();
    assert_eq!(a.play_step(PlayScene::Hub, 0), Some(PlayAction::SelectMode));
    assert_eq!(a.play_step(PlayScene::Hub, 1), Some(PlayAction::SelectMap));
    a.pause_preparation();
    assert_eq!(a.play_step(PlayScene::Hub, 2), Some(PlayAction::SelectMode));
    assert_eq!(a.play_step(PlayScene::Hub, 3), Some(PlayAction::SelectMap));
    assert_eq!(a.play_step(PlayScene::Hub, 4), Some(PlayAction::Start));
    a.pause_preparation();
    assert_eq!(a.play_step(PlayScene::Hub, 5), None);
}

#[test]
fn failure_retries_and_disabling_resets() {
    let mut a = Automation::default();
    a.play_step(PlayScene::Hub, 0);
    a.play_failed(0);
    assert_eq!(a.play_step(PlayScene::Hub, 999), None);
    assert_eq!(
        a.play_step(PlayScene::Hub, 1000),
        Some(PlayAction::SelectMode)
    );
    a.play_step(PlayScene::Disabled, 1001);
    assert_eq!(
        a.play_step(PlayScene::Hub, 1002),
        Some(PlayAction::SelectMode)
    );
}
#[test]
fn only_one_tick_per_frame() {
    let mut a = Automation::default();
    assert!(a.begin_frame(0));
    assert!(!a.begin_frame(0));
    assert!(a.begin_frame(1));
}

#[test]
fn level_up_content_blocks_matchmaking_until_dismissed() {
    let mut a = Automation::default();
    let scene = classify_play_scene(PlayObservation {
        enabled: true,
        progression: true,
        hub: true,
        lobby: true,
        ..Default::default()
    });
    assert_eq!(scene, PlayScene::Progression);
    assert_eq!(a.play_step(scene, 0), Some(PlayAction::DismissProgression));
    assert_eq!(a.play_step(scene, 499), None);
    assert_eq!(
        a.play_step(scene, 500),
        Some(PlayAction::DismissProgression)
    );
    assert_eq!(
        a.play_step(PlayScene::Hub, 501),
        Some(PlayAction::SelectMode)
    );
    assert_eq!(
        classify_play_scene(PlayObservation {
            enabled: false,
            progression: true,
            ..Default::default()
        }),
        PlayScene::Disabled
    );
}

#[test]
fn fresh_match_table_does_not_authorize_quit() {
    let scene = classify_play_scene(PlayObservation {
        enabled: true,
        match_table: true,
        in_match: true,
        connecting: true,
        ..Default::default()
    });
    assert_eq!(scene, PlayScene::MatchTable);
    let mut a = Automation::default();
    assert_eq!(a.play_step(scene, 0), None);
    assert_eq!(a.play_step(scene, 10_000), None);
}

#[test]
fn results_then_quit_then_new_search_never_replays_the_current_room() {
    let mut a = Automation::default();
    assert_eq!(
        a.play_step(PlayScene::Results, 0),
        Some(PlayAction::ProcessResults)
    );
    assert_eq!(
        a.play_step(PlayScene::MatchTable, 1),
        Some(PlayAction::LeaveMatch)
    );
    assert_eq!(a.play_step(PlayScene::Transition, 2), None);
    assert_eq!(a.play_step(PlayScene::Lobby, 3), Some(PlayAction::OpenHub));
    assert_eq!(a.play_step(PlayScene::Hub, 4), Some(PlayAction::SelectMode));
    assert_eq!(a.play_step(PlayScene::Hub, 5), Some(PlayAction::SelectMap));
    assert_eq!(a.play_step(PlayScene::Hub, 6), Some(PlayAction::Start));
}

#[test]
fn previous_result_cannot_authorize_exit_from_the_next_match() {
    let mut a = Automation::default();
    assert_eq!(
        a.play_step(PlayScene::Results, 0),
        Some(PlayAction::ProcessResults)
    );
    assert_eq!(
        a.play_step(PlayScene::MatchTable, 1),
        Some(PlayAction::LeaveMatch)
    );
    assert_eq!(a.play_step(PlayScene::Lobby, 2), Some(PlayAction::OpenHub));
    assert_eq!(a.play_step(PlayScene::Hub, 3), Some(PlayAction::SelectMode));
    assert_eq!(a.play_step(PlayScene::Hub, 4), Some(PlayAction::SelectMap));
    assert_eq!(a.play_step(PlayScene::Hub, 5), Some(PlayAction::Start));
    assert_eq!(a.play_step(PlayScene::Connecting, 6), None);
    assert_eq!(a.play_step(PlayScene::MatchTable, 7), None);
}

#[test]
fn progression_preserves_result_exit_but_disabling_autoplay_clears_it() {
    let mut a = Automation::default();
    a.play_step(PlayScene::Results, 0);
    assert_eq!(
        a.play_step(PlayScene::Progression, 1),
        Some(PlayAction::DismissProgression)
    );
    assert_eq!(
        a.play_step(PlayScene::MatchTable, 2),
        Some(PlayAction::LeaveMatch)
    );
    a.play_step(PlayScene::Disabled, 3);
    assert_eq!(a.play_step(PlayScene::MatchTable, 4), None);
}

#[test]
fn resuming_at_progression_rewards_can_finish_the_old_room() {
    let mut a = Automation::default();
    assert_eq!(
        a.play_step(PlayScene::Progression, 0),
        Some(PlayAction::DismissProgression)
    );
    assert_eq!(
        a.play_step(PlayScene::MatchTable, 1),
        Some(PlayAction::LeaveMatch)
    );
    a.play_step(PlayScene::Lobby, 2);
    assert_eq!(a.play_step(PlayScene::MatchTable, 3), None);
}
