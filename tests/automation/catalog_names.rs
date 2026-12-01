use super::*;
#[test]
fn uninitialized_entries_do_not_discard_valid_localized_maps() {
    assert_eq!(
        collect_names([
            None,
            Some("  Classic Pool ".into()),
            Some("".into()),
            Some("Classic Pool".into()),
            Some("Райский курорт".into())
        ]),
        ["Classic Pool", "Райский курорт"]
    );
}
#[test]
fn mode_change_refreshes_immediately_and_partial_catalogs_refresh_later() {
    let mut refresh = CatalogRefresh::default();
    assert!(refresh.due(1, 0));
    assert!(!refresh.due(1, 999));
    assert!(refresh.due(1, 1_000));
    assert!(refresh.due(2, 1_001));
}
