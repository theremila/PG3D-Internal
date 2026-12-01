//! Pure state transitions; no Unity handles or wall-clock sleeps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayScene {
    MatchTable,
    Progression,
    Disabled,
    Match,
    Results,
    Hub,
    Lobby,
    Recovery,
    Transition,
    Connecting,
}
#[derive(Debug, Default, Clone, Copy)]
pub struct PlayObservation {
    pub enabled: bool,
    pub progression: bool,
    pub match_table: bool,
    pub in_match: bool,
    pub results: bool,
    pub recovery: bool,
    pub connecting: bool,
    pub hub: bool,
    pub lobby: bool,
}
pub fn classify_play_scene(observed: PlayObservation) -> PlayScene {
    if !observed.enabled {
        PlayScene::Disabled
    } else if observed.progression {
        PlayScene::Progression
    } else if observed.results {
        PlayScene::Results
    } else if observed.recovery {
        PlayScene::Recovery
    } else if observed.match_table {
        PlayScene::MatchTable
    } else if observed.in_match {
        PlayScene::Match
    } else if observed.connecting {
        PlayScene::Connecting
    } else if observed.hub {
        PlayScene::Hub
    } else if observed.lobby {
        PlayScene::Lobby
    } else {
        PlayScene::Transition
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayAction {
    LeaveMatch,
    DismissProgression,
    SelectMode,
    SelectMap,
    Start,
    ProcessResults,
    Recover,
    OpenHub,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Phase {
    #[default]
    Idle,
    Mode,
    Map,
    Searching,
}
#[derive(Default)]
pub struct Automation {
    respawn_disarmed: bool,
    cursor_pending: bool,
    cursor_written_frame: Option<i32>,
    results_seen: bool,
    phase: Phase,
    scene: Option<PlayScene>,
    next_action_ms: u64,
    last_frame: Option<i32>,
}
impl Automation {
    pub fn begin_frame(&mut self, frame: i32) -> bool {
        if self.last_frame == Some(frame) {
            return false;
        }
        self.last_frame = Some(frame);
        true
    }
    pub fn try_respawn(&mut self, ready: bool) -> bool {
        if !ready {
            self.respawn_disarmed = false;
            return false;
        }
        if self.respawn_disarmed {
            return false;
        }
        self.respawn_disarmed = true;
        true
    }
    pub fn rearm_respawn(&mut self) {
        self.respawn_disarmed = false;
    }
    pub fn request_cursor_enforce(&mut self) {
        self.cursor_pending = true;
        self.cursor_written_frame = None;
    }
    /// Wait for the actual respawn transition, irrespective of its duration.
    pub fn cursor_enforce_ready(
        &mut self,
        in_match: bool,
        window_hidden: bool,
        alive: bool,
        menu_open: bool,
    ) -> bool {
        if !in_match {
            self.cursor_restored();
        }
        self.cursor_pending && in_match && window_hidden && alive && !menu_open
    }
    pub fn cursor_pending(&self) -> bool {
        self.cursor_pending
    }

    pub fn cursor_restored(&mut self) {
        self.cursor_pending = false;
        self.cursor_written_frame = None;
    }
    /// Return true when a write is needed. A write can only be acknowledged on
    /// a later player update; reading back our own setter is not confirmation.
    pub fn cursor_observed(&mut self, frame: i32, locked: bool) -> bool {
        if !self.cursor_pending || self.cursor_written_frame == Some(frame) {
            return false;
        }
        if self.cursor_written_frame.is_some() && locked {
            self.cursor_restored();
            return false;
        }
        self.cursor_written_frame = Some(frame);
        true
    }
    pub fn play_step(&mut self, scene: PlayScene, now_ms: u64) -> Option<PlayAction> {
        match scene {
            PlayScene::Results | PlayScene::Progression => self.results_seen = true,
            PlayScene::Disabled | PlayScene::Lobby | PlayScene::Hub => self.results_seen = false,
            PlayScene::MatchTable if !self.results_seen => {
                self.scene = Some(scene);
                self.phase = Phase::Idle;
                self.next_action_ms = 0;
                return None;
            }
            _ => (),
        }
        if scene == PlayScene::Disabled {
            self.phase = Phase::Idle;
            self.scene = None;
            self.next_action_ms = 0;
            return None;
        }
        if self.scene != Some(scene) {
            self.phase = Phase::Idle;
            self.next_action_ms = 0;
            self.scene = Some(scene);
        }
        if now_ms < self.next_action_ms {
            return None;
        }
        let (action, phase, retry_ms) = match scene {
            PlayScene::Hub => match self.phase {
                Phase::Idle | Phase::Searching => (PlayAction::SelectMode, Phase::Mode, 0),
                Phase::Mode => (PlayAction::SelectMap, Phase::Map, 0),
                _ => (PlayAction::Start, Phase::Searching, 15_000),
            },
            PlayScene::Lobby => (PlayAction::OpenHub, Phase::Idle, 5_000),
            PlayScene::MatchTable => (PlayAction::LeaveMatch, Phase::Idle, 500),
            PlayScene::Progression => (PlayAction::DismissProgression, Phase::Idle, 500),
            PlayScene::Results => (PlayAction::ProcessResults, Phase::Idle, 500),
            PlayScene::Recovery => (PlayAction::Recover, Phase::Idle, 5_000),
            _ => {
                self.phase = Phase::Idle;
                return None;
            }
        };
        self.phase = phase;
        self.next_action_ms = now_ms.saturating_add(retry_ms);
        Some(action)
    }
    /// Menu edits must rerun preparation, but must not duplicate an active search.
    pub fn pause_preparation(&mut self) {
        if matches!(self.phase, Phase::Mode | Phase::Map) {
            self.phase = Phase::Idle;
            self.next_action_ms = 0;
        }
    }

    pub fn play_failed(&mut self, now_ms: u64) {
        self.phase = Phase::Idle;
        self.next_action_ms = now_ms.saturating_add(1_000);
    }
}
#[cfg(test)]
#[path = "../../tests/automation/state.rs"]
mod tests;
