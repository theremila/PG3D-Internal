use super::automation::render_automation;
use crate::core::config::{self, Config};
use hudhook::imgui::Ui;

pub(super) fn render_misc_tab(ui: &Ui, cfg: &mut Config) -> bool {
    ui.spacing();
    ui.checkbox("Watermark", &mut cfg.misc.watermark);
    ui.checkbox(
        "No Scope Sensitivity Reduction",
        &mut cfg.misc.no_scope_sensitivity_reduction,
    );
    ui.separator();
    render_automation(ui, &mut cfg.misc.automation);
    ui.separator();
    if ui.button("Save Settings") {
        config::save(cfg);
    }
    ui.same_line();
    if ui.button("Load Settings") {
        config::reload_into(cfg);
    }
    ui.spacing();
    ui.button("Unload")
}
