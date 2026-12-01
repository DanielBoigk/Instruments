//! The audio thread: turns CLAP events into DSP events at their sample offsets and renders.

use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::Match;
use clack_plugin::events::event_types::{
    ParamGestureBeginEvent, ParamGestureEndEvent, ParamValueEvent,
};
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::prelude::*;
use instruments_dsp::{Event, PianoEngine, Processor, db_to_gain};

use crate::params::{PARAM_GAIN, clamp_gain_db};
use crate::{PianoMainThread, PianoShared};

/// The audio processor of one plugin instance. Lives on the audio thread between `activate` and
/// `deactivate`; everything it needs (the piano engine with its coefficients for the host's
/// rate) is allocated in `activate`, on the main thread.
pub struct PianoAudioProcessor<'a> {
    host: HostAudioProcessorHandle<'a>,
    shared: &'a PianoShared,
    engine: PianoEngine,
    /// The gain the processor currently uses, in dB (to detect changes from other threads).
    gain_db: f32,
    /// Whether we told the host that a GUI gesture is in progress.
    gesture_reported: bool,
}

impl<'a> PluginAudioProcessor<'a, PianoShared, PianoMainThread<'a>> for PianoAudioProcessor<'a> {
    fn activate(
        host: HostAudioProcessorHandle<'a>,
        _main_thread: &PianoMainThread,
        shared: &'a PianoShared,
        config: PluginAudioConfiguration,
    ) -> Result<Self, PluginError> {
        let mut engine = PianoEngine::new(shared.model).map_err(|e| {
            eprintln!("{}: cannot play the piano model: {e}", crate::PLUGIN_NAME);
            PluginError::Message("Cannot play the piano model")
        })?;
        engine.prepare(config.sample_rate, config.max_frames_count as usize);
        let gain_db = shared.params.gain_db();
        engine.event(Event::Gain(db_to_gain(gain_db)));
        engine.reset(); // start at the target gain, no fade-in
        Ok(Self {
            host,
            shared,
            engine,
            gain_db,
            gesture_reported: false,
        })
    }

    fn process(
        &mut self,
        _process: Process,
        mut audio: Audio,
        events: Events,
    ) -> Result<ProcessStatus, PluginError> {
        let frames = audio.frames_count();
        let mut port = audio
            .output_port(0)
            .ok_or(PluginError::Message("No output port"))?;
        let mut channels = port
            .channels()?
            .into_f32()
            .ok_or(PluginError::Message("Expected f32 output"))?;
        let stereo = channels.channel_count() > 1;
        let (mut first, mut rest) = channels.split_at_mut(1);
        let left = first
            .channel_mut(0)
            .ok_or(PluginError::Message("Expected at least one output channel"))?;
        let mut right = if stereo { rest.channel_mut(0) } else { None };

        // Gain edited in the GUI: apply and report to the host.
        let gui_edit = self.shared.params.take_gui_change();
        self.sync_gesture(events.output, 0);
        if gui_edit {
            self.apply_gain(self.shared.params.gain_db());
            let _ = events.output.try_push(ParamValueEvent::new(
                0,
                PARAM_GAIN,
                Pckn::match_all(),
                self.gain_db as f64,
            ));
        } else if self.shared.params.take_host_change() {
            // Changed by a main-thread flush or a state load.
            self.apply_gain(self.shared.params.gain_db());
        }

        let mut host_changed_params = false;
        for batch in events.input.batch() {
            for event in batch.events() {
                host_changed_params |= self.handle_event(event);
            }
            let range = batch.sample_bounds();
            match right.as_deref_mut() {
                Some(right) => self.engine.render(&mut left[range], &mut right[range]),
                None => render_mono(&mut self.engine, &mut left[range]),
            }
        }

        if host_changed_params {
            self.shared.params.publish_gain_db(self.gain_db);
            self.host.request_callback(); // → on_main_thread → GUI repaint
        }
        self.sync_gesture(events.output, frames.saturating_sub(1));

        Ok(
            if self.engine.is_active() || self.shared.params.gui_open() {
                ProcessStatus::Continue
            } else {
                ProcessStatus::Sleep
            },
        )
    }

