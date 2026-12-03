//! Coefficient requests and exchange between the piano engine and its worker.

use std::io;
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rtrb::{Consumer, Producer, RingBuffer};

use super::coeffs::{CoeffSet, Settings};
use super::model::PianoModel;

const POLL_INTERVAL: Duration = Duration::from_millis(5);

/// A shared mailbox for recompute requests. Each control can be written independently by any
/// thread. The worker samples the latest values when the generation advances.
#[derive(Debug)]
pub struct SettingsRequests {
    sustain: AtomicU32,
    a4_hz: AtomicU32,
    tuning: AtomicUsize,
    stretch: AtomicU32,
    temperament: AtomicUsize,
    root: AtomicUsize,
    generation: AtomicUsize,
}

impl Default for SettingsRequests {
    fn default() -> Self {
        let settings = Settings::default();
        Self {
            sustain: AtomicU32::new(settings.sustain.to_bits()),
            a4_hz: AtomicU32::new(settings.a4_hz.to_bits()),
            tuning: AtomicUsize::new(settings.tuning),
            stretch: AtomicU32::new(settings.stretch.to_bits()),
            temperament: AtomicUsize::new(settings.temperament),
            root: AtomicUsize::new(settings.root),
            generation: AtomicUsize::new(0),
        }
    }
}

impl SettingsRequests {
    /// Latest requested values. Independent writes can be observed independently.
    pub fn settings(&self) -> Settings {
        Settings {
            sustain: f32::from_bits(self.sustain.load(Ordering::Relaxed)),
            a4_hz: f32::from_bits(self.a4_hz.load(Ordering::Relaxed)),
            tuning: self.tuning.load(Ordering::Relaxed),
            stretch: f32::from_bits(self.stretch.load(Ordering::Relaxed)),
            temperament: self.temperament.load(Ordering::Relaxed),
            root: self.root.load(Ordering::Relaxed),
        }
    }

    /// Requests all settings, for example when loading a saved state.
    pub fn request(&self, settings: Settings) {
        self.store_sustain(settings.sustain);
        self.store_a4_hz(settings.a4_hz);
        self.store_stretch(settings.stretch);
        self.tuning
            .store(settings.tuning.min(Settings::TUNING_MAX), Ordering::Relaxed);
        self.temperament.store(
            settings.temperament.min(Settings::TEMPERAMENT_MAX),
            Ordering::Relaxed,
        );
        self.root
            .store(settings.root.min(Settings::ROOT_MAX), Ordering::Relaxed);
        self.publish();
    }

    /// Requests a new free-decay multiplier.
    pub fn set_sustain(&self, sustain: f32) {
        self.store_sustain(sustain);
        self.publish();
    }

    /// Requests a new reference pitch.
    pub fn set_a4_hz(&self, a4_hz: f32) {
        self.store_a4_hz(a4_hz);
        self.publish();
    }

    pub fn set_tuning(&self, tuning: usize) {
        self.tuning
            .store(tuning.min(Settings::TUNING_MAX), Ordering::Relaxed);
        self.publish();
    }

    pub fn set_stretch(&self, stretch: f32) {
        self.store_stretch(stretch);
        self.publish();
    }

    pub fn set_temperament(&self, temperament: usize) {
        self.temperament.store(
            temperament.min(Settings::TEMPERAMENT_MAX),
            Ordering::Relaxed,
        );
        self.publish();
    }

    pub fn set_root(&self, root: usize) {
        self.root
            .store(root.min(Settings::ROOT_MAX), Ordering::Relaxed);
        self.publish();
    }

    fn store_stretch(&self, stretch: f32) {
        let stretch = if stretch.is_nan() {
            Settings::STRETCH_DEFAULT
        } else {
            stretch.clamp(Settings::STRETCH_MIN, Settings::STRETCH_MAX)
        };
        self.stretch.store(stretch.to_bits(), Ordering::Relaxed);
    }

    fn store_sustain(&self, sustain: f32) {
        let sustain = if sustain.is_nan() {
            Settings::SUSTAIN_DEFAULT
        } else {
            sustain.clamp(Settings::SUSTAIN_MIN, Settings::SUSTAIN_MAX)
        };
        self.sustain.store(sustain.to_bits(), Ordering::Relaxed);
    }

    fn store_a4_hz(&self, a4_hz: f32) {
        let a4_hz = if a4_hz.is_nan() {
            Settings::A4_DEFAULT
        } else {
            a4_hz.clamp(Settings::A4_MIN, Settings::A4_MAX)
        };
        self.a4_hz.store(a4_hz.to_bits(), Ordering::Relaxed);
    }

    fn publish(&self) {
        self.generation.fetch_add(1, Ordering::Release);
    }

