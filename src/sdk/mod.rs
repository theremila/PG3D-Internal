pub mod camera;
pub mod player;
pub mod unity;
pub mod weapon;
pub mod weapon_visual;

use crate::il2cpp::Il2CppApi;

use camera::CameraSdk;
use player::PlayerSdk;
use unity::UnitySdk;
use weapon::WeaponSdk;

pub struct Pg3dSdk {
    pub unity: UnitySdk,
    pub camera: CameraSdk,
    pub player: PlayerSdk,
    pub weapon: WeaponSdk,
    pub weapon_visual: Option<weapon_visual::WeaponVisualSdk>,
}

impl Pg3dSdk {
    pub fn resolve(api: &Il2CppApi) -> Option<Self> {
        let domain = api.domain_get();
        if domain.is_null() {
            return None;
        }
        api.thread_attach(domain);

        let core_image = api.find_image(domain, "UnityEngine.CoreModule")?;
        let game_image = api.find_image(domain, "Assembly-CSharp")?;

        let unity = UnitySdk::resolve(api, domain, core_image)?;
        let camera = CameraSdk::resolve(api, core_image)?;
        let player = PlayerSdk::resolve(api, game_image)?;
        let weapon = WeaponSdk::resolve(api, game_image)?;

        Some(Self {
            weapon_visual: weapon_visual::WeaponVisualSdk::resolve(api, core_image),
            unity,
            camera,
            player,
            weapon,
        })
    }
}
