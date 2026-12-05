use crate::core::config::Config;
use hudhook::imgui::Ui;

pub(super) fn render_weapon_tab(ui: &Ui, cfg: &mut Config) {
    ui.spacing();
    ui.checkbox("Double Tap", &mut cfg.weapon.double_tap);
    ui.checkbox("Wallbang", &mut cfg.weapon.wallbang);
    ui.checkbox("No Spread", &mut cfg.weapon.no_spread);
    ui.checkbox("No Recoil", &mut cfg.weapon.no_recoil);
    ui.checkbox("X-Ray Scopes", &mut cfg.weapon.xray_scopes);
    ui.checkbox("Better Scope", &mut cfg.weapon.better_scope);
    ui.checkbox("Instant Charge", &mut cfg.weapon.instant_charge);
    ui.checkbox("Infinite Ammo", &mut cfg.weapon.infinite_ammo);
    ui.checkbox("Criticals", &mut cfg.weapon.criticals);
    ui.checkbox("Anti-Barrier", &mut cfg.weapon.anti_barrier);

    ui.separator();
    ui.text("Hit Debuffs");
    ui.checkbox("Poison", &mut cfg.weapon.debuffs.poison);
    ui.same_line_with_pos(145.0);
    ui.checkbox("Slowdown", &mut cfg.weapon.debuffs.slowdown);
    ui.same_line_with_pos(285.0);
    ui.checkbox("Charm", &mut cfg.weapon.debuffs.charm);

    ui.checkbox("Curse", &mut cfg.weapon.debuffs.curse);
    ui.same_line_with_pos(145.0);
    ui.checkbox("Stun", &mut cfg.weapon.debuffs.stun);
    ui.same_line_with_pos(285.0);
    ui.checkbox("Lightning", &mut cfg.weapon.debuffs.lightning);
}