    pub(super) fn generation(&self) -> usize {
        self.generation.load(Ordering::Acquire)
    }
}

/// The only part of the exchange touched by rendering.
#[derive(Debug)]
pub(super) struct AudioExchange {
    incoming: Consumer<Box<CoeffSet>>,
    retired: Producer<Box<CoeffSet>>,
}

impl AudioExchange {
    pub fn new() -> (Self, Producer<Box<CoeffSet>>, Consumer<Box<CoeffSet>>) {
        let (send_new, incoming) = RingBuffer::new(1);
        let (retired, receive_retired) = RingBuffer::new(2);
        (Self { incoming, retired }, send_new, receive_retired)
    }

    /// Swap once if both rings permit it. The audio thread owns the only retire producer, so
    /// after checking for space only the consumer can change availability, by making more room.
    pub fn swap(&mut self, current: &mut Box<CoeffSet>) -> bool {
        if self.retired.is_full() {
            return false;
        }
        let Ok(next) = self.incoming.pop() else {
            return false;
        };
        let old = std::mem::replace(current, next);
        self.retired.push(old).expect("retire slot reserved");
        true
    }
}

#[derive(Debug)]
pub(super) struct Worker {
    shutdown: Sender<Shutdown>,
    thread: JoinHandle<()>,
    #[cfg(test)]
    pub stats: Arc<WorkerStats>,
}

/// Transferred only after rendering ends. Giving the worker both audio endpoints lets it reclaim
/// the current set, any waiting set, and retired sets, including a set sent just before shutdown.
struct Shutdown {
    exchange: AudioExchange,
    current: Box<CoeffSet>,
}

impl Worker {
    pub fn start(
        model: Arc<PianoModel>,
        rate: f64,
        requests: Arc<SettingsRequests>,
        mut seen: usize,
        mut applied: Settings,
    ) -> io::Result<(Self, AudioExchange)> {
        let (exchange, mut incoming, mut retired) = AudioExchange::new();
        let (shutdown, quit) = mpsc::channel::<Shutdown>();
        #[cfg(test)]
        let stats = Arc::new(WorkerStats::default());
        #[cfg(test)]
        let thread_stats = Arc::clone(&stats);
        let thread = thread::Builder::new()
            .name("piano-coefficients".into())
            .spawn(move || {
                loop {
                    match quit.recv_timeout(POLL_INTERVAL) {
                        Ok(Shutdown {
                            mut exchange,
                            current,
                        }) => {
                            drop(current);
                            while let Ok(waiting) = exchange.incoming.pop() {
                                drop(waiting);
                            }
                            while let Ok(old) = retired.pop() {
                                drop(old);
                            }
                            return;
                        }
                        Err(RecvTimeoutError::Disconnected) => return,
                        Err(RecvTimeoutError::Timeout) => {}
                    }
                    while let Ok(old) = retired.pop() {
                        drop(old);
                    }
                    let generation = requests.generation();
                    if generation == seen || incoming.is_full() {
                        continue;
                    }
                    seen = generation;
                    let latest = requests.settings();
                    if latest == applied {
                        continue;
                    }
                    let next = Box::new(CoeffSet::new(&model, rate, &latest));
                    #[cfg(test)]
                    let next = {
                        let mut next = next;
                        thread_stats.built.fetch_add(1, Ordering::Relaxed);
                        next.drop_probe = Some(DropProbe {
                            stats: Arc::clone(&thread_stats),
                            worker: thread::current().id(),
                        });
                        next
                    };
                    incoming.push(next).expect("new coefficient slot reserved");
                    applied = latest;
                }
            })?;
        Ok((
            Self {
                shutdown,
                thread,
                #[cfg(test)]
                stats,
            },
            exchange,
        ))
    }

    pub fn stop(self, exchange: AudioExchange, current: Box<CoeffSet>) {
        let _ = self.shutdown.send(Shutdown { exchange, current });
        let _ = self.thread.join();
    }
}

#[cfg(test)]
#[derive(Debug, Default)]
pub(super) struct WorkerStats {
    pub built: AtomicUsize,
    pub freed: AtomicUsize,
    pub freed_elsewhere: AtomicUsize,
}

#[cfg(test)]
#[derive(Debug)]
pub(super) struct DropProbe {
    stats: Arc<WorkerStats>,
    worker: thread::ThreadId,
}

#[cfg(test)]
impl Drop for DropProbe {
    fn drop(&mut self) {
        self.stats.freed.fetch_add(1, Ordering::Relaxed);
        if thread::current().id() != self.worker {
            self.stats.freed_elsewhere.fetch_add(1, Ordering::Relaxed);
        }
    }
}
