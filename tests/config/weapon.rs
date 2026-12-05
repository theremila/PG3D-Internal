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

#[test]
fn double_tap_is_opt_in_and_round_trips() {
    let cfg: super::weapon::WeaponConfig = serde_json::from_str("{}").unwrap();
    assert!(!cfg.double_tap);
    let cfg: super::weapon::WeaponConfig = serde_json::from_str(r#"{"double_tap":true}"#).unwrap();
    assert!(cfg.any_active());
    assert_eq!(serde_json::to_value(cfg).unwrap()["double_tap"], true);
}

#[test]
fn removed_two_shot_kill_is_ignored_on_load_and_not_saved() {
    let profile: super::AimProfile =
        serde_json::from_str(r#"{"two_shot_kill":true,"fov":45.0}"#).unwrap();
    assert_eq!(profile.fov, 45.0);
    assert!(
        serde_json::to_value(profile)
            .unwrap()
            .get("two_shot_kill")
            .is_none()
    );
}

#[test]
fn wallbang_is_opt_in_and_round_trips() {
    let default: super::weapon::WeaponConfig = serde_json::from_str("{}").unwrap();
    assert!(!default.wallbang);
    let enabled: super::weapon::WeaponConfig =
        serde_json::from_str(r#"{"wallbang":true}"#).unwrap();
    assert!(enabled.any_active());
    assert_eq!(serde_json::to_value(enabled).unwrap()["wallbang"], true);
}
