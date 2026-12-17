//! AAudio streams can be invalidated while Android negotiates a Bluetooth route.
//! Only the engine thread opens or closes streams. The decoder survives the switch.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rodio::{ChannelCount, CpalErrorKind, MixerDeviceSink, SampleRate, Source};

use super::{AudioError, Cmd, Event, Live, Playback, open_sink};

pub(super) type Route = Arc<Mutex<Option<Box<Playback>>>>;

// Pull small blocks of whole frames. Only the engine can take the decoder, and only
// between blocks. A retired mixer can never read a sample from the new route.
struct RoutedSource {
    route: Route,
    channels: ChannelCount,
    rate: SampleRate,
    samples: Box<[f32]>,
    at: usize,
    len: usize,
}

pub(super) fn attach(sink: &MixerDeviceSink, playback: Box<Playback>) -> Route {
    let channels = playback.channels();
    let rate = playback.sample_rate();
    let route = Arc::new(Mutex::new(Some(playback)));
    sink.mixer().add(RoutedSource {
        route: route.clone(),
        channels,
        rate,
        samples: vec![0.0; 32 * usize::from(channels.get())].into_boxed_slice(),
        at: 0,
        len: 0,
    });
    route
}

impl Iterator for RoutedSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.at == self.len {
            // Contention means this mixer is being detached. Never wait in the callback.
            let mut slot = self.route.try_lock().ok()?;
            let playback = slot.as_mut()?;
            self.at = 0;
            self.len = 0;
            for sample in &mut self.samples {
                let Some(value) = playback.next() else { break };
                *sample = value;
                self.len += 1;
            }
            if self.len == 0 {
                return None;
            }
        }
        let value = self.samples[self.at];
        self.at += 1;
        Some(value)
    }
}

impl Source for RoutedSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        self.channels
    }

    fn sample_rate(&self) -> SampleRate {
        self.rate
    }

    fn total_duration(&self) -> Option<Duration> {
        None
    }
}

fn open(tx: Sender<Cmd>, generation: u64) -> Result<MixerDeviceSink, AudioError> {
    let reported = Arc::new(AtomicBool::new(false));
    open_sink(move |err| {
        if matches!(err.kind(), CpalErrorKind::Xrun | CpalErrorKind::RealtimeDenied | CpalErrorKind::DeviceChanged) {
            return;
        }
        if !reported.swap(true, Ordering::Relaxed) {
            let _ = tx.send(Cmd::SinkDied(generation));
        }
    })
}

pub(super) struct Output {
    pub sink: MixerDeviceSink,
    tx: Sender<Cmd>,
    generation: u64,
    deadline: Option<Instant>,
    failures: usize,
}

impl Output {
    pub fn new(tx: Sender<Cmd>) -> Result<Self, AudioError> {
        // A first Play can coincide with the initial route change, before a media
        // service exists. Stay within Engine::new's four second startup budget.
        let mut initial = open(tx.clone(), 0);
        for delay in [200, 400, 800] {
            if initial.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(delay));
            initial = open(tx.clone(), 0);
        }
        let sink = initial?;
        Ok(Self { sink, tx, generation: 0, deadline: None, failures: 0 })
    }

    // Wait for a quiet interval after a burst of add/remove events. Keep accepting
    // Stop, Load and Shutdown while the route settles. No timer during normal playback.
    pub fn receive(&mut self, rx: &Receiver<Cmd>, live: &mut Option<Live>, emit: &impl Fn(Event)) -> Option<Cmd> {
        loop {
            let cmd = if let Some(deadline) = self.deadline {
                let wait = deadline.saturating_duration_since(Instant::now());
                match rx.recv_timeout(wait) {
                    Ok(cmd) => cmd,
                    Err(RecvTimeoutError::Disconnected) => return None,
                    Err(RecvTimeoutError::Timeout) => {
                        self.reopen(live, emit);
                        continue;
                    }
                }
            } else {
                rx.recv().ok()?
            };
            match cmd {
                Cmd::SinkDied(id) if id != self.generation => continue,
                Cmd::SinkDied(_) | Cmd::RefreshOutput => {
                    self.failures = 0;
                    self.deadline = Some(Instant::now() + Duration::from_millis(300));
                }
                Cmd::EnsureOutput => {
                    if self.failures > 0 && self.deadline.is_none() {
                        self.failures = 0;
                        self.deadline = Some(Instant::now());
                    }
                }
                other => return Some(other),
            }
        }
    }

    fn reopen(&mut self, live: &mut Option<Live>, emit: &impl Fn(Event)) {
        const DELAYS_MS: [u64; 4] = [250, 500, 1000, 2000];
        self.deadline = None;
        let next = self.generation.wrapping_add(1);
        // Keep the old mixer intact if opening a replacement fails.
        match open(self.tx.clone(), next) {
            Ok(sink) => {
                self.generation = next;
                self.failures = 0;
                if let Some(l) = live {
                    let playback = l.route.lock().unwrap_or_else(PoisonError::into_inner).take();
                    if let Some(mut playback) = playback
                        && !l.ctl.finished.load(Ordering::Acquire)
                    {
                        playback.restart_output();
                        l.route = attach(&sink, playback);
                    }
                }
                self.sink = sink;
            }
            Err(err) => {
                if let Some(&delay) = DELAYS_MS.get(self.failures) {
                    self.deadline = Some(Instant::now() + Duration::from_millis(delay));
                    self.failures += 1;
                } else {
                    emit(Event::DeviceError(err.to_string()));
                }
            }
        }
    }
}
