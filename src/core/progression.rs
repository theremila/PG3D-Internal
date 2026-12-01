#[derive(Debug, PartialEq, Eq)]
pub enum ProgressionLayer {
    None,
    Wait,
    Reward,
    Road,
}

pub fn progression_layer(reward: Option<bool>, road: bool) -> ProgressionLayer {
    match reward {
        None => ProgressionLayer::Wait,
        Some(true) => ProgressionLayer::Reward,
        Some(false) if road => ProgressionLayer::Road,
        Some(false) => ProgressionLayer::None,
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ProgressionStep {
    Wait,
    CloseInfo,
    CloseRoad,
}

pub fn progression_step(
    info: Option<bool>,
    animating: Option<bool>,
    current: Option<i32>,
    target: Option<i32>,
) -> ProgressionStep {
    if info == Some(true) {
        return ProgressionStep::CloseInfo;
    }
    if info == Some(false)
        && animating == Some(false)
        && let (Some(current), Some(target)) = (current, target)
        && current >= target
    {
        return ProgressionStep::CloseRoad;
    }
    ProgressionStep::Wait
}

#[cfg(test)]
#[path = "../../tests/automation/progression.rs"]
mod tests;

#[cfg(test)]
#[path = "../../tests/automation/reward_layers.rs"]
mod layers;
