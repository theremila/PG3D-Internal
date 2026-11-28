use hudhook::imgui::{DrawListMut, Ui};

use crate::core::constants::colors;

pub struct DrawUtil<'ui> {
    dl: DrawListMut<'ui>,
}

impl<'ui> DrawUtil<'ui> {
    pub fn background(ui: &'ui Ui) -> Self {
        Self {
            dl: ui.get_background_draw_list(),
        }
    }

    pub fn line(&self, a: [f32; 2], b: [f32; 2], color: [f32; 4], thickness: f32) {
        self.dl.add_line(a, b, color).thickness(thickness).build();
    }

    pub fn tracer(&self, screen: [f32; 2], target: [f32; 2], color: [f32; 4], thickness: f32) {
        self.line([screen[0] * 0.5, screen[1]], target, color, thickness);
    }

    pub fn rect(&self, min: [f32; 2], max: [f32; 2], color: [f32; 4], thickness: f32) {
        self.dl
            .add_rect(min, max, color)
            .thickness(thickness)
            .build();
    }

    pub fn circle(&self, center: [f32; 2], radius: f32, color: [f32; 4], thickness: f32) {
        self.dl
            .add_circle(center, radius, color)
            .thickness(thickness)
            .num_segments(64)
            .build();
    }

    pub fn circle_filled(&self, center: [f32; 2], radius: f32, color: [f32; 4]) {
        self.dl
            .add_circle(center, radius, color)
            .filled(true)
            .num_segments(16)
            .build();
    }

    pub fn health_bar(&self, box_min: [f32; 2], height: f32, frac: f32) {
        let frac = frac.clamp(0.0, 1.0);
        let x0 = box_min[0] - 5.0;
        let x1 = box_min[0] - 2.5;
        let y0 = box_min[1];
        let y1 = box_min[1] + height;

        self.dl
            .add_rect([x0, y0], [x1, y1], colors::HEALTH_BG)
            .filled(true)
            .build();

        let fill_top = y1 - height * frac;
        self.dl
            .add_rect([x0, fill_top], [x1, y1], colors::HEALTH_FG)
            .filled(true)
            .build();
    }

    pub fn text_outlined(&self, pos: [f32; 2], color: [f32; 4], text: &str) {
        self.dl
            .add_text([pos[0] + 1.0, pos[1] + 1.0], colors::SHADOW, text);
        self.dl.add_text(pos, color, text);
    }
}
