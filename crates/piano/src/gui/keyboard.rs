use egui::{Align2, FontId, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, vec2};
use instruments_model_format::piano::KEYS;

use crate::view::KeySnapshot;

use super::Palette;

const WHITE_KEYS: f32 = 52.0;
const KEY_HEIGHT: f32 = 66.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Pedal {
    Up,
    Down,
    Unsupported,
}

pub(super) fn pedal_slots(keys: &KeySnapshot) -> [(&'static str, Pedal); 3] {
    [
        ("Sustain", if keys.pedal { Pedal::Down } else { Pedal::Up }),
        ("Sostenuto", Pedal::Unsupported),
        ("Soft", Pedal::Unsupported),
    ]
}

fn show_pedals(ui: &mut Ui, keys: &KeySnapshot, palette: Palette) {
    ui.horizontal(|ui| {
        for (name, state) in pedal_slots(keys) {
            let text = match state {
                Pedal::Up => "Up",
                Pedal::Down => "Down",
                Pedal::Unsupported => "unsupported",
            };
            let (response, painter) = ui.allocate_painter(vec2(12.0, 14.0), Sense::hover());
            let mark = Rect::from_center_size(response.rect.center(), vec2(12.0, 11.0));
            let stroke = Stroke::new(1.0, palette.ink);
            match state {
                Pedal::Down => {
                    painter.rect_filled(mark, 0, palette.ink);
                }
                Pedal::Up => {
                    painter.rect_stroke(mark, 0, stroke, StrokeKind::Inside);
                }
                Pedal::Unsupported => {
                    painter.extend(Shape::dashed_line(
                        &[
                            mark.left_top(),
                            mark.right_top(),
                            mark.right_bottom(),
                            mark.left_bottom(),
                            mark.left_top(),
                        ],
                        stroke,
                        2.0,
                        2.0,
                    ));
                }
            }
            ui.label(name);
            ui.label(egui::RichText::new(text).color(palette.secondary));
            ui.add_space(12.0);
        }
    });
}

fn show_legend(ui: &mut Ui, palette: Palette) {
    ui.horizontal(|ui| {
        let color = palette.secondary;
        let (icon, painter) = ui.allocate_painter(vec2(9.0, 12.0), Sense::hover());
        painter.rect_filled(
            Rect::from_center_size(icon.rect.center(), vec2(7.0, 7.0)),
            1,
            color,
        );
        ui.label(egui::RichText::new("Held").size(12.0).color(color));
        ui.add_space(6.0);

        let (icon, painter) = ui.allocate_painter(vec2(9.0, 12.0), Sense::hover());
        painter.circle_filled(icon.rect.center(), 2.5, color);
        ui.label(egui::RichText::new("Sounding").size(12.0).color(color));
        ui.add_space(6.0);

        let (icon, painter) = ui.allocate_painter(vec2(9.0, 12.0), Sense::hover());
        painter.rect_filled(
            Rect::from_center_size(icon.rect.center(), vec2(9.0, 2.0)),
            0,
            color,
        );
        ui.label(egui::RichText::new("Undamped").size(12.0).color(color));
    });
}

pub(super) fn show(ui: &mut Ui, keys: &KeySnapshot, palette: Palette) {
    show_pedals(ui, keys, palette);
    let (response, painter) =
        ui.allocate_painter(vec2(ui.available_width(), KEY_HEIGHT), Sense::hover());
    let board = response.rect;
    let white_width = board.width() / WHITE_KEYS;
    let white = Palette::LIGHT.raised;
    let black_ink = Palette::LIGHT.ink;
    // Black keys overlap their two neighbours.
    for draw_black in [false, true] {
        let mut whites = 0;
        for index in 0..KEYS {
            let black = matches!((21 + index) % 12, 1 | 3 | 6 | 8 | 10);
            let x = board.left() + whites as f32 * white_width;
            if black == draw_black {
                let (left, width, height) = if black {
                    (
                        x - 0.31 * white_width,
                        0.62 * white_width,
                        KEY_HEIGHT * 0.61,
                    )
                } else {
                    (x, white_width - 1.0, KEY_HEIGHT)
                };
                let rect = Rect::from_min_size(Pos2::new(left, board.top()), vec2(width, height));
                let held = keys.held.contains(index);
                let mark_ink = if black {
                    painter.rect_filled(rect, 1, black_ink);
                    if held {
                        painter.rect_filled(rect.shrink(1.25), 0, white);
                        black_ink
                    } else {
                        white
                    }
                } else {
                    let fill = if held { palette.secondary } else { white };
                    painter.rect_filled(rect, 1, fill);
                    painter.rect_stroke(
                        rect,
                        1,
                        Stroke::new(1.0, Palette::LIGHT.strong),
                        StrokeKind::Inside,
                    );
                    if held && !palette.dark {
                        white
                    } else {
                        black_ink
                    }
                };
                if keys.undamped.contains(index) {
                    let center = rect.center_bottom() - vec2(0.0, 3.5);
                    painter.rect_filled(
                        Rect::from_center_size(center, vec2(width - 4.0, 1.5)),
                        0,
                        mark_ink,
                    );
                }
                if keys.sounding.contains(index) {
                    let center = rect.center_bottom() - vec2(0.0, 10.0);
                    painter.circle_filled(center, 2.1, mark_ink);
                }
            }
            whites += usize::from(!black);
        }
    }
    let (response, labels) = ui.allocate_painter(vec2(board.width(), 12.0), Sense::hover());
    for (white_index, label) in [(0, "A0"), (9, "C2"), (23, "C4"), (37, "C6"), (51, "C8")] {
        labels.text(
            Pos2::new(
                board.left() + (white_index as f32 + 0.5) * white_width,
                response.rect.center().y,
            ),
            Align2::CENTER_CENTER,
            label,
            FontId::monospace(10.0),
            palette.secondary,
        );
    }
    show_legend(ui, palette);
}
