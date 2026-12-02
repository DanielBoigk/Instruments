//! **Instruments Piano** — the CLAP plugin of the physical-model piano (Spec 001).
//!
//! It plays `instruments_dsp::PianoEngine` (stage 1: the measured modal model of format v2) with
//! the committed `salamander-c5` model compiled in (T-009). CLAP is written directly with clack
//! (ADR-0001), the DSP core is framework-free (ADR-0002), the egui GUI is embedded in the host's
//! window (ADR-0006). Notes are sample-accurate, the sustain pedal is MIDI CC 64, and Gain,
//! Sustain and A4 have automation and state.

mod audio;
mod gui;
pub mod model;
mod params;

use std::cell::{Cell, RefCell};
use std::sync::Arc;

use clack_extensions::audio_ports::*;
use clack_extensions::gui::PluginGui;
use clack_extensions::note_ports::*;
use clack_extensions::params::*;
use clack_extensions::state::{PluginState, PluginStateImpl};
use clack_plugin::events::spaces::CoreEventSpace;
use clack_plugin::prelude::*;
use clack_plugin::stream::{InputStream, OutputStream};
use instruments_model_format::piano::PianoModelV2;
use std::ffi::CStr;
use std::fmt::Write as _;
use std::io::{Read, Write as _};

pub use audio::PianoAudioProcessor;
use gui::PianoGui;
use params::{PARAM_GAIN, PARAMETERS, SharedParams};

/// The CLAP plugin id. Never change it: hosts store projects by it.
pub const PLUGIN_ID: &str = "io.github.danielboigk.instruments.piano";
/// The name shown in hosts.
pub const PLUGIN_NAME: &str = "Instruments Piano";

/// The plugin type clack instantiates.
pub struct PianoPlugin;

impl Plugin for PianoPlugin {
    type AudioProcessor<'a> = PianoAudioProcessor<'a>;
    type Shared<'a> = PianoShared;
    type MainThread<'a> = PianoMainThread<'a>;

    fn declare_extensions(builder: &mut PluginExtensions<Self>, _shared: Option<&PianoShared>) {
        builder
            .register::<PluginAudioPorts>()
            .register::<PluginNotePorts>()
            .register::<PluginParams>()
            .register::<PluginState>()
            .register::<PluginGui>();
    }
}

impl DefaultPluginFactory for PianoPlugin {
    fn get_descriptor() -> PluginDescriptor {
        use clack_plugin::plugin::features::*;
        PluginDescriptor::new(PLUGIN_ID, PLUGIN_NAME)
            .with_vendor("Instruments")
            .with_url("https://github.com/DanielBoigk/Instruments")
            .with_version(env!("CARGO_PKG_VERSION"))
            .with_description("Modal piano fitted to the Salamander Grand Piano (work in progress)")
            .with_features([INSTRUMENT, SYNTHESIZER, STEREO])
    }

    fn new_shared(_host: HostSharedHandle<'_>) -> Result<Self::Shared<'_>, PluginError> {
        Ok(PianoShared {
            params: Arc::new(SharedParams::default()),
            model: model::model()?,
        })
    }

    fn new_main_thread<'a>(
        host: HostMainThreadHandle<'a>,
        shared: &'a Self::Shared<'a>,
    ) -> Result<Self::MainThread<'a>, PluginError> {
        Ok(PianoMainThread {
            host,
            shared,
            gui: RefCell::new(None),
            gui_scale: Cell::new(1.0),
        })
    }
}

/// Data shared by all threads of one plugin instance.
pub struct PianoShared {
    params: Arc<SharedParams>,
    /// The built-in model, parsed once per process.
    model: &'static PianoModelV2,
}

impl PluginShared<'_> for PianoShared {}

/// The main-thread side of one plugin instance.
pub struct PianoMainThread<'a> {
    host: HostMainThreadHandle<'a>,
    shared: &'a PianoShared,
    gui: RefCell<Option<PianoGui<'a>>>,
    /// Scale factor the host gave through `gui.set_scale` (1.0 until then).
    gui_scale: Cell<f64>,
}

impl<'a> PluginMainThread<'a, PianoShared> for PianoMainThread<'a> {
    /// Repaint after host automation and request another flush for pending GUI events.
    fn on_main_thread(&self) {
        if let Some(gui) = self.gui.borrow().as_ref() {
            gui.request_repaint();
        }
        if self.shared.params.needs_gui_flush() {
            request_parameter_flush(self.host.as_shared());
        }
    }
}

fn request_parameter_flush(host: &HostSharedHandle<'_>) {
    if let Some(params) = host.get_extension::<HostParams>() {
        params.request_flush(host);
    } else {
        host.request_process();
    }
}

