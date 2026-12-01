#[test]
fn old_ranked_settings_load_as_tournament_and_save_new_name() {
    let cfg: super::misc::AutomationConfig =
        serde_json::from_value(serde_json::json!({"play_mode":"ranked"})).unwrap();
    assert_eq!(cfg.play_mode, super::misc::AutoPlayMode::Tournament);
    assert_eq!(cfg.play_mode.label(), "Tournament");
    assert_eq!(
        serde_json::to_value(cfg).unwrap()["play_mode"],
        "tournament"
    );
}
