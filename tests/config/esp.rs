use super::esp::EspConfig;

#[test]
fn legacy_globals_migrate_and_explicit_category_values_win() {
    let cfg: EspConfig = serde_json::from_value(serde_json::json!({
        "boxes":false,"show_name":false,"max_distance":500.0,"tracers":true,
        "enemies":{"enabled":true,"boxes":true,"max_distance":70.0,"tracers":false},
        "armor_items":{"enabled":true,"show_name":true,"tracers":true}
    }))
    .unwrap();
    assert!(cfg.enemies.boxes);
    assert!(!cfg.enemies.tracers);
    assert!(cfg.pets.tracers);
    assert!(!cfg.enemies.show_name);
    assert_eq!(cfg.enemies.max_distance, 70.0);
    assert_eq!(cfg.teammates.max_distance, 500.0);
    assert!(!cfg.teammates.boxes);
    assert!(cfg.armor_items.show_name && cfg.armor_items.tracers);
    assert!(!cfg.health_items.tracers);
    assert_ne!(cfg.teammates.color, cfg.enemies.color);
}

#[test]
fn category_changes_stay_independent_after_save_and_reload() {
    let mut cfg = EspConfig::default();
    cfg.armor_items.enabled = true;
    cfg.armor_items.boxes = false;
    cfg.armor_items.show_distance = false;
    cfg.armor_items.max_distance = 80.0;
    let saved = serde_json::to_value(&cfg).unwrap();
    assert!(saved.get("boxes").is_none());
    let loaded: EspConfig = serde_json::from_value(saved).unwrap();
    assert!(!loaded.armor_items.boxes && !loaded.armor_items.show_distance);
    assert_eq!(loaded.armor_items.max_distance, 80.0);
    assert!(loaded.enemies.boxes && loaded.enemies.show_distance);
    assert_eq!(loaded.enemies.max_distance, 250.0);
}

#[test]
fn disabled_render_options_do_not_keep_esp_active() {
    let mut cfg = EspConfig::default();
    cfg.enemies.enabled = true;
    cfg.enemies.boxes = false;
    cfg.enemies.show_name = false;
    cfg.enemies.show_health = false;
    cfg.enemies.show_distance = false;
    assert!(!cfg.any_active());
    cfg.enemies.tracers = true;
    assert!(cfg.any_active());
    assert!(serde_json::from_value::<EspConfig>(serde_json::json!({"armor_items":false})).is_err());
}
