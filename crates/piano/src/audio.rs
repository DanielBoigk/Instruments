//! The audio thread: turns CLAP events into DSP events at their sample offsets and renders.

use clack_extensions::params::PluginAudioProcessorParams;
use clack_plugin::events::Match;
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::prelude::*;
use instruments_dsp::{Event, PianoEngine, Processor, db_to_gain};

use crate::params::{PARAM_GAIN, clamp_gain_db};
use crate::{PianoMainThread, PianoShared};

/// Bounded storage for distinct note addresses sharing a physical key.
const ADDRESSES_PER_KEY: usize = 32;

#[derive(Clone, Copy)]
struct NoteAddress {
    address: Pckn,
    held: bool,
}

/// The audio processor of one plugin instance. Lives on the audio thread between `activate` and
/// `deactivate`; everything it needs (the piano engine with its coefficients for the host's
/// rate) is allocated in `activate`, on the main thread.
pub struct PianoAudioProcessor<'a> {
    host: HostAudioProcessorHandle<'a>,
    shared: &'a PianoShared,
    engine: PianoEngine,
    /// The gain the processor currently uses, in dB (to detect changes from other threads).
    gain_db: f32,
    /// Retain released addresses for chokes while their shared resonator may still be ringing.
    notes: [[Option<NoteAddress>; ADDRESSES_PER_KEY]; 128],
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
        engine
            .activate(config.sample_rate, shared.params.recompute.clone())
            .map_err(|e| {
                eprintln!(
                    "{}: cannot start the coefficient worker: {e}",
                    crate::PLUGIN_NAME
                );
                PluginError::Message("Cannot start the piano coefficient worker")
            })?;
        let gain_db = shared.params.gain_db();
        engine.event(Event::Gain(db_to_gain(gain_db)));
        engine.reset(); // start at the target gain, no fade-in
        Ok(Self {
            host,
            shared,
            engine,
            gain_db,
            notes: [[None; ADDRESSES_PER_KEY]; 128],
        })
    }

    fn process(
        &mut self,
        _process: Process,
        mut audio: Audio,
        events: Events,
    ) -> Result<ProcessStatus, PluginError> {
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

        self.engine.begin_block();
        let since = self.sync_gain(events.output);

        let mut host_changed_gain = false;
        for batch in events.input.batch() {
            for event in batch.events() {
                host_changed_gain |= self.handle_event(event);
            }
            let range = batch.sample_bounds();
            match right.as_deref_mut() {
                Some(right) => self
                    .engine
                    .render_segment(&mut left[range], &mut right[range]),
                None => render_mono(&mut self.engine, &mut left[range]),
            }
        }

        if host_changed_gain {
            self.shared.params.publish_gain_db(self.gain_db, since);
        }
        if host_changed_gain || self.shared.params.needs_gui_flush() {
            self.host.request_callback(); // Main thread repaints or schedules another flush.
        }

        Ok(if self.engine.is_active() {
            ProcessStatus::Continue
        } else {
            ProcessStatus::Sleep
        })
    }

    fn deactivate(self, _main_thread: &PianoMainThread<'a>) {
        // Dropping the engine here joins its coefficient worker on the main thread.
        drop(self);
    }

    fn stop_processing(&mut self) {
        self.engine.event(Event::AllNotesOff);
        self.notes.fill([None; ADDRESSES_PER_KEY]);
    }

    fn reset(&mut self) {
        self.engine.reset();
        self.notes.fill([None; ADDRESSES_PER_KEY]);
    }
}

/// Renders mono — the first channel (mic 1) only, since summing two mics comb-filters (T-009
/// D5) — by rendering stereo in small stack chunks (no allocation).
fn render_mono(engine: &mut PianoEngine, out: &mut [f32]) {
    let mut scratch = [0.0f32; 64];
    for chunk in out.chunks_mut(64) {
        let n = chunk.len();
        engine.render_segment(chunk, &mut scratch[..n]);
    }
}

