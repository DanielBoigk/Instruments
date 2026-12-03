//! Shared helpers for the integration tests: a minimal in-process CLAP host.

#![allow(dead_code)]

use std::cell::{Cell, RefCell};
use std::ffi::{CStr, CString};
use std::sync::Mutex;

use clack_extensions::log::{HostLog, HostLogImpl, LogSeverity};
use clack_extensions::params::{
    HostParams, HostParamsImplMainThread, HostParamsImplShared, ParamClearFlags, ParamRescanFlags,
};
use clack_extensions::preset_discovery::{
    HostPresetLoad, HostPresetLoadImpl, preset_data::Location,
};
use clack_host::factory::plugin::PluginFactory;
use clack_host::prelude::*;
use instruments_piano::{PLUGIN_ID, PLUGIN_NAME, PianoEntry};

pub struct Host;
#[derive(Default)]
pub struct HostShared {
    pub logs: Mutex<Vec<(LogSeverity, String)>>,
}

#[derive(Default)]
pub struct HostMainThread {
    pub loaded_keys: RefCell<Vec<Option<CString>>>,
    pub load_errors: Cell<usize>,
    pub value_rescans: Cell<usize>,
}

impl HostLogImpl for HostShared {
    fn log(&self, severity: LogSeverity, message: &str) {
        self.logs.lock().unwrap().push((severity, message.into()));
    }
}

impl HostPresetLoadImpl for HostMainThread {
    fn loaded(&self, _location: Location, key: Option<&CStr>) {
        self.loaded_keys.borrow_mut().push(key.map(CStr::to_owned));
    }

    fn on_error(
        &self,
        _location: Location,
        _key: Option<&CStr>,
        _code: i32,
        _message: Option<&CStr>,
    ) {
        self.load_errors.set(self.load_errors.get() + 1);
    }
}
pub struct HostAudio;

impl HostParamsImplShared for HostShared {
    fn request_flush(&self) {}
}

impl HostParamsImplMainThread for HostMainThread {
    fn rescan(&self, flags: ParamRescanFlags) {
        if flags.contains(ParamRescanFlags::VALUES) {
            self.value_rescans.set(self.value_rescans.get() + 1);
        }
    }

    fn clear(&self, _: ClapId, _: ParamClearFlags) {}
}

impl SharedHandler<'_> for HostShared {
    fn request_restart(&self) {}
    fn request_process(&self) {}
    fn request_callback(&self) {}
}
impl MainThreadHandler<'_> for HostMainThread {}
impl AudioProcessorHandler<'_> for HostAudio {}
impl HostHandlers for Host {
    type Shared<'a> = HostShared;
    type MainThread<'a> = HostMainThread;
    type AudioProcessor<'a> = HostAudio;

    fn declare_extensions(builder: &mut HostExtensions<Self>, _shared: &HostShared) {
        builder
            .register::<HostLog>()
            .register::<HostPresetLoad>()
            .register::<HostParams>();
    }
}

pub fn load() -> (PluginEntry, PluginInstance<Host>) {
    let info = HostInfo::new("instruments-test", "", "", "").unwrap();
    let entry = PluginEntry::load_from_clack::<PianoEntry>(c"").unwrap();
    let descriptor = entry
        .get_factory::<PluginFactory>()
        .unwrap()
        .plugin_descriptor(0)
        .unwrap();
    assert_eq!(descriptor.id().unwrap().to_str().unwrap(), PLUGIN_ID);
    assert_eq!(descriptor.name().unwrap().to_str().unwrap(), PLUGIN_NAME);
    let features: Vec<_> = descriptor
        .features()
        .map(|f| f.to_str().unwrap().to_owned())
        .collect();
    assert!(features.iter().any(|f| f == "instrument"), "{features:?}");

    let instance = PluginInstance::<Host>::new(
        |_| HostShared::default(),
        |_| HostMainThread::default(),
        &entry,
        descriptor.id().unwrap(),
        &info,
    )
    .unwrap();
    (entry, instance)
}
