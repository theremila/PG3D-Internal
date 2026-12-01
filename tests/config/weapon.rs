#[test]
fn removed_quick_actions_are_ignored_on_load_and_not_saved() {
    let cfg: super::weapon::WeaponConfig = serde_json::from_value(serde_json::json!({
        "quick_reload":1.0,"quick_swap":1.0,"no_spread":true
    }))
    .unwrap();
    assert!(cfg.no_spread);
    let saved = serde_json::to_value(cfg).unwrap();
    assert!(saved.get("quick_reload").is_none());
    assert!(saved.get("quick_swap").is_none());
}
