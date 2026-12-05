use super::*;

pub(super) fn attack_enabled(h: &HookState, player: Object, weapon: Object) -> bool {
    if !commands::wallbang_available()
        || !INSTALLED.load(Ordering::Acquire)
        || h.action_cleanup_requested.load(Ordering::Acquire)
        || is_menu_open()
        || !config::global().read().weapon.wallbang
        || weapon.is_null()
    {
        return false;
    }
    h.runtime
        .api()
        .zip(h.runtime.sdk())
        .is_some_and(|(api, sdk)| {
            sdk.player.is_local_with(api, player)
                && !sdk.player.is_dead(api, player)
                && sdk
                    .player
                    .equipped_weapon(api, player)
                    .or_else(|| sdk.player.current_weapon(player))
                    == Some(weapon)
        })
}

pub(super) fn begin(
    h: &HookState,
    player: Object,
    weapon: Object,
) -> Option<crate::sdk::weapon::WallbangScope<'_>> {
    if !attack_enabled(h, player, weapon) {
        return None;
    }
    let (api, sdk) = h.runtime.api().zip(h.runtime.sdk())?;
    sdk.weapon.begin_wallbang(api, weapon)
}
