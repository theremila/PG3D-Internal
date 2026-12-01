use super::*;
use crate::core::progression::{ProgressionLayer, progression_layer};

pub(super) struct ProgressionSdk {
    universal: super::universal_reward::UniversalRewardSdk,
    road: super::progress_road::ProgressRoadSdk,
}
impl ProgressionSdk {
    pub fn resolve(api: &Il2CppApi, game: Image, core: Image) -> Option<Self> {
        Some(Self {
            universal: super::universal_reward::UniversalRewardSdk::resolve(api, game, core)?,
            road: super::progress_road::ProgressRoadSdk::resolve(api, game)?,
        })
    }
    fn layer(&self, api: &Il2CppApi, unity: &UnitySdk) -> ProgressionLayer {
        progression_layer(self.universal.visible(api), self.road.visible(api, unity))
    }
    pub fn visible(&self, api: &Il2CppApi, unity: &UnitySdk) -> bool {
        self.layer(api, unity) != ProgressionLayer::None
    }
    pub fn dismiss(&self, api: &Il2CppApi, unity: &UnitySdk) -> bool {
        match self.layer(api, unity) {
            ProgressionLayer::Reward => self.universal.claim(api, unity),
            ProgressionLayer::Road => self.road.advance(api, unity),
            ProgressionLayer::Wait => true,
            ProgressionLayer::None => false,
        }
    }
}
impl AutomationSdk {
    pub fn progression_visible(&self, api: &Il2CppApi, unity: &UnitySdk) -> bool {
        self.progression
            .as_ref()
            .is_some_and(|p| p.visible(api, unity))
    }
    pub fn dismiss_progression(&self, api: &Il2CppApi, unity: &UnitySdk) -> bool {
        self.progression
            .as_ref()
            .is_some_and(|p| p.dismiss(api, unity))
    }
}
