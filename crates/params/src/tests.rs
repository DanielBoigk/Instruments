use super::*;

const GAIN: ParamDesc = ParamDesc {
    id: 1,
    name: "Gain",
    group: "",
    unit: "dB",
    min: -60.0,
    max: 6.0,
    default: 0.0,
    scale: Scale::Linear,
    class: Class::Smoothed,
    decimals: 1,
    automatable: true,
};

const A4: ParamDesc = ParamDesc {
    id: 3,
    name: "A4",
    group: "",
    unit: "Hz",
    min: 415.0,
    max: 466.0,
    default: 440.0,
    scale: Scale::Linear,
    class: Class::Recompute,
    decimals: 2,
    automatable: true,
};

const SUSTAIN: ParamDesc = ParamDesc {
    id: 2,
    name: "Sustain",
    unit: "×",
    min: 0.25,
    max: 4.0,
    default: 1.0,
    decimals: 2,
    ..A4
};

const TABLE: ParamTable = ParamTable::new(&[GAIN, SUSTAIN, A4]);
const LEGACY: &[&[u32]] = &[&[1], &[1, 2, 3]];

// Run every T-043 scenario for both the original Gain and a recompute parameter.
macro_rules! cell_tests {
    ($module:ident, $desc:expr, $gui:expr, $loaded:expr, $automated:expr) => {
        mod $module {
            use super::*;

            const DESC: ParamDesc = $desc;
            const GUI: f32 = $gui;
            const LOADED: f32 = $loaded;
            const AUTOMATED: f32 = $automated;

            fn cell() -> ParamCell {
                ParamCell::new(&DESC)
            }

            #[test]
            fn values_are_clamped() {
                let p = cell();
                p.set_from_host(1000.0);
                assert_eq!(p.value(), DESC.max);
                assert!(p.take_host_change().0, "a host-side set must set the flag");
                assert!(!p.take_host_change().0, "the flag must be taken once");
                p.set_from_gui(-1000.0);
                assert_eq!(p.value(), DESC.min);
                let mut events = Vec::new();
                let mut push = |event| {
                    events.push(event);
                    true
                };
                assert_eq!(p.emit_gui_change(&mut push), Some(DESC.min));
                assert_eq!(p.emit_gui_change(&mut push), None);
                let event = events.iter().find_map(|event| match event {
                    GuiEvent::Value(value) => Some(*value),
                    _ => None,
                });
                assert_eq!(event.unwrap(), DESC.min);
            }

            #[test]
            fn host_automation_preserves_the_pending_gui_value() {
                let p = cell();
                p.set_from_gui(GUI);
                p.publish_from_audio(LOADED, p.host_epoch());

                let mut events = Vec::new();
                assert_eq!(
                    p.emit_gui_change(&mut |event| {
                        events.push(event);
                        true
                    }),
                    Some(GUI)
                );
                let value = events.iter().find_map(|event| match event {
                    GuiEvent::Value(value) => Some(*value),
                    _ => None,
                });
                assert_eq!(value.unwrap(), GUI);
            }

            #[test]
            fn rejected_events_resume_without_duplicates() {
                let p = cell();
                p.set_from_gui(GUI);
                let mut events = Vec::new();
                let mut emit_one = || {
                    let mut remaining = 1;
                    p.emit_gui_change(&mut |event| {
                        if remaining == 0 {
                            return false;
                        }
                        remaining -= 1;
                        events.push(event);
                        true
                    })
                };

                // Accept begin, reject value.
                assert_eq!(emit_one(), None);
                assert!(p.needs_gui_flush());
                p.publish_from_audio(LOADED, p.host_epoch());

                // Accept the original value, reject end.
                assert_eq!(emit_one(), Some(GUI));
                assert!(p.needs_gui_flush());

                assert_eq!(emit_one(), None);
                assert!(!p.needs_gui_flush());
                assert_eq!(
                    events,
                    [GuiEvent::Begin, GuiEvent::Value(GUI), GuiEvent::End]
                );
            }

            #[test]
            fn state_load_discards_the_pending_gui_value() {
                let p = cell();
                p.set_from_gui(GUI);
                p.load_value(LOADED);
                assert_eq!(p.value(), LOADED);
                assert!(p.take_host_change().0);

                let mut events = Vec::new();
                assert_eq!(
                    p.emit_gui_change(&mut |event| {
                        events.push(event);
                        true
                    }),
                    None
                );
                assert!(
                    events
                        .iter()
                        .all(|event| !matches!(event, GuiEvent::Value(_)))
                );
                assert_eq!(p.applied_value(), LOADED);
            }

            #[test]
            fn state_load_wins_over_an_in_flight_gui_emit() {
                let p = cell();
                p.set_from_gui(GUI);
                let mut events = Vec::new();
                p.emit_gui_change(&mut |event| {
                    if matches!(event, GuiEvent::Value(_)) {
                        p.load_value(LOADED);
                    }
                    events.push(event);
                    true
                });

                assert!(p.take_host_change().0, "the load sets the flag");
                assert_eq!(p.applied_value(), LOADED, "the loaded value is kept");
                assert_eq!(p.value(), LOADED);
                assert_eq!(p.emit_gui_change(&mut |_| true), None);
            }

            #[test]
            fn a_new_gui_edit_with_the_same_value_survives_an_older_emit() {
                let p = cell();
                p.set_from_gui(GUI);
                let mut events = Vec::new();
                p.emit_gui_change(&mut |event| {
                    if matches!(event, GuiEvent::Value(_)) {
                        p.load_value(LOADED);
                        p.set_from_gui(GUI);
                    }
                    events.push(event);
                    true
                });
                assert!(p.needs_gui_flush(), "the new edit is still pending");
                assert_eq!(p.value(), GUI);
                assert_eq!(p.emit_gui_change(&mut |_| true), Some(GUI));
            }

            #[test]
            fn state_load_wins_over_a_concurrent_automation_write_back() {
                let p = cell();
                let since = p.host_epoch();
                p.load_value(LOADED);
                p.publish_from_audio(AUTOMATED, since);
                assert_eq!(p.applied_value(), LOADED);
                assert!(p.take_host_change().0);
            }

            fn audio_block(p: &ParamCell, dsp: &mut f32, automation: Option<f32>, load: bool) {
                let since = p.take_host_change();
                if load {
                    p.load_value(LOADED);
                }
                let (changed, since) = since;
                if changed {
                    *dsp = p.applied_value();
                }
                if let Some(value) = automation {
                    *dsp = value;
                    p.publish_from_audio(value, since);
                }
            }

            #[test]
            fn dsp_and_shared_value_agree_after_a_load_during_a_block() {
                for load_after_take in [false, true] {
                    let p = cell();
                    let mut dsp = DESC.default;
                    if !load_after_take {
                        p.load_value(LOADED);
                    }
                    audio_block(&p, &mut dsp, Some(AUTOMATED), load_after_take);
                    audio_block(&p, &mut dsp, None, false);
                    assert_eq!(dsp, p.applied_value(), "load after take: {load_after_take}");
                }
            }

            #[test]
            fn audio_thread_publish_sets_no_flag() {
                let p = cell();
                p.publish_from_audio(AUTOMATED, p.host_epoch());
                assert_eq!(p.value(), AUTOMATED);
                assert!(
                    !p.take_host_change().0,
                    "the audio thread's own write-back must not ask it to re-apply the value"
                );
                assert!(!p.needs_gui_flush());
            }
        }
    };
}

