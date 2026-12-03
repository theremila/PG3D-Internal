use super::*;
use crate::{
    core::damage::WallPenetration,
    game::{
        entities::ItemKind,
        world::{self, Kind, Observation},
    },
    sdk::unity::{ShotQuery, TraceOptions},
};
pub(super) fn detours()
-> [unsafe extern "C" fn(Object, *const c_void); crate::sdk::world::CLASS_COUNT] {
    [
        pet,
        tower,
        bonus,
        pickup,
        turret,
        classic_bonus,
        weapon_bonus,
        fort_mob,
        zombie,
        campaign_bot,
    ]
}
macro_rules! detour {
    ($name:ident, $index:expr) => {
        unsafe extern "C" fn $name(this: Object, method: *const c_void) {
            let _guard = CallGuard::enter();
            let Some(h) = HOOKS.get() else {
                return;
            };
            if INSTALLED.load(Ordering::Acquire) {
                observe(h, this, $index);
            }
            if let Some(original) = h.world_originals[$index] {
                unsafe { original(this, method) };
            }
        }
    };
}
detour!(pet, 0);
detour!(tower, 1);
detour!(bonus, 2);
detour!(pickup, 3);
detour!(turret, 4);
detour!(classic_bonus, 5);
detour!(weapon_bonus, 6);
detour!(fort_mob, 7);
detour!(zombie, 8);
detour!(campaign_bot, 9);
fn observe(h: &HookState, object: Object, index: usize) {
    let (Some(api), Some(sdk)) = (h.runtime.api(), h.runtime.sdk()) else {
        return;
    };
    let Some(class) = sdk.world.classes[index] else {
        return;
    };
    let kind = match index {
        0 => Kind::Pet,
        1 | 4 => Kind::Tower,
        2 => match class.bonus_kind(object) {
            Some(0 | 3) => Kind::Item(ItemKind::Health),
            Some(1 | 4) => Kind::Item(ItemKind::Armor),
            Some(2) => Kind::Item(ItemKind::Ammo),
            _ => return,
        },
        3 | 6 => Kind::Item(ItemKind::Weapon),
        7..=9 => Kind::Mob,
        5 => {
            use crate::sdk::world::bonus::{BonusKind, classic_kind};
            let kind = match class.bonus_kind(object).and_then(classic_kind) {
                Some(BonusKind::Health) => ItemKind::Health,
                Some(BonusKind::Armor) => ItemKind::Armor,
                Some(BonusKind::Ammo) => ItemKind::Ammo,
                Some(BonusKind::Weapon) => ItemKind::Weapon,
                None => {
                    world::remove(object as usize);
                    return;
                }
            };
            Kind::Item(kind)
        }
        _ => return,
    };
    let (origin, category, damage) = {
        let snapshot = snapshot_lock().read();
        (
            snapshot.shot_origin,
            snapshot.weapon_category,
            snapshot.weapon_damage,
        )
    };
    let (enabled, need_name, need_health, aim) = {
        let cfg = config::global().read();
        let aim = cfg.aim.resolve(category);
        let group = kind.group(&cfg);
        let targeted = kind
            .target()
            .is_some_and(|target| aim.active && aim.profile.targets.allows(target));
        (
            group.enabled || targeted,
            group.enabled && group.show_name,
            (group.enabled && group.show_health) || (targeted && aim.profile.uses_min_damage()),
            aim,
        )
    };
    if !enabled {
        return;
    }
    if !class.active(api, object, kind.target().is_some()) {
        world::remove(object as usize);
        return;
    }
    let Some(go) = sdk.unity.component_game_object(api, object) else {
        return;
    };
    if sdk.unity.game_object_active_in_hierarchy(api, go) != Some(true) {
        world::remove(object as usize);
        return;
    }
    let Some(position) = sdk.unity.component_position(api, object) else {
        return;
    };
    let point = class
        .collider(api, object)
        .and_then(|body| sdk.unity.collider_bounds_center(api, body))
        .unwrap_or_else(|| position.add_y(if kind.target().is_some() { 0.65 } else { 0.0 }));
    let frame = sdk.unity.frame_count(api).unwrap_or(-10);
    let local = if frame
        .checked_sub(h.local_player_frame.load(Ordering::Relaxed))
        .is_some_and(|age| (0..=2).contains(&age))
    {
        h.local_player.load(Ordering::Relaxed) as Object
    } else {
        ptr::null_mut()
    };
    let path = if kind.target().is_some() && aim.active {
        sdk.unity.shot_path(
            api,
            ShotQuery {
                from: origin,
                to: point,
                mask: sdk.player.bullet_raycast_mask(api),
                local_root: (!local.is_null())
                    .then(|| sdk.unity.component_transform(api, local))
                    .flatten(),
                target_root: sdk.unity.component_transform(api, object),
                opts: TraceOptions {
                    allow_wallbang: aim.profile.allows_wallbang()
                        && damage.penetration != WallPenetration::None,
                    ignores_barriers: damage.ignores_barriers,
                    ignores_charge_shields: damage.ignores_charge_shields,
                },
            },
        )
    } else {
        None
    };
    let (health, max_health, health_known) = if need_health {
        class.health(api, object)
    } else {
        (0.0, 0.0, false)
    };
    let now = Instant::now();
    let name = (need_name && world::wants_name(object as usize, now))
        .then(|| class.name(api, object))
        .flatten();
    world::observe(
        Observation {
            id: object as usize,
            kind,
            position,
            point,
            enemy: class.enemy(api, object, local),
            health,
            max_health,
            health_known,
            path,
            name,
        },
        now,
    );
}
