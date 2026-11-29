//! Shared helpers for the integration tests: a minimal in-process CLAP host.

#![allow(dead_code)]

use clack_host::factory::plugin::PluginFactory;
use clack_host::prelude::*;
use clack_plugin::entry::SinglePluginEntry;
use instruments_piano::{PLUGIN_ID, PLUGIN_NAME, PianoPlugin};

pub struct Host;
pub struct HostShared;
pub struct HostMainThread;
pub struct HostAudio;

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
}

pub fn load() -> (PluginEntry, PluginInstance<Host>) {
    let info = HostInfo::new("instruments-test", "", "", "").unwrap();
    let entry = PluginEntry::load_from_clack::<SinglePluginEntry<PianoPlugin>>(c"").unwrap();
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
        |_| HostShared,
        |_| HostMainThread,
        &entry,
        descriptor.id().unwrap(),
        &info,
    )
    .unwrap();
    (entry, instance)
}
