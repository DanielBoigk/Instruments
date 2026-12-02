use std::time::{Duration, Instant};

use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Stroke, Ui, vec2};

use super::{ACCENT, DIM, GOLD};

const MIN_DB: f32 = -60.0;
const MAX_DB: f32 = 6.0;
const HOLD: Duration = Duration::from_millis(1500);
const FALL_DB_PER_SEC: f32 = 20.0;
const CLIP: Color32 = Color32::from_rgb(245, 113, 100);

pub(super) struct Meter {
    level_db: f32,
    held_db: f32,
    hold_until: Option<Instant>,
    last_frame: Option<Instant>,
    clipped: bool,
}

impl Default for Meter {
    fn default() -> Self {
        Self {
            level_db: MIN_DB,
            held_db: MIN_DB,
            hold_until: None,
            last_frame: None,
            clipped: false,
        }
    }
}

impl Meter {
    pub(super) fn update(&mut self, peak: f32, now: Instant) {
        self.level_db = (20.0 * peak.log10()).clamp(MIN_DB, MAX_DB);
        self.clipped |= peak > 1.0;
        if let (Some(last), Some(hold_until)) = (self.last_frame, self.hold_until) {
            let falling_for = now.saturating_duration_since(last.max(hold_until));
            self.held_db = (self.held_db - FALL_DB_PER_SEC * falling_for.as_secs_f32()).max(MIN_DB);
        }
        if self.level_db >= self.held_db {
            self.held_db = self.level_db;
            self.hold_until = Some(now + HOLD);
        }
        self.last_frame = Some(now);
    }

    fn reset_clip(&mut self) {
        self.clipped = false;
    }

    pub(super) fn show(&mut self, ui: &mut Ui, channel: &str, width: f32) {
        let (response, painter) = ui.allocate_painter(vec2(width, 31.0), Sense::click());
        let rect = response.rect;
        let bar = Rect::from_min_max(
            rect.left_top() + vec2(19.0, 7.0),
            rect.right_top() + vec2(-26.0, 20.0),
        );
        let x_at = |db| egui::remap(db, MIN_DB..=MAX_DB, bar.x_range());

        painter.text(
            rect.left_top() + vec2(0.0, 13.5),
            Align2::LEFT_CENTER,
            channel,
            FontId::monospace(12.0),
            DIM,
        );
        painter.rect_filled(bar, 2, Color32::from_rgb(43, 52, 55));
        if self.level_db > MIN_DB {
            let color = if self.level_db > 0.0 { CLIP } else { ACCENT };
            painter.rect_filled(
                Rect::from_min_max(bar.min, Pos2::new(x_at(self.level_db), bar.bottom())),
                2,
                color,
            );
        }
        painter.vline(x_at(0.0), bar.y_range(), Stroke::new(1.0, DIM));
        if self.held_db > MIN_DB {
            painter.vline(x_at(self.held_db), bar.y_range(), Stroke::new(2.0, GOLD));
        }
        for (db, label) in [(MIN_DB, "−60"), (-30.0, "−30"), (0.0, "0"), (MAX_DB, "+6")] {
            painter.text(
                Pos2::new(x_at(db), bar.bottom() + 2.0),
                Align2::CENTER_TOP,
                label,
                FontId::monospace(9.0),
                DIM,
            );
        }
        let clip_color = if self.clipped { CLIP } else { DIM };
        painter.text(
            rect.right_top() + vec2(0.0, 13.5),
            Align2::RIGHT_CENTER,
            "CLIP",
            FontId::monospace(9.0),
            clip_color,
        );
        if response.clicked() {
            self.reset_clip();
        }
        response.on_hover_text("Click to clear the clip indicator");
    }
}

#[cfg(test)]
#[path = "meter_tests.rs"]
mod tests;