impl PluginAudioPortsImpl for PianoMainThread<'_> {
    fn count(&self, is_input: bool) -> u32 {
        if is_input { 0 } else { 1 }
    }

    fn get(&self, index: u32, is_input: bool, writer: &mut AudioPortInfoWriter) {
        if !is_input && index == 0 {
            writer.set(&AudioPortInfo {
                id: ClapId::new(0),
                name: b"main",
                channel_count: 2,
                flags: AudioPortFlags::IS_MAIN,
                port_type: Some(AudioPortType::STEREO),
                in_place_pair: None,
            });
        }
    }
}

impl PluginNotePortsImpl for PianoMainThread<'_> {
    fn count(&self, is_input: bool) -> u32 {
        if is_input { 1 } else { 0 }
    }

    fn get(&self, index: u32, is_input: bool, writer: &mut NotePortInfoWriter) {
        if is_input && index == 0 {
            writer.set(&NotePortInfo {
                id: ClapId::new(0),
                name: b"notes",
                preferred_dialect: Some(NoteDialect::Clap),
                supported_dialects: NoteDialects::CLAP | NoteDialects::MIDI,
            });
        }
    }
}

impl PluginMainThreadParams for PianoMainThread<'_> {
    fn count(&self) -> u32 {
        PARAMETERS.len() as u32
    }

    fn get_info(&self, param_index: u32, info: &mut ParamInfoWriter) {
        if let Some(param) = PARAMETERS.get(param_index as usize) {
            info.set(&ParamInfo {
                id: param.id,
                flags: ParamInfoFlags::IS_AUTOMATABLE,
                cookie: Default::default(),
                name: param.name,
                module: b"",
                min_value: f64::from(param.min),
                max_value: f64::from(param.max),
                default_value: f64::from(param.default),
            });
        }
    }

    fn get_value(&self, param_id: ClapId) -> Option<f64> {
        self.shared.params.value(param_id).map(f64::from)
    }

    fn value_to_text(
        &self,
        param_id: ClapId,
        value: f64,
        writer: &mut ParamDisplayWriter,
    ) -> std::fmt::Result {
        let param = PARAMETERS
            .iter()
            .find(|param| param.id == param_id)
            .ok_or(std::fmt::Error)?;
        if param_id == PARAM_GAIN {
            write!(writer, "{value:.1} {}", param.unit)
        } else {
            write!(writer, "{value:.2} {}", param.unit)
        }
    }

    fn text_to_value(&self, param_id: ClapId, text: &CStr) -> Option<f64> {
        let param = PARAMETERS.iter().find(|param| param.id == param_id)?;
        let text = text.to_str().ok()?.trim();
        let text = text.strip_suffix(param.unit).unwrap_or(text).trim();
        text.parse().ok()
    }

    /// Parameter changes while the audio processor is not active.
    fn flush(&self, input: &InputEvents, output: &mut OutputEvents) {
        self.shared.params.emit_gui_change(output);
        for event in input {
            if let Some(CoreEventSpace::ParamValue(e)) = event.as_core_event() {
                let value = e.value() as f32;
                if e.param_id() == PARAM_GAIN {
                    self.shared.params.set_gain_db_from_host(value);
                } else {
                    self.shared
                        .params
                        .set_recompute_from_host(e.param_id(), value);
                }
            }
        }
        if self.shared.params.needs_gui_flush() {
            self.host.request_callback();
        }
    }
}

impl PluginStateImpl for PianoMainThread<'_> {
    fn save(&self, output: &mut OutputStream) -> Result<(), PluginError> {
        let params = &self.shared.params;
        output.write_all(&params::state::encode(
            params.gain_db(),
            params.recompute.settings(),
        ))?;
        Ok(())
    }

    fn load(&self, input: &mut InputStream) -> Result<(), PluginError> {
        let mut bytes = Vec::new();
        input.read_to_end(&mut bytes)?;
        let (gain_db, settings) = params::state::decode(&bytes).ok_or(PluginError::Message(
            "Unknown or corrupt Instruments Piano state",
        ))?;
        self.shared.params.load_gain_db(gain_db);
        self.shared.params.recompute.request(settings);
        if let Some(host_params) = self.host.get_extension::<HostParams>() {
            host_params.rescan(&self.host, ParamRescanFlags::VALUES);
        }
        if let Some(gui) = self.gui.borrow().as_ref() {
            gui.request_repaint();
        }
        Ok(())
    }
}

clack_export_entry!(SinglePluginEntry<PianoPlugin>);
