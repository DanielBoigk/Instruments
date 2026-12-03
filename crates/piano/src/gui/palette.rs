use egui::{Color32, Stroke, Visuals};

#[derive(Clone, Copy)]
pub(super) struct Palette {
    pub surface: Color32,
    pub ink: Color32,
    pub secondary: Color32,
    pub rule: Color32,
    pub clip: Color32,
    pub dark: bool,
}

impl Palette {
    pub const LIGHT: Self = Self {
        surface: Color32::from_rgb(0xf8, 0xf8, 0xf6),
        ink: Color32::from_gray(0x17),
        secondary: Color32::from_gray(0x57),
        rule: Color32::from_rgb(0xd6, 0xd6, 0xd2),
        clip: Color32::from_rgb(0xa2, 0x24, 0x21),
        dark: false,
    };

    pub const DARK: Self = Self {
        surface: Color32::from_gray(0x17),
        ink: Color32::from_rgb(0xf2, 0xf2, 0xef),
        secondary: Color32::from_rgb(0xb7, 0xb7, 0xb1),
        rule: Color32::from_rgb(0x39, 0x39, 0x38),
        clip: Color32::from_rgb(0xff, 0x8c, 0x83),
        dark: true,
    };

    pub fn visuals(self) -> Visuals {
        let rule = Stroke::new(1.0, self.rule);
        let mut visuals = if self.dark {
            Visuals::dark()
        } else {
            Visuals::light()
        };
        visuals.override_text_color = Some(self.ink);
        visuals.weak_text_color = Some(self.secondary);
        visuals.panel_fill = self.surface;
        visuals.window_fill = self.surface;
        visuals.window_stroke = rule;
        visuals.extreme_bg_color = self.surface;
        visuals.text_edit_bg_color = Some(self.surface);
        visuals.faint_bg_color = self.rule;
        visuals.code_bg_color = self.rule;
        visuals.hyperlink_color = self.ink;
        visuals.warn_fg_color = self.secondary;
        visuals.error_fg_color = self.ink;
        visuals.selection.bg_fill = self.rule;
        visuals.selection.stroke = Stroke::new(1.0, self.ink);
        visuals.ime_composition.active_underline_stroke = Stroke::new(2.0, self.ink);
        visuals.ime_composition.inactive_underline_stroke = Stroke::new(1.0, self.secondary);
        visuals.text_cursor.stroke = Stroke::new(2.0, self.ink);
        visuals.slider_trailing_fill = true;

        let control_fill = self.surface.lerp_to_gamma(self.rule, 0.5);
        for (widget, fill, border) in [
            (&mut visuals.widgets.noninteractive, self.surface, rule),
            (&mut visuals.widgets.inactive, control_fill, rule),
            (
                &mut visuals.widgets.hovered,
                self.rule,
                Stroke::new(1.0, self.secondary),
            ),
            (
                &mut visuals.widgets.active,
                self.rule,
                Stroke::new(2.0, self.ink),
            ),
            (
                &mut visuals.widgets.open,
                self.rule,
                Stroke::new(1.0, self.ink),
            ),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = border;
            widget.fg_stroke = Stroke::new(1.0, self.ink);
            widget.corner_radius = 3.into();
            widget.expansion = 0.0;
        }
        visuals
    }
}
