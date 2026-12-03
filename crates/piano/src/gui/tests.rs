use super::*;
use crate::params::SharedParams;

#[test]
fn layout_has_one_control_per_parameter_in_spec_order() {
    let params = SharedParams::default();
    let cells = params.store.cells();
    let sections = control_sections(cells).collect::<Vec<_>>();
    assert_eq!(
        sections.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        ["Tuning", "Hammer", "Strings", "Output"]
    );

    let mut ids = Vec::new();
    for (group, controls) in sections {
        for control in controls {
            assert_eq!(control.desc().group, group);
            ids.push(control.desc().id);
        }
    }
    ids.sort_unstable();
    let mut expected = cells
        .iter()
        .map(|param| param.desc().id)
        .collect::<Vec<_>>();
    expected.sort_unstable();
    assert_eq!(ids, expected);
}

#[test]
fn layout_orders_all_six_groups_even_if_table_order_is_reversed() {
    use instruments_params::{ParamDesc, ParamStore, ParamTable};

    const BASE: ParamDesc = crate::params::PARAMETERS.entries()[0];
    const TABLE: ParamTable = ParamTable::new(&[
        BASE,
        ParamDesc {
            id: 21,
            group: "Resonance & noises",
            ..BASE
        },
        ParamDesc {
            id: 22,
            group: "Soundboard & mics",
            ..BASE
        },
        ParamDesc {
            id: 23,
            group: "Strings",
            ..BASE
        },
        ParamDesc {
            id: 24,
            group: "Hammer",
            ..BASE
        },
        ParamDesc {
            id: 25,
            group: "Tuning",
            ..BASE
        },
        ParamDesc {
            id: 26,
            group: "Tuning",
            ..BASE
        },
    ]);
    let store = ParamStore::new(TABLE);
    assert_eq!(
        control_sections(store.cells())
            .map(|(group, controls)| (group, controls.count()))
            .collect::<Vec<_>>(),
        [
            ("Tuning", 2),
            ("Hammer", 1),
            ("Strings", 1),
            ("Soundboard & mics", 1),
            ("Resonance & noises", 1),
            ("Output", 1),
        ]
    );
}

#[test]
fn editor_accepts_typed_values_and_resets_the_clicked_parameter() {
    use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, vec2};
    use instruments_params::GuiEvent;

    let model = crate::model::model().unwrap();
    let mut editor = EditorApp {
        host: Arc::new(Mutex::new(None)),
        params: Arc::new(SharedParams::default()),
        view: Arc::new(EngineView::new(model)),
        meters: Default::default(),
        attribution: crate::model::attribution(model),
    };
    let params = Arc::clone(&editor.params);
    let ctx = Context::default();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH as f32, HEIGHT as f32));
    let mut time = 0.0;
    let mut frame = |delay, events| {
        time += delay;
        ctx.run_ui(
            RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| editor.draw(ui),
        )
        .textures_delta
        .clear();
    };
    let button = |pos, pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let rects_with_width = |width: f32| {
        let mut rects = ctx.interactive_rects_last_pass();
        rects.retain(|rect| (rect.width() - width).abs() < 0.5);
        rects.sort_by(|a, b| a.top().total_cmp(&b.top()));
        rects
    };

    frame(0.0, vec![]);
    let fields = rects_with_width(80.0);
    let sliders = rects_with_width(210.0);
    assert_eq!(fields.len(), sliders.len());
    assert!(fields.len() >= 2); // A4 and Stretch are visible in the tuning group
    assert!(
        fields
            .iter()
            .chain(&sliders)
            .all(|rect| screen.contains_rect(*rect))
    );

    let a4_index = crate::params::PARAMETERS.index(3).unwrap();
    let a4 = params.store.cell(a4_index).unwrap();
    let tuning_field = fields[0].center();
    frame(
        0.40,
        vec![
            Event::PointerMoved(tuning_field),
            button(tuning_field, true),
        ],
    );
    frame(0.04, vec![button(tuning_field, false)]);
    frame(0.04, vec![Event::Text("452.25 Hz".into())]);
    frame(
        0.04,
        vec![Event::Key {
            key: Key::Enter,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }],
    );

    assert_eq!(a4.value(), 452.25);
    let mut edits = Vec::new();
    params.store.emit_gui_changes(
        |index, event| {
            assert_eq!(index, a4_index);
            edits.push(event);
            true
        },
        |_, _| {},
    );
    assert_eq!(
        edits,
        [GuiEvent::Begin, GuiEvent::Value(452.25), GuiEvent::End]
    );

    let tuning_rail = sliders[0].left_center() + vec2(20.0, 0.0);
    frame(
        0.40,
        vec![Event::PointerMoved(tuning_rail), button(tuning_rail, true)],
    );
    frame(0.04, vec![button(tuning_rail, false)]);
    assert_ne!(a4.value(), a4.desc().default);
    frame(0.04, vec![button(tuning_rail, true)]);
    frame(0.04, vec![button(tuning_rail, false)]);
    assert_eq!(a4.value(), a4.desc().default);
    for other in params
        .store
        .cells()
        .iter()
        .filter(|cell| cell.desc().id != a4.desc().id)
    {
        assert_eq!(other.value(), other.desc().default);
        assert!(!other.needs_gui_flush());
    }
}
