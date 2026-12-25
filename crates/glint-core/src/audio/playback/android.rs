use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError, TryLockError};
use std::time::{Duration, Instant};

use rodio::{ChannelCount, CpalErrorKind, MixerDeviceSink, SampleRate, Source};

use super::{ActiveStreams, AudioError, Cmd, Event, IDLE_RELEASE, Live, Playback, Shared, WATCHDOG_POLL, open_sink, restore_live};

pub(super) type Route = Arc<Mutex<Option<Box<Playback>>>>;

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
    sink.mixer().add(RoutedSource { route: route.clone(), channels, rate, samples: vec![0.0; 32 * usize::from(channels.get())].into_boxed_slice(), at: 0, len: 0 });
    route
}

impl Iterator for RoutedSource {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if self.at == self.len {
            let mut slot = match self.route.try_lock() {
                Ok(g) => g,
                Err(TryLockError::WouldBlock) => return Some(0.0),
                Err(TryLockError::Poisoned(p)) => p.into_inner(),
            };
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
    open_sink(None, move |err: rodio::CpalError| {
        if matches!(err.kind(), CpalErrorKind::Xrun | CpalErrorKind::RealtimeDenied | CpalErrorKind::DeviceChanged) {
            return;
        }
        if !reported.swap(true, Ordering::Relaxed) {
            let _ = tx.send(Cmd::SinkDied(generation));
        }
    })
}

pub(super) struct Output {
    pub sink: Option<MixerDeviceSink>,
    tx: Sender<Cmd>,
    generation: u64,
    deadline: Option<Instant>,
    failures: usize,
    paused_since: Option<Instant>,
    last_callbacks: u64,
    stall_ticks: u8,
}

impl Output {
    pub fn new(tx: Sender<Cmd>) -> Result<Self, AudioError> {
        let mut initial = open(tx.clone(), 0);
        for delay in [200, 400, 800] {
            if initial.is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(delay));
            initial = open(tx.clone(), 0);
        }
        let probe = initial?;
        drop(probe);
        Ok(Self { sink: None, tx, generation: 1, deadline: None, failures: 0, paused_since: None, last_callbacks: 0, stall_ticks: 0 })
    }

    pub fn park(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.deadline = None;
        self.failures = 0;
        self.paused_since = None;
        self.stall_ticks = 0;
        self.sink = None;
    }

    pub fn ensure_open_for_load(&mut self, shared: &Arc<Shared>, emit: &impl Fn(Event)) -> bool {
        self.paused_since = None;
        if self.sink.is_some() && self.failures == 0 && self.deadline.is_none() {
            return true;
        }
        self.deadline = None;
        self.generation = self.generation.wrapping_add(1);
        self.sink = None;
        match open(self.tx.clone(), self.generation) {
            Ok(sink) => {
                self.failures = 0;
                self.last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                self.stall_ticks = 0;
                self.sink = Some(sink);
                true
            }
            Err(err) => {
                emit(Event::DeviceError(err.to_string()));
                false
            }
        }
    }