    fn stop_processing(&mut self) {
        self.engine.event(Event::AllNotesOff);
    }

    fn reset(&mut self) {
        self.engine.reset();
    }
}

/// Renders mono — the first channel (mic 1) only, since summing two mics comb-filters (T-009
/// D5) — by rendering stereo in small stack chunks (no allocation).
fn render_mono(engine: &mut PianoEngine, out: &mut [f32]) {
    let mut scratch = [0.0f32; 64];
    for chunk in out.chunks_mut(64) {
        let n = chunk.len();
        engine.render(chunk, &mut scratch[..n]);
    }
}

impl PianoAudioProcessor<'_> {
    fn apply_gain(&mut self, db: f32) {
        self.gain_db = clamp_gain_db(db);
        self.engine.event(Event::Gain(db_to_gain(self.gain_db)));
    }

    /// Reports the start and end of a GUI drag to the host, so automation records cleanly.
    /// If the output buffer is full the event is retried on the next block: `gesture_reported`
    /// is only updated once the host received the event, so a begin is never lost without
    /// its end (and vice versa).
    fn sync_gesture(&mut self, output: &mut OutputEvents, time: u32) {
        let gesture = self.shared.params.gesture();
        if gesture == self.gesture_reported {
            return;
        }
        let pushed = if gesture {
            output
                .try_push(ParamGestureBeginEvent::new(time, PARAM_GAIN))
                .is_ok()
        } else {
            output
                .try_push(ParamGestureEndEvent::new(time, PARAM_GAIN))
                .is_ok()
        };
        if pushed {
            self.gesture_reported = gesture;
        }
    }

    /// Applies one input event. Returns `true` if the host changed a parameter.
    fn handle_event(&mut self, event: &UnknownEvent) -> bool {
        match event.as_core_event() {
            Some(CoreEventSpace::NoteOn(e)) => {
                if let Match::Specific(key) = e.key() {
                    self.engine.event(Event::NoteOn {
                        key: key.min(127) as u8,
                        velocity: e.velocity() as f32,
                    });
                }
            }
            Some(CoreEventSpace::NoteOff(e)) => match e.key() {
                Match::Specific(key) => self.engine.event(Event::NoteOff {
                    key: key.min(127) as u8,
                }),
                Match::All => self.engine.event(Event::AllNotesOff),
            },
            Some(CoreEventSpace::NoteChoke(_)) => self.engine.event(Event::AllNotesOff),
            Some(CoreEventSpace::Midi(e)) => {
                let [status, data1, data2] = e.data();
                match status & 0xF0 {
                    0x90 if data2 > 0 => self.engine.event(Event::NoteOn {
                        key: data1 & 0x7F,
                        velocity: data2 as f32 / 127.0,
                    }),
                    0x80 | 0x90 => self.engine.event(Event::NoteOff { key: data1 & 0x7F }),
                    // sustain pedal: values 64..=127 mean down (T-009 D3)
                    0xB0 if data1 == 64 => self.engine.event(Event::Sustain(data2 >= 64)),
                    // all sound off, all notes off
                    0xB0 if data1 == 120 || data1 == 123 => self.engine.event(Event::AllNotesOff),
                    _ => {}
                }
            }
            Some(CoreEventSpace::ParamValue(e)) if e.param_id() == PARAM_GAIN => {
                self.apply_gain(e.value() as f32);
                return true;
            }
            _ => {}
        }
        false
    }
}

impl PluginAudioProcessorParams for PianoAudioProcessor<'_> {
    /// Parameter changes while active but not processing.
    fn flush(&mut self, input: &InputEvents, _output: &mut OutputEvents) {
        let mut changed = false;
        for event in input {
            changed |= self.handle_event(event);
        }
        if changed {
            self.shared.params.publish_gain_db(self.gain_db);
            self.host.request_callback();
        }
    }
}
