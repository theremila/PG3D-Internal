use super::*;

pub(super) fn begin(
    h: &HookState,
    player: Object,
    weapon: Object,
) -> Option<crate::sdk::weapon::WallbangScope<'_>> {
    let requested = config::global().read().weapon.wallbang;
    if !requested
        || !INSTALLED.load(Ordering::Acquire)
        || h.action_cleanup_requested.load(Ordering::Acquire)
        || is_menu_open()
        || weapon.is_null()
    {
        return None;
    }
    let (api, sdk) = h.runtime.api().zip(h.runtime.sdk())?;
    if !sdk.player.is_local_with(api, player)
        || sdk.player.is_dead(api, player)
        || sdk
            .player
            .equipped_weapon(api, player)
            .or_else(|| sdk.player.current_weapon(player))
            != Some(weapon)
    {
        return None;
    }
    sdk.weapon.begin_wallbang(api, weapon)
}
