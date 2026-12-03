use super::double_tap::{dispatch_pair, is_second_shot};
use std::cell::Cell;

#[test]
fn emits_pair_before_returning_and_never_queues_work() {
    let mut shots = 0;
    dispatch_pair(true, || true, || shots += 1);
    assert_eq!(shots, 2);
    dispatch_pair(false, || true, || shots += 1);
    assert_eq!(shots, 3);
}

#[test]
fn nested_emission_paths_do_not_multiply_the_pair() {
    let mut shots = 0;
    dispatch_pair(
        true,
        || true,
        || {
            dispatch_pair(
                true,
                || true,
                || {
                    dispatch_pair(true, || true, || shots += 1);
                },
            );
        },
    );
    assert_eq!(shots, 2);
    dispatch_pair(true, || true, || shots += 1);
    assert_eq!(shots, 4);
}

#[test]
fn weapon_change_unload_or_death_can_cancel_second_emission() {
    let live = Cell::new(true);
    let mut shots = 0;
    dispatch_pair(
        true,
        || live.get(),
        || {
            shots += 1;
            live.set(false);
        },
    );
    assert_eq!(shots, 1);
}

#[test]
fn panic_restores_reentry_guard() {
    let result = std::panic::catch_unwind(|| {
        dispatch_pair(true, || true, || panic!("native fixture failed"));
    });
    assert!(result.is_err());
    let mut shots = 0;
    dispatch_pair(true, || true, || shots += 1);
    assert_eq!(shots, 2);
}

#[test]
fn second_shot_flag_is_active_only_during_second_emission() {
    assert!(!is_second_shot());
    let mut flags = Vec::new();
    dispatch_pair(true, || true, || flags.push(is_second_shot()));
    assert_eq!(flags, vec![false, true]);
    assert!(!is_second_shot());
}