cell_tests!(gain, GAIN, -12.0, -3.0, -6.0);
cell_tests!(recompute_a4, A4, 450.0, 435.0, 445.0);

#[test]
fn rejects_invalid_tables() {
    for invalid in [
        &[ParamDesc { id: 0, ..GAIN }][..],
        &[GAIN, GAIN],
        &[ParamDesc {
            min: GAIN.max,
            ..GAIN
        }],
        &[ParamDesc {
            default: f32::NAN,
            ..GAIN
        }],
        &[ParamDesc {
            max: f32::INFINITY,
            ..GAIN
        }],
        &[ParamDesc {
            default: 7.0,
            ..GAIN
        }],
    ] {
        assert!(std::panic::catch_unwind(|| ParamTable::new(invalid)).is_err());
    }
}

#[test]
fn text_uses_the_description() {
    for (desc, expected) in [(GAIN, "0.0 dB"), (SUSTAIN, "1.00 ×"), (A4, "440.00 Hz")] {
        let mut text = String::new();
        desc.format(f64::from(desc.default), &mut text).unwrap();
        assert_eq!(text, expected);
        assert_eq!(desc.parse(&text), Some(f64::from(desc.default)));
        assert_eq!(desc.parse("   1e4  "), Some(f64::from(desc.max)));
        assert_eq!(desc.parse("-1e4"), Some(f64::from(desc.min)));
        for invalid in ["NaN", "inf", "-inf", "1e999", "1 invalid"] {
            assert_eq!(desc.parse(invalid), None);
        }
    }
}