impl PianoAudioProcessor<'_> {
    fn apply_gain(&mut self, db: f32) {
        self.gain_db = clamp_gain_db(db);
        self.engine.event(Event::Gain(db_to_gain(self.gain_db)));
    }

    /// Applies a host-side change and pending GUI edits. Returns the main thread's write count
    /// taken with the flag, for writing back automation applied after it.
    fn sync_gain(&mut self, output: &mut OutputEvents) -> u32 {
        let params = &self.shared.params;
        let (changed, since) = params.take_host_change();
        if changed {
            self.apply_gain(params.applied_gain_db());
        }
        if let Some(db) = params.emit_gui_change(output) {
            self.apply_gain(db);
        }
        since
    }

    fn strike(&mut self, key: u8, velocity: f32, address: Pckn) {
        let notes = &mut self.notes[usize::from(key)];
        let slot = notes
            .iter()
            .position(|note| note.is_some_and(|note| note.address == address))
            .or_else(|| notes.iter().position(Option::is_none))
            .or_else(|| {
                notes
                    .iter()
                    .position(|note| note.is_some_and(|note| !note.held))
            });
        if let Some(slot) = slot {
            notes[slot] = Some(NoteAddress {
                address,
                held: true,
            });
            self.engine.event(Event::NoteOn { key, velocity });
        }
    }

    fn end_notes(&mut self, target: Pckn, choke: bool) {
        let keys = match target.key {
            Match::Specific(key @ 0..=127) => usize::from(key)..usize::from(key) + 1,
            Match::Specific(_) => return,
            Match::All => 0..self.notes.len(),
        };
        for key in keys {
            let notes = &mut self.notes[key];
            let mut matched = false;
            for slot in notes.iter_mut() {
                if let Some(note) = slot
                    && (note.held || choke)
                    && target.matches(&note.address)
                    && (target.note_id.is_all() || target.note_id == note.address.note_id)
                {
                    matched = true;
                    if choke {
                        *slot = None;
                    } else {
                        note.held = false;
                    }
                }
            }
            if matched && !notes.iter().flatten().any(|note| note.held) {
                if choke {
                    self.engine.choke(key as u8);
                    notes.fill(None);
                } else {
                    self.engine.event(Event::NoteOff { key: key as u8 });
                }
            }
        }
    }

    /// Applies one input event. Returns `true` if the host changed Gain.
    fn handle_event(&mut self, event: &UnknownEvent) -> bool {
        match event.as_core_event() {
            Some(CoreEventSpace::NoteOn(e)) => {
                if let Match::Specific(key @ 0..=127) = e.key() {
                    // CLAP allows velocity zero. Use the engine's lowest positive strike.
                    self.strike(
                        key as u8,
                        (e.velocity() as f32).max(f32::MIN_POSITIVE),
                        e.pckn(),
                    );
                }
            }
            Some(CoreEventSpace::NoteOff(e)) => self.end_notes(e.pckn(), false),
            Some(CoreEventSpace::NoteChoke(e)) => self.end_notes(e.pckn(), true),
            Some(CoreEventSpace::Midi(e)) => {
                let [status, data1, data2] = e.data();
                let key = data1 & 0x7f;
                let channel = u16::from(status & 0x0f);
                let address = Pckn::new(e.port_index(), channel, u16::from(key), Match::All);
                match status & 0xF0 {
                    0x90 if data2 > 0 => self.strike(key, data2 as f32 / 127.0, address),
                    0x80 | 0x90 => self.end_notes(address, false),
                    // sustain pedal: values 64..=127 mean down (T-009 D3)
                    0xB0 if data1 == 64 => self.engine.event(Event::Sustain(data2 >= 64)),
                    // all sound off, all notes off
                    0xB0 if data1 == 120 || data1 == 123 => {
                        self.engine.event(Event::AllNotesOff);
                        self.notes.fill([None; ADDRESSES_PER_KEY]);
                    }
                    _ => {}
                }
            }
            Some(CoreEventSpace::ParamValue(e)) => {
                let value = e.value() as f32;
                if e.param_id() == PARAM_GAIN {
                    self.apply_gain(value);
                    return true;
                }
                self.shared
                    .params
                    .set_recompute_from_host(e.param_id(), value);
            }
            _ => {}
        }
        false
    }
}

impl PluginAudioProcessorParams for PianoAudioProcessor<'_> {
    /// Parameter changes while active but not processing.
    fn flush(&mut self, input: &InputEvents, output: &mut OutputEvents) {
        let since = self.sync_gain(output);
        let mut host_changed_gain = false;
        for event in input {
            host_changed_gain |= self.handle_event(event);
        }
        if host_changed_gain {
            self.shared.params.publish_gain_db(self.gain_db, since);
        }
        if host_changed_gain || self.shared.params.needs_gui_flush() {
            self.host.request_callback();
        }
    }
}