    pub fn receive(
        &mut self,
        rx: &Receiver<Cmd>,
        live: &mut Option<Live>,
        shared: &Arc<Shared>,
        streams: &Arc<Mutex<ActiveStreams>>,
        wake: &Arc<dyn Fn() + Send + Sync>,
        emit: &impl Fn(Event),
    ) -> Option<Cmd> {
        loop {
            let paused = shared.paused.load(Ordering::Relaxed);
            let cmd = if let Some(deadline) = self.deadline {
                let wait = deadline.saturating_duration_since(Instant::now());
                match rx.recv_timeout(wait) {
                    Ok(cmd) => cmd,
                    Err(RecvTimeoutError::Disconnected) => return None,
                    Err(RecvTimeoutError::Timeout) => {
                        if paused {
                            self.park();
                        } else {
                            self.reopen(live, shared, streams, wake, emit);
                        }
                        continue;
                    }
                }
            } else if self.sink.is_some() && (live.is_none() || paused) {
                let since = *self.paused_since.get_or_insert_with(Instant::now);
                let wait = IDLE_RELEASE.saturating_sub(since.elapsed());
                if wait.is_zero() {
                    self.park();
                    continue;
                }
                match rx.recv_timeout(wait) {
                    Ok(cmd) => cmd,
                    Err(RecvTimeoutError::Disconnected) => return None,
                    Err(RecvTimeoutError::Timeout) => {
                        if self.sink.is_some() && (live.is_none() || shared.paused.load(Ordering::Relaxed)) {
                            self.park();
                        }
                        continue;
                    }
                }
            } else if self.sink.is_some() && live.is_some() && !paused {
                self.paused_since = None;
                match rx.recv_timeout(WATCHDOG_POLL) {
                    Ok(cmd) => cmd,
                    Err(RecvTimeoutError::Disconnected) => return None,
                    Err(RecvTimeoutError::Timeout) => {
                        if !shared.paused.load(Ordering::Relaxed) && self.sink.is_some() && live.is_some() {
                            let cb = shared.callbacks.load(Ordering::Relaxed);
                            if cb != self.last_callbacks {
                                self.last_callbacks = cb;
                                self.stall_ticks = 0;
                            } else {
                                self.stall_ticks = self.stall_ticks.saturating_add(1);
                                if self.stall_ticks >= 2 {
                                    self.stall_ticks = 0;
                                    self.failures = 0;
                                    self.reopen(live, shared, streams, wake, emit);
                                }
                            }
                        }
                        continue;
                    }
                }
            } else {
                self.paused_since = None;
                self.stall_ticks = 0;
                rx.recv().ok()?
            };

            match cmd {
                Cmd::SinkDied(id) if id != self.generation => continue,
                Cmd::SinkDied(_) => {
                    if shared.paused.load(Ordering::Relaxed) || live.is_none() {
                        self.park();
                    } else {
                        self.failures = 0;
                        self.deadline = Some(Instant::now() + Duration::from_millis(200));
                    }
                }
                Cmd::RefreshOutput => {
                    if shared.paused.load(Ordering::Relaxed) || live.is_none() {
                        self.park();
                    } else {
                        self.failures = 0;
                        self.deadline = Some(Instant::now() + Duration::from_millis(250));
                    }
                }
                Cmd::EnsureOutput => {
                    if !shared.paused.load(Ordering::Relaxed) {
                        self.paused_since = None;
                        if self.sink.is_none() || self.failures > 0 || self.deadline.is_some() {
                            self.failures = 0;
                            self.reopen(live, shared, streams, wake, emit);
                        } else if live.is_none() {
                            if let Some(sink) = self.sink.as_ref() {
                                restore_live(sink, wake, shared, streams, live, true, emit);
                            }
                        } else {
                            self.last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                            self.stall_ticks = 1;
                        }
                    }
                }
                other => return Some(other),
            }
        }
    }

    fn reopen(&mut self, live: &mut Option<Live>, shared: &Arc<Shared>, streams: &Arc<Mutex<ActiveStreams>>, wake: &Arc<dyn Fn() + Send + Sync>, emit: &impl Fn(Event)) {
        const DELAYS_MS: [u64; 4] = [200, 500, 1000, 2000];
        self.deadline = None;
        let parked = live.as_mut().and_then(|l| l.route.lock().unwrap_or_else(PoisonError::into_inner).take());
        self.generation = self.generation.wrapping_add(1);
        self.sink = None;
        match open(self.tx.clone(), self.generation) {
            Ok(sink) => {
                self.failures = 0;
                self.last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                self.stall_ticks = 0;
                if let (Some(l), Some(mut playback)) = (live.as_mut(), parked) {
                    if !l.ctl.finished.load(Ordering::Acquire) {
                        playback.restart_output();
                        l.route = attach(&sink, playback);
                    }
                } else if live.is_none() && !shared.paused.load(Ordering::Relaxed) {
                    restore_live(&sink, wake, shared, streams, live, true, emit);
                }
                self.sink = Some(sink);
            }
            Err(err) => {
                if let (Some(l), Some(playback)) = (live.as_mut(), parked) {
                    *l.route.lock().unwrap_or_else(PoisonError::into_inner) = Some(playback);
                }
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