#[test]
fn store_keeps_gestures_and_pending_values_independent() {
    let store = ParamStore::new(TABLE);
    let sustain = store.cell(1).unwrap();
    let a4 = store.cell(2).unwrap();
    assert!(sustain.set_gesture(true));
    assert!(a4.set_gesture(true));
    assert!(!a4.set_gesture(true));
    sustain.set_from_gui(2.0);
    a4.set_from_gui(450.0);

    let mut events = Vec::new();
    let mut emit = |reject_a4| {
        store.emit_gui_changes(
            |index, event| {
                if reject_a4 && index == 2 {
                    return false;
                }
                events.push((index, event));
                true
            },
            |_, _| {},
        );
    };
    emit(true);
    assert!(store.needs_gui_flush());
    assert!(sustain.set_gesture(false));
    emit(false);
    assert!(!store.needs_gui_flush());
    assert!(a4.set_gesture(false));
    emit(false);
    assert!(!store.needs_gui_flush());
    assert_eq!(
        events,
        [
            (1, GuiEvent::Begin),
            (1, GuiEvent::Value(2.0)),
            (1, GuiEvent::End),
            (2, GuiEvent::Begin),
            (2, GuiEvent::Value(450.0)),
            (2, GuiEvent::End),
        ]
    );
}

#[test]
fn state_is_keyed_and_legacy_loads_by_explicit_ids() {
    let store = ParamStore::new(TABLE);
    let reordered = ParamStore::new(ParamTable::new(&[A4, GAIN, SUSTAIN]));
    let v2 = [
        vec![2],
        [-12.5f32, 2.0, 450.0].map(f32::to_le_bytes).concat(),
    ]
    .concat();
    assert!(store.load_state(&v2, LEGACY));
    store.cell(0).unwrap().set_from_gui(-13.0);
    let v3 = store.save_state();
    assert_eq!(&v3[..3], &[3, 3, 0]);
    assert!(reordered.load_state(&v3, LEGACY));
    let values = || {
        reordered
            .cells()
            .iter()
            .map(ParamCell::value)
            .collect::<Vec<_>>()
    };
    assert_eq!(values(), [450.0, -13.0, 2.0]);

    let v1 = [vec![1], (-12.5f32).to_le_bytes().to_vec()].concat();
    assert!(reordered.load_state(&v1, LEGACY));
    assert_eq!(values(), [440.0, -12.5, 1.0]);
    assert!(reordered.load_state(&v2, LEGACY));
    assert_eq!(values(), [450.0, -12.5, 2.0]);

    let mut v3 = vec![3, 3, 0];
    for (id, value) in [(3u32, f32::NAN), (99, 123.0), (1, -100.0)] {
        v3.extend(id.to_le_bytes());
        v3.extend(value.to_le_bytes());
    }
    assert!(reordered.load_state(&v3, LEGACY));
    assert_eq!(values(), [440.0, -60.0, 1.0]);

    let mut oversized = vec![3, 1, 4]; // 1025 records
    oversized.resize(3 + 1025 * 8, 0);
    for invalid in [
        &[][..],
        &[9],
        &[1, 0],
        &[1, 0, 0, 0, 0, 0],
        &[2, 0, 0, 0, 0],
        &v3[..2],
        &v3[..v3.len() - 1],
        &[&v3[..], &[0]].concat(),
        &oversized,
    ] {
        assert!(!reordered.load_state(invalid, LEGACY));
        assert_eq!(values(), [440.0, -60.0, 1.0]);
    }
}
