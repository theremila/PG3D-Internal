use super::*;
use crate::features::automation::{PlayAction, PlayObservation, PlayScene, classify_play_scene};
use crate::game::automation::view;
use crate::il2cpp::Il2CppApi;
use crate::sdk::Pg3dSdk;
use std::sync::atomic::{AtomicBool, Ordering};

static TICKING: AtomicBool = AtomicBool::new(false);
struct TickGuard;
impl Drop for TickGuard {
    fn drop(&mut self) {
        TICKING.store(false, Ordering::Release);
    }
}

pub(super) fn tick(h: &HookState, api: &Il2CppApi, sdk: &Pg3dSdk) {
    if !INSTALLED.load(Ordering::Acquire)
        || h.action_cleanup_requested.load(Ordering::Acquire)
        || TICKING.swap(true, Ordering::AcqRel)
    {
        return;
    }
    let _guard = TickGuard;
    let disabled = {
        let config = config::global().read();
        !config.misc.automation.auto_play && !config.misc.automation.auto_respawn
    };
    if disabled {
        let mut automation = h.automation.lock();
        automation.play_step(PlayScene::Disabled, 0);
        automation.try_respawn(false);
        if !automation.cursor_pending() {
            return;
        }
    }
    let Some(frame) = sdk.unity.frame_count(api) else {
        return;
    };
    if !h.automation.lock().begin_frame(frame) {
        return;
    }
    run(h, api, sdk);
}

fn run(h: &HookState, api: &Il2CppApi, sdk: &Pg3dSdk) {
    let (auto_play, auto_respawn, play_mode) = {
        let config = config::global().read();
        let cfg = &config.misc.automation;
        (cfg.auto_play, cfg.auto_respawn, cfg.play_mode)
    };
    let Some(game) = sdk.automation.as_ref() else {
        return;
    };
    let progression = game.progression_visible(api, &sdk.unity);
    let in_match = game.in_match(api);
    let results = game.results_window(&sdk.unity, api);
    let match_table = game.match_table_window(api, &sdk.unity);
    let connection = game.recovery_window(&sdk.unity, api);
    let recovery = connection
        .filter(|&connection| h.failed_connection.load(Ordering::Acquire) == connection as usize);
    let connecting = connection.is_some() && recovery.is_none();
    let menu_open = is_menu_open();
    let window =
        if auto_respawn && !menu_open && results.is_none() && !h.automation.lock().cursor_pending()
        {
            game.respawn_window(api)
                .filter(|&w| game.respawn_ready(api, w))
        } else {
            None
        };
    let fire = h.automation.lock().try_respawn(window.is_some());
    if fire && let Some(window) = window {
        if game.request_respawn(api, window) {
            h.automation.lock().request_cursor_enforce();
        } else {
            h.automation.lock().rearm_respawn();
        }
    }
    if !in_match {
        h.automation.lock().cursor_restored();
    }
    if auto_play && let Some(error) = game.play_binding_error() {
        view().write().status = error;
        return;
    }
    let hub = game
        .hub_window(api)
        .filter(|&w| game.hub_visible(&sdk.unity, api, w));
    let lobby = game.lobby_window(&sdk.unity, api);
    let now_ms = h.started_at.elapsed().as_millis().min(u64::MAX as u128) as u64;
    // Let the user choose a map before starting; Unity work still runs only here.
    if menu_open
        && auto_play
        && !progression
        && !in_match
        && !connecting
        && results.is_none()
        && recovery.is_none()
    {
        h.automation.lock().pause_preparation();
        view().write().status = "Configure maps, then close the menu to play";
        if hub.is_none()
            && !in_match
            && let Some(lobby) = lobby
        {
            let action = h.automation.lock().play_step(PlayScene::Lobby, now_ms);
            if action == Some(PlayAction::OpenHub) && !game.open_hub(api, lobby) {
                h.automation.lock().play_failed(now_ms);
            }
        }
        if let Some(hub) = hub
            && !play_mode.tournament()
        {
            let mode = play_mode.game_mode();
            let due = view().write().catalog_due(mode, now_ms);
            if due
                && game.select_mode(api, &sdk.unity, hub, mode)
                && let Some(names) = game.map_names(api, hub, mode)
                && !names.is_empty()
            {
                let mut catalog = view().write();
                catalog.mode = Some(mode);
                catalog.maps = names;
                catalog.pending_mode = None;
            }
        }
        return;
    }
    let scene = classify_play_scene(PlayObservation {
        enabled: auto_play,
        progression,
        match_table: match_table.is_some(),
        in_match,
        results: results.is_some(),
        recovery: recovery.is_some(),
        connecting,
        hub: hub.is_some(),
        lobby: lobby.is_some(),
    });
    // Opening our menu must not turn a live match into a hub or reset an active search.
    if menu_open && auto_play {
        return;
    }
    {
        let mut status = view().write();
        status.status = match scene {
            PlayScene::Disabled => "Disabled",
            PlayScene::Progression => "Processing progression rewards",
            PlayScene::Match => "In match",
            PlayScene::MatchTable => "Leaving completed match",
            PlayScene::Results => "Processing match rewards",
            PlayScene::Recovery => "Recovering connection",
            PlayScene::Hub => "Preparing matchmaking",
            PlayScene::Lobby => "Opening mode hub",
            PlayScene::Transition => "Waiting for lobby",
            PlayScene::Connecting => "Connecting to server",
        };
    }
    if matches!(scene, PlayScene::Hub | PlayScene::Lobby) {
        h.failed_connection.store(0, Ordering::Release);
    }
    let action = h.automation.lock().play_step(scene, now_ms);
    let succeeded = match action {
        Some(PlayAction::LeaveMatch) => {
            match_table.is_some_and(|window| game.leave_match_table(api, &sdk.unity, window))
        }
        Some(PlayAction::DismissProgression) => game.dismiss_progression(api, &sdk.unity),
        Some(PlayAction::OpenHub) => lobby.is_some_and(|w| game.open_hub(api, w)),
        Some(PlayAction::SelectMode) => {
            hub.is_some_and(|hub| game.select_mode(api, &sdk.unity, hub, play_mode.game_mode()))
        }
        Some(PlayAction::SelectMap) => hub.is_some_and(|hub| {
            if play_mode.tournament() {
                return game.prepare_tournament(api, &sdk.unity, hub);
            }
            let Some(names) = game.map_names(api, hub, play_mode.game_mode()) else {
                return false;
            };
            {
                let mut v = view().write();
                v.mode = Some(play_mode.game_mode());
                v.maps = names;
            }
            let map_name = config::global()
                .read()
                .misc
                .automation
                .play_map_name
                .clone();
            game.select_map_named(api, hub, play_mode.game_mode(), &map_name)
        }),
        Some(PlayAction::Start) => hub.is_some_and(|hub| {
            // A new attempt must not inherit a failure from the same connection object.
            // Clear before invocation so a synchronous new failure is preserved.
            h.failed_connection.store(0, Ordering::Release);
            if play_mode.tournament() {
                game.start_tournament(api, &sdk.unity, hub)
            } else {
                game.start_battle(api, &sdk.unity, hub)
            }
        }),
        Some(PlayAction::ProcessResults) => {
            results.is_some_and(|w| game.process_results(&sdk.unity, api, w))
        }
        Some(PlayAction::Recover) => recovery.is_some_and(|w| game.cancel_recovery(api, w)),
        None => true,
    };
    if let Some(action) = action {
        crate::core::diagnostics::record_event(|| {
            format!(
                "[automation] scene={scene:?} action={action:?} accepted={succeeded} in_match={in_match} connecting={connecting} hub={} mode={} map={:?}",
                hub.is_some(),
                play_mode.label(),
                config::global().read().misc.automation.play_map_name
            )
        });
    }
    if !succeeded {
        h.automation.lock().play_failed(now_ms);
        view().write().status = "Waiting for game UI / binding unavailable";
    }
}

