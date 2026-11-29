//! Loads the plugin through clack's host side, in-process, and plays it: the descriptor, the
//! ports, notes, the gain parameter and the state, as a host would use them.

use clack_extensions::audio_ports::PluginAudioPorts;
use clack_extensions::note_ports::PluginNotePorts;
use clack_extensions::state::PluginState;
use clack_host::events::Match;
use clack_host::events::event_types::{NoteOffEvent, NoteOnEvent, ParamValueEvent};
use clack_host::prelude::*;

mod common;
use common::{Host, HostAudio, load};

const BLOCK: usize = 64;
const PARAM_GAIN: u32 = 1;

/// Processes `blocks` blocks, sending `events` in the first one; returns the left and right output.
fn run(
    processor: &mut StartedPluginAudioProcessor<Host>,
    events: &EventBuffer,
    blocks: usize,
) -> (Vec<f32>, Vec<f32>) {
    let (mut left, mut right) = (Vec::new(), Vec::new());
    let empty = EventBuffer::new();
    for b in 0..blocks {
        let mut out = [vec![0f32; BLOCK], vec![0f32; BLOCK]];
        let mut output_events = EventBuffer::with_capacity(16);
        let mut out_ports = AudioPorts::with_capacity(2, 1);
        let inputs = InputAudioBuffers::empty();
        let mut outputs = out_ports.with_output_buffers([AudioPortBuffer {
            channels: AudioPortBufferType::f32_output_only(
                out.iter_mut().map(|b| b.as_mut_slice()),
            ),
            latency: 0,
        }]);
        let input_events = if b == 0 { events } else { &empty };
        processor
            .process(
                &inputs,
                &mut outputs,
                &input_events.as_input(),
                &mut output_events.as_output(),
                None,
                None,
            )
            .unwrap();
        left.extend_from_slice(&out[0]);
        right.extend_from_slice(&out[1]);
    }
    (left, right)
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0, |m, s| m.max(s.abs()))
}

#[test]
fn declares_ports() {
    let (_entry, mut plugin) = load();
    let handle = plugin.plugin_handle();
    let audio = handle.get_extension::<PluginAudioPorts>().unwrap();
    assert_eq!(audio.count(&handle, true), 0);
    assert_eq!(audio.count(&handle, false), 1);
    let notes = handle.get_extension::<PluginNotePorts>().unwrap();
    assert_eq!(notes.count(&handle, true), 1);
    assert_eq!(notes.count(&handle, false), 0);
}

#[test]
fn plays_notes_and_follows_gain() {
    let (_entry, mut plugin) = load();
    let config = PluginAudioConfiguration {
        sample_rate: 48_000.0,
        min_frames_count: 1,
        max_frames_count: BLOCK as u32,
    };
    let processor = plugin.activate(|_, _| HostAudio, config).unwrap();
    let mut processor = processor.start_processing().unwrap();

    let silence = run(&mut processor, &EventBuffer::new(), 4);
    assert_eq!(peak(&silence.0), 0.0, "no notes, no sound");

    let mut on = EventBuffer::with_capacity(4);
    on.push(&NoteOnEvent::new(
        10,
        Pckn::new(0u16, 0u16, 60u16, Match::All),
        0.8,
    ));
    let (left, right) = run(&mut processor, &on, 20);
    let loud = peak(&left[BLOCK * 10..]);
    assert!(loud > 0.05, "a held note must sound, peak {loud}");
    assert!(left.iter().all(|s| s.is_finite()));
    assert_eq!(left, right, "placeholder output is centred");

    let mut quiet = EventBuffer::with_capacity(4);
    quiet.push(&ParamValueEvent::new(
        0,
        ClapId::new(PARAM_GAIN),
        Pckn::match_all(),
        -40.0,
    ));
    let (left, _) = run(&mut processor, &quiet, 200); // 20 ms smoothing time constant
    let soft = peak(&left[BLOCK * 150..]); // after 200 ms = 10 time constants
    assert!(soft < loud * 0.02, "-40 dB gain: {soft} vs {loud}");

    let mut off = EventBuffer::with_capacity(4);
    off.push(&NoteOffEvent::new(
        0,
        Pckn::new(0u16, 0u16, 60u16, Match::All),
        0.0,
    ));
    let (left, _) = run(&mut processor, &off, 1000); // ~1.3 s, release time constant 150 ms
    assert!(
        peak(&left[BLOCK * 900..]) < 1e-6,
        "released note must die away"
    );

    plugin.deactivate(processor.stop_processing());
}

#[test]
fn state_round_trips() {
    let (_entry, mut plugin) = load();
    let handle = plugin.plugin_handle();
    let state = handle.get_extension::<PluginState>().unwrap();
    let mut saved = Vec::new();
    state.save(&handle, &mut saved).unwrap();
    assert_eq!(saved[0], 1, "state version");
    assert!(state.load(&handle, &mut saved.as_slice()).is_ok());
    assert!(state.load(&handle, &mut [9u8, 0, 0].as_slice()).is_err());
}
