use hudhook::imgui::{Condition, Ui, WindowFlags};

use crate::core::constants::{PROJECT_NAME, WATERMARK_POS};

pub fn render(ui: &Ui) {
    ui.window("##watermark")
        .position(WATERMARK_POS, Condition::Always)
        .flags(
            WindowFlags::NO_DECORATION
                | WindowFlags::ALWAYS_AUTO_RESIZE
                | WindowFlags::NO_FOCUS_ON_APPEARING
                | WindowFlags::NO_NAV
                | WindowFlags::NO_INPUTS,
        )
        .build(|| {
            ui.text(PROJECT_NAME);
        });
}