/// Runs after the original local-player Update, when respawn has actually completed.
pub(super) fn post_player_update(h: &HookState, api: &Il2CppApi, sdk: &Pg3dSdk, player: Object) {
    if !h.automation.lock().cursor_pending() {
        return;
    }
    let Some(game) = sdk.automation.as_ref() else {
        return;
    };
    let in_match = game.in_match(api);
    let shown = game.respawn_shown(api);
    let alive = sdk.player.is_alive(api, player);
    let menu_open = is_menu_open();
    // Never hold the state mutex across managed calls (they can dispatch callbacks).
    let ready =
        h.automation
            .lock()
            .cursor_enforce_ready(in_match, shown == Some(false), alive, menu_open);
    if !ready
        || game.results_window(&sdk.unity, api).is_some()
        || !game.pause_is_closed(api, &sdk.unity)
    {
        crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::Respawn, || {
            format!(
                "[respawn] waiting match={in_match} shown={shown:?} alive={alive} menu={menu_open} input={:?}",
                game.input_context(api)
            )
        });
        return;
    }
    let before = game.input_context(api);
    let input_ready = game.restore_gameplay_input(api);
    crate::core::diagnostics::record(crate::core::diagnostics::DiagChannel::Respawn, || {
        format!(
            "[respawn] restore input_before={before:?} input_after={:?} ready={input_ready}",
            game.input_context(api)
        )
    });
    if !input_ready {
        return;
    }
    let Some(frame) = sdk.unity.frame_count(api) else {
        return;
    };
    let locked = h.input.game_cursor_locked(api);
    if h.automation.lock().cursor_observed(frame, locked) {
        h.input.force_lock_cursor();
    }
}
