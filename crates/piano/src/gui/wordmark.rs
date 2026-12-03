use egui::{Color32, FontData, FontDefinitions, FontFamily, FontId, Pos2, Sense, Ui, vec2};

const SERIF: &str = "MathStruct Wordmark Serif";
const CLEF: &str = "MathStruct Wordmark Clef";
const EM: f32 = 24.0;
const CLEF_SCALE: f32 = 0.58;
const CLEF_LIFT: f32 = 4.0;
const CLEF_LEFT_SPACE: f32 = 3.5;
const CLEF_PULL: f32 = 0.08 * EM;
const CLEF_RIGHT_GAP: f32 = 2.5;
const PIANO_GAP: f32 = 8.0;
const PIANO_SIZE: f32 = 12.0;
const BASELINE: f32 = 24.0;
const HEIGHT: f32 = 34.0;

pub(super) fn install_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    for (name, bytes) in [
        (
            SERIF,
            include_bytes!("../../assets/fonts/WordmarkSerif.ttf").as_slice(),
        ),
        (
            CLEF,
            include_bytes!("../../assets/fonts/WordmarkClef.otf").as_slice(),
        ),
    ] {
        fonts
            .font_data
            .insert(name.into(), FontData::from_static(bytes).into());
        fonts
            .families
            .insert(FontFamily::Name(name.into()), vec![name.into()]);
    }
    ctx.set_fonts(fonts);
}

pub(super) fn show(ui: &mut Ui, ink: Color32) {
    let layout = |text: &str, size, family: &str| {
        ui.painter().layout_no_wrap(
            text.into(),
            FontId::new(size, FontFamily::Name(family.into())),
            ink,
        )
    };
    let math = layout("math", EM, SERIF);
    let clef = layout("𝄞", EM * CLEF_SCALE, CLEF);
    let truct = layout("truct", EM, SERIF);
    let piano = layout("Piano", PIANO_SIZE, SERIF);
    let clef_x = math.size().x + CLEF_LEFT_SPACE - CLEF_PULL;
    let truct_x = clef_x + clef.size().x + CLEF_RIGHT_GAP;
    let piano_x = truct_x + truct.size().x + PIANO_GAP;
    let (response, painter) =
        ui.allocate_painter(vec2(piano_x + piano.size().x, HEIGHT), Sense::hover());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Label, true, "MathStruct Piano"));
    let origin = response.rect.min;
    for (x, lift, galley) in [
        (0.0, 0.0, math),
        (clef_x, CLEF_LIFT, clef),
        (truct_x, 0.0, truct),
        (piano_x, 0.0, piano),
    ] {
        let row = &galley.rows[0];
        let baseline = row.pos.y + row.glyphs[0].pos.y;
        let pos = Pos2::new(origin.x + x, origin.y + BASELINE - baseline - lift);
        painter.galley(pos, galley, ink);
    }
}
