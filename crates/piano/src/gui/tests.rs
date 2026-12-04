use super::*;
use crate::params::SharedParams;

#[test]
fn layout_has_one_control_per_parameter_in_spec_order() {
    let params = SharedParams::default();
    let cells = params.store.cells();
    let sections = control_sections(cells, &GROUPS).collect::<Vec<_>>();
    assert_eq!(
        sections.iter().map(|(name, _)| *name).collect::<Vec<_>>(),
        ["Tuning", "Hammer", "Strings", "Output"]
    );

    assert_eq!(
        control_sections(cells, &EDIT_GROUPS)
            .map(|(name, _)| name)
            .collect::<Vec<_>>(),
        ["Microtuning"]
    );

    let mut ids = Vec::new();
    for (group, controls) in sections
        .into_iter()
        .chain(control_sections(cells, &EDIT_GROUPS))
    {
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
        control_sections(store.cells(), &GROUPS)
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
        theme: Arc::new(AtomicU8::new(Theme::System as u8)),
        state_dirty: Arc::new(AtomicBool::new(false)),
        system_theme: Arc::new(AtomicU8::new(Theme::Light as u8)),
        tab: Tab::Play,
        details_open: false,
        model_name: model.manifest().name.clone(),
        wordmark: None,
        attribution: crate::model::attribution(model),
        tunings: tunings::TuningsPanel::scan(None),
    };
    let params = Arc::clone(&editor.params);
    let ctx = Context::default();
    EditorApp::configure(&ctx);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH as f32, HEIGHT as f32));
    let mut time = 0.0;
    let mut frame = |delay, events| {
        time += delay;
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(screen),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| editor.draw(ui),
        );
        output.textures_delta.clear();
        if time == 0.01 {
            for label in ["L", "R", "+6", "OUTPUT AFTER GAIN", "Undamped"] {
                assert!(
                    output.shapes.iter().any(|clipped| {
                        matches!(&clipped.shape, egui::Shape::Text(text)
                            if text.galley.text() == label
                            && clipped.clip_rect.contains_rect(text.visual_bounding_rect()))
                    }),
                    "{label} must fit in the initial Play viewport",
                );
            }
        }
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
        rects.sort_by(|a, b| {
            a.left()
                .total_cmp(&b.left())
                .then(a.top().total_cmp(&b.top()))
        });
        rects
    };

    frame(0.0, vec![]);
    frame(0.01, vec![]);
    let fields = rects_with_width(VALUE_WIDTH);
    let sliders = rects_with_width(SLIDER_WIDTH);
    assert_eq!(fields.len(), sliders.len());
    assert_eq!(fields.len(), 6); // All continuous controls fit in the Play viewport.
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

