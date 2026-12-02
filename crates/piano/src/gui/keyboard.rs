use egui::{Align2, Color32, FontId, Pos2, Rect, Sense, Ui, vec2};
use instruments_model_format::piano::KEYS;

use crate::view::KeySnapshot;

use super::{ACCENT, DIM, GOLD};

const WHITE_KEYS: f32 = 52.0;
const KEY_HEIGHT: f32 = 70.0;
/// Damper lifted: a strong blue that stands out on white, black and held keys.
const UNDAMPED: Color32 = Color32::from_rgb(64, 132, 230);

pub(super) fn show(ui: &mut Ui, keys: KeySnapshot) {
    ui.horizontal(|ui| {
        ui.strong("Keyboard");
        ui.add_space(12.0);
        ui.horizontal(|ui| {
            let (icon, painter) = ui.allocate_painter(vec2(8.0, 12.0), Sense::hover());
            painter.rect_filled(
                Rect::from_center_size(icon.rect.center(), vec2(7.0, 7.0)),
                1,
                ACCENT,
            );
            ui.label("Held");
        });
        ui.horizontal(|ui| {
            let (icon, painter) = ui.allocate_painter(vec2(8.0, 12.0), Sense::hover());
            painter.circle_filled(icon.rect.center(), 2.5, GOLD);
            ui.label("Sounding");
        });
        ui.horizontal(|ui| {
            let (icon, painter) = ui.allocate_painter(vec2(9.0, 12.0), Sense::hover());
            painter.rect_filled(
                Rect::from_center_size(icon.rect.center(), vec2(9.0, 4.0)),
                1,
                UNDAMPED,
            );
            ui.label("Undamped");
        });
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (label, color) = if keys.pedal {
                ("Sustain pedal down", ACCENT)
            } else {
                ("Sustain pedal up", DIM)
            };
            ui.colored_label(color, label);
        });
    });

    let (response, painter) =
        ui.allocate_painter(vec2(ui.available_width(), KEY_HEIGHT), Sense::hover());
    let board = response.rect;
    let white_width = board.width() / WHITE_KEYS;
    // The white keys form the base. Draw black keys in a second pass so they cover both neighbours.
    for draw_black in [false, true] {
        let mut whites = 0;
        for index in 0..KEYS {
            let black = matches!((21 + index) % 12, 1 | 3 | 6 | 8 | 10);
            let x = board.left() + whites as f32 * white_width;
            if black == draw_black {
                let (left, width, height, idle) = if black {
                    (
                        x - 0.31 * white_width,
                        0.62 * white_width,
                        KEY_HEIGHT * 0.61,
                        Color32::from_rgb(24, 31, 35),
                    )
                } else {
                    (
                        x,
                        white_width - 1.0,
                        KEY_HEIGHT,
                        Color32::from_rgb(231, 228, 213),
                    )
                };
                let rect = Rect::from_min_size(Pos2::new(left, board.top()), vec2(width, height));
                let fill = if keys.held.contains(index) {
                    ACCENT
                } else {
                    idle
                };
                painter.rect_filled(rect, 1, fill);
                if keys.undamped.contains(index) {
                    let center = rect.center_bottom() - vec2(0.0, 3.5);
                    painter.rect_filled(
                        Rect::from_center_size(center, vec2(width - 2.0, 5.0)),
                        1,
                        UNDAMPED,
                    );
                }
                if keys.sounding.contains(index) {
                    let center = rect.center_bottom() - vec2(0.0, 10.0);
                    painter.circle_filled(center, 2.5, GOLD);
                }
            }
            whites += usize::from(!black);
        }
    }
    let (_, labels) = ui.allocate_painter(vec2(board.width(), 13.0), Sense::hover());
    for (white_index, label) in [(0, "A0"), (9, "C2"), (23, "C4"), (37, "C6"), (51, "C8")] {
        labels.text(
            Pos2::new(
                board.left() + (white_index as f32 + 0.5) * white_width,
                board.bottom() + 5.0,
            ),
            Align2::CENTER_TOP,
            label,
            FontId::monospace(10.0),
            DIM,
        );
    }
}
