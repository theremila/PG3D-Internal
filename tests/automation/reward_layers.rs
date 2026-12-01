use super::*;
#[test]
fn modal_reward_blocks_underlying_road_and_unknown_visibility_waits() {
    assert_eq!(
        progression_layer(Some(true), true),
        ProgressionLayer::Reward
    );
    assert_eq!(progression_layer(None, true), ProgressionLayer::Wait);
    assert_eq!(progression_layer(Some(false), true), ProgressionLayer::Road);
    assert_eq!(
        progression_layer(Some(false), false),
        ProgressionLayer::None
    );
}