#[test]
fn palette_text_meets_wcag_contrast_on_editor_surfaces() {
    fn luminance(color: egui::Color32) -> f64 {
        let linear = |channel| {
            let channel = f64::from(channel) / 255.0;
            if channel <= 0.04045 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(color.r()) + 0.7152 * linear(color.g()) + 0.0722 * linear(color.b())
    }
    for palette in [Palette::LIGHT, Palette::DARK] {
        let visuals = palette.visuals();
        for surface in [
            visuals.panel_fill,
            visuals.window_fill,
            visuals.extreme_bg_color,
            visuals.faint_bg_color,
            visuals.widgets.inactive.bg_fill,
            visuals.widgets.hovered.bg_fill,
            visuals.widgets.active.bg_fill,
            visuals.widgets.open.bg_fill,
            visuals.selection.bg_fill,
        ] {
            for color in [palette.ink, palette.secondary] {
                let (a, b) = (luminance(color), luminance(surface));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(ratio >= 4.5, "{color:?} on {surface:?}: {ratio}");
            }
        }
    }
}

#[test]
fn repaint_is_fast_for_meters_keys_or_pointer_and_slow_at_rest() {
    use instruments_dsp::{Event, Processor};

    let model = crate::model::model().unwrap();
    let view = EngineView::new(model);
    let mut engine = instruments_dsp::PianoEngine::new(model).unwrap();
    let idle = view.keys();
    let fast = Duration::from_millis(33);
    assert_eq!(
        repaint_interval([false; 2], &idle, false),
        Duration::from_millis(250)
    );
    assert_eq!(repaint_interval([true, false], &idle, false), fast);
    assert_eq!(repaint_interval([false, true], &idle, false), fast);
    assert_eq!(repaint_interval([false; 2], &idle, true), fast);

    engine.event(Event::NoteOn {
        key: 84,
        velocity: 0.7,
    });
    view.publish_keys(&engine);
    let mut notes = view.keys();
    let sounding = notes.sounding;
    notes.sounding = Default::default();
    assert_eq!(repaint_interval([false; 2], &notes, false), fast);
    notes.held = Default::default();
    notes.sounding = sounding;
    assert_eq!(repaint_interval([false; 2], &notes, false), fast);
}

#[test]
fn pedal_slots_follow_the_view_and_identify_unsupported_pedals() {
    use instruments_dsp::{Event, Processor};

    let model = crate::model::model().unwrap();
    let view = EngineView::new(model);
    let mut engine = instruments_dsp::PianoEngine::new(model).unwrap();
    for (down, sustain) in [(false, keyboard::Pedal::Up), (true, keyboard::Pedal::Down)] {
        engine.event(Event::Sustain(down));
        view.publish_keys(&engine);
        assert_eq!(
            keyboard::pedal_slots(&view.keys()),
            [
                ("Sustain", sustain),
                ("Sostenuto", keyboard::Pedal::Unsupported),
                ("Soft", keyboard::Pedal::Unsupported),
            ]
        );
    }
}

/// T-049: the Edit tab shows the MTS-ESP switch and status and the Scala choosers, and a
/// followed master greys the Play tab's tuning controls.
#[test]
fn edit_tab_shows_microtuning_and_a_master_greys_the_tuning_controls() {
    use egui::{Context, Pos2, RawInput, Rect, vec2};

    let model = crate::model::model().unwrap();
    let params = Arc::new(SharedParams::default());
    let mut editor = EditorApp {
        host: Arc::new(Mutex::new(None)),
        params: Arc::clone(&params),
        view: Arc::new(EngineView::new(model)),
        meters: Default::default(),
        theme: Arc::new(AtomicU8::new(Theme::System as u8)),
        state_dirty: Arc::new(AtomicBool::new(false)),
        system_theme: Arc::new(AtomicU8::new(Theme::Light as u8)),
        tab: Tab::Edit,
        details_open: false,
        model_name: model.manifest().name.clone(),
        wordmark: None,
        attribution: crate::model::attribution(model),
        tunings: tunings::TuningsPanel::scan(None),
    };
    let ctx = Context::default();
    EditorApp::configure(&ctx);
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(WIDTH as f32, HEIGHT as f32));
    let texts = |editor: &mut EditorApp| {
        let mut output = ctx.run_ui(
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| editor.draw(ui),
        );
        output.textures_delta.clear();
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Text(text) => {
                    Some((text.galley.text().to_owned(), text.fallback_color))
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let shown = texts(&mut editor);
    for label in [
        "MICROTUNING",
        "MTS-ESP",
        "On",
        "MTS-ESP: no master",
        "Scala scale",
        "None",
        "Scala mapping",
        "Default",
        "Rescan",
        "No user data directory for Scala files",
    ] {
        assert!(
            shown.iter().any(|(text, _)| text == label),
            "{label:?} missing from {shown:?}"
        );
    }

    // A followed master: Play shows Temperament greyed (its colour changes), Gain not.
    editor.tab = Tab::Play;
    let colour = |shown: &[(String, egui::Color32)], label: &str| {
        shown.iter().find(|(text, _)| text == label).unwrap().1
    };
    let before = texts(&mut editor);
    #[derive(Debug)]
    struct Connected;
    impl instruments_dsp::piano::ExternalTuning for Connected {
        fn note_frequencies(&self, _: &mut [f64; 128]) -> bool {
            false
        }
        fn should_filter_note(&self, _: u8) -> bool {
            false
        }
        fn has_master(&self) -> bool {
            true
        }
        fn scale_name(&self) -> Option<String> {
            Some("Test".into())
        }
    }
    params.recompute.set_external(Arc::new(Connected));
    let after = texts(&mut editor);
    assert_ne!(
        colour(&before, "Temperament"),
        colour(&after, "Temperament")
    );
    assert_eq!(colour(&before, "Gain"), colour(&after, "Gain"));
    editor.tab = Tab::Edit;
    assert!(
        texts(&mut editor)
            .iter()
            .any(|(text, _)| text == "MTS-ESP: following the master — Test")
    );
}
