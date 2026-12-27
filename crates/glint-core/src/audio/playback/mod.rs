pub(crate) mod backing;
pub(crate) mod decoder;
pub(crate) mod source;

#[cfg(target_os = "android")]
mod android;

use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use rodio::{DeviceSinkBuilder, MixerDeviceSink};

use self::source::{AudioData, NO_SEEK, Playback, SWITCH_FADE_SECS, Shared, SourceCtl, Track};
use crate::audio::analyzer::Analyzer;
use crate::audio::eq::EqSettings;
use crate::audio::{AudioError, Event, LoadHint, PlaybackState};

const IDLE_RELEASE: Duration = Duration::from_secs(2);
const WATCHDOG_POLL: Duration = Duration::from_millis(600);

enum Cmd {
    Load {
        token: u64,
        audio: AudioData,
        hint: LoadHint,
        play: bool,
        start: Duration,
    },
    Enqueue {
        token: u64,
        audio: AudioData,
        hint: LoadHint,
    },
    Unqueue,
    Stop,
    Wake,
    #[cfg(not(target_os = "android"))]
    SetOutputDevice(Option<String>),
    #[cfg(target_os = "android")]
    RefreshOutput,
    SinkDied(u64),
    EnsureOutput,
    Shutdown,
}

#[derive(Default)]
struct ActiveStreams {
    current: Option<(u64, AudioData, LoadHint)>,
    next: Option<(u64, AudioData, LoadHint)>,
}

pub struct Engine {
    tx: Sender<Cmd>,
    shared: Arc<Shared>,
    analyzer: Mutex<Analyzer>,
    streams: Arc<Mutex<ActiveStreams>>,
    thread: Mutex<Option<JoinHandle<()>>>,
}

impl Engine {
    pub fn new(on_event: impl Fn(Event) + Send + Sync + 'static) -> Result<Engine, AudioError> {
        Self::new_with_device(None, on_event)
    }

    pub fn new_with_device(device_name: Option<String>, on_event: impl Fn(Event) + Send + Sync + 'static) -> Result<Engine, AudioError> {
        let shared = Arc::new(Shared::default());
        let streams = Arc::new(Mutex::new(ActiveStreams::default()));
        let (tx, rx) = mpsc::channel();
        let (ready_tx, ready_rx) = mpsc::sync_channel(1);
        let on_event: Arc<dyn Fn(Event) + Send + Sync> = Arc::new(on_event);
        let wake_tx = tx.clone();
        let thread = thread::Builder::new()
            .name("ym-audio".into())
            .spawn({
                let shared = shared.clone();
                let streams = streams.clone();
                move || run(device_name, rx, wake_tx, shared, streams, on_event, ready_tx)
            })
            .map_err(|e| AudioError::Device(e.to_string()))?;
        match ready_rx.recv_timeout(Duration::from_secs(4)) {
            Ok(Ok(())) => Ok(Engine { tx, shared, analyzer: Mutex::new(Analyzer::new()), streams, thread: Mutex::new(Some(thread)) }),
            Ok(Err(e)) => {
                let _ = thread.join();
                Err(e)
            }
            Err(RecvTimeoutError::Timeout) => Err(AudioError::Device("audio device initialization timed out".into())),
            Err(RecvTimeoutError::Disconnected) => {
                let _ = thread.join();
                Err(AudioError::Device("the audio thread stopped unexpectedly".into()))
            }
        }
    }

    fn send(&self, cmd: Cmd) {
        let _ = self.tx.send(cmd);
    }

    pub fn load(&self, token: u64, audio: impl Into<AudioData>, hint: LoadHint, play: bool, start: Duration) {
        let token = token.max(1);
        let audio = audio.into();
        {
            let mut st = self.streams.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((_, prev, _)) = st.current.replace((token, audio.clone(), hint.clone())) {
                prev.cancel();
            }
            if let Some((_, prev_next, _)) = st.next.take() {
                prev_next.cancel();
            }
        }
        self.shared.paused.store(!play, Ordering::Relaxed);
        self.send(Cmd::Load { token, audio, hint, play, start });
    }

    pub fn enqueue(&self, token: u64, audio: impl Into<AudioData>, hint: LoadHint) {
        let token = token.max(1);
        let audio = audio.into();
        {
            let mut st = self.streams.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((prev_tok, prev, _)) = st.next.replace((token, audio.clone(), hint.clone()))
                && self.shared.token.load(Ordering::Acquire) != prev_tok
            {
                prev.cancel();
            }
        }
        self.send(Cmd::Enqueue { token, audio, hint });
    }

    pub fn unqueue(&self) {
        {
            let mut st = self.streams.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((prev_tok, prev, _)) = st.next.take()
                && self.shared.token.load(Ordering::Acquire) != prev_tok
            {
                prev.cancel();
            }
        }
        self.send(Cmd::Unqueue);
    }

    pub fn stop(&self) {
        {
            let mut st = self.streams.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((_, prev, _)) = st.current.take() {
                prev.cancel();
            }
            if let Some((_, prev, _)) = st.next.take() {
                prev.cancel();
            }
        }
        self.send(Cmd::Stop);
    }

    #[cfg(target_os = "android")]
    pub fn refresh_output(&self) {
        self.send(Cmd::RefreshOutput);
    }

    pub fn ensure_output(&self) {
        self.send(Cmd::EnsureOutput);
    }

    pub fn set_paused(&self, paused: bool) {
        self.shared.paused.store(paused, Ordering::Relaxed);
        self.send(if paused { Cmd::Wake } else { Cmd::EnsureOutput });
    }

    pub fn play(&self) {
        self.set_paused(false);
    }

    pub fn pause(&self) {
        self.set_paused(true);
    }

    pub fn seek(&self, to: Duration) {
        let us = u64::try_from(to.as_micros()).unwrap_or(u64::MAX - 1).min(NO_SEEK - 1);
        self.shared.pos_us.store(us, Ordering::Relaxed);
        self.shared.seek_us.store(us, Ordering::Relaxed);
    }

    pub fn set_volume(&self, gain: f32) {
        let gain = if gain.is_finite() { gain.clamp(0.0, 1.5) } else { 1.0 };
        self.shared.volume.store(gain.to_bits(), Ordering::Relaxed);
    }

    pub fn volume(&self) -> f32 {
        f32::from_bits(self.shared.volume.load(Ordering::Relaxed))
    }

    pub fn set_eq(&self, settings: &EqSettings) {
        self.shared.eq.set(settings);
    }

    pub fn eq(&self) -> EqSettings {
        self.shared.eq.get()
    }

    pub fn set_track_gain(&self, gain: f32) {
        let gain = if gain.is_finite() { gain.clamp(0.25, 2.0) } else { 1.0 };
        self.shared.track_gain.store(gain.to_bits(), Ordering::Relaxed);
    }

    pub fn set_next_track_gain(&self, gain: f32) {
        let gain = if gain.is_finite() { gain.clamp(0.25, 2.0) } else { 1.0 };
        self.shared.next_track_gain.store(gain.to_bits(), Ordering::Relaxed);
    }

    pub fn set_crossfade(&self, secs: u8) {
        self.shared.crossfade_secs.store(u32::from(secs.min(12)), Ordering::Relaxed);
    }

    #[cfg(not(target_os = "android"))]
    pub fn set_output_device(&self, name: Option<String>) {
        self.send(Cmd::SetOutputDevice(name));
    }

    pub fn state(&self) -> PlaybackState {
        let token = self.shared.token.load(Ordering::Acquire);
        let duration = self.shared.dur_us.load(Ordering::Relaxed);
        PlaybackState {
            token: (token != 0).then_some(token),
            paused: self.shared.paused.load(Ordering::Relaxed),
            position: Duration::from_micros(self.shared.pos_us.load(Ordering::Relaxed)),
            duration: (duration != 0).then(|| Duration::from_micros(duration)),
        }
    }

    pub fn is_playing(&self) -> bool {
        let s = self.state();
        s.token.is_some() && !s.paused
    }

    pub fn spectrum(&self, out: &mut [f32]) {
        let playing = self.is_playing();
        self.analyzer.lock().unwrap_or_else(PoisonError::into_inner).bands(&self.shared.tap, playing, out);
    }

    pub fn tone(&self) -> crate::audio::Tone {
        self.analyzer.lock().unwrap_or_else(PoisonError::into_inner).tone()
    }

    pub fn drive(&self) -> crate::audio::Drive {
        self.analyzer.lock().unwrap_or_else(PoisonError::into_inner).drive()
    }

    pub fn level(&self) -> f32 {
        self.analyzer.lock().unwrap_or_else(PoisonError::into_inner).level()
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        {
            let mut st = self.streams.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((_, prev, _)) = st.current.take() {
                prev.cancel();
            }
            if let Some((_, prev, _)) = st.next.take() {
                prev.cancel();
            }
        }
        self.send(Cmd::Shutdown);
        if let Some(t) = self.thread.lock().unwrap_or_else(PoisonError::into_inner).take() {
            let _ = t.join();
        }
    }
}

struct Live {
    #[cfg(target_os = "android")]
    route: android::Route,
    ctl: Arc<SourceCtl>,
    token: u64,
    seen_joins: u32,
}

pub fn list_output_devices() -> Vec<String> {
    #[cfg(target_os = "android")]
    {
        Vec::new()
    }
    #[cfg(not(target_os = "android"))]
    {
        use rodio::cpal::traits::{DeviceTrait, HostTrait};
        let host = rodio::cpal::default_host();
        let Ok(devices) = host.output_devices() else {
            return Vec::new();
        };
        let mut names = Vec::new();
        for dev in devices {
            if let Ok(desc) = dev.description() {
                let name = desc.name().to_owned();
                if !name.is_empty() && !names.contains(&name) {
                    names.push(name);
                }
            }
        }
        names
    }
}

fn open_sink(device_name: Option<&str>, callback: impl FnMut(rodio::CpalError) + Clone + Send + 'static) -> Result<MixerDeviceSink, AudioError> {
    use rodio::cpal::traits::{DeviceTrait, HostTrait};
    let device_err = |e: &dyn std::fmt::Display| AudioError::Device(e.to_string());
    let chosen = device_name.and_then(|wanted| rodio::cpal::default_host().output_devices().ok()?.find(|d| d.description().ok().is_some_and(|desc| desc.name() == wanted)));
    let builder = match chosen {
        Some(dev) => DeviceSinkBuilder::from_device(dev).or_else(|_| DeviceSinkBuilder::from_default_device()),
        None => DeviceSinkBuilder::from_default_device(),
    }
    .map_err(|e| device_err(&e))?;
    #[cfg(target_os = "android")]
    let builder = builder.with_buffer_size(rodio::cpal::BufferSize::Default);
    let builder = builder.with_error_callback(callback);
    let mut sink = builder.open_sink_or_fallback().map_err(|e| device_err(&e))?;
    sink.log_on_drop(false);
    Ok(sink)
}

fn start_playback(sink: &MixerDeviceSink, wake: &Arc<dyn Fn() + Send + Sync>, shared: &Arc<Shared>, live: &mut Option<Live>, track: Track, start: Duration, _play: bool) {
    let old = live.take();
    shared.seek_us.store(NO_SEEK, Ordering::Relaxed);
    shared.tap.clear();
    shared.token.store(track.token, Ordering::Release);
    shared.dur_us.store(track.duration.map_or(0, |d| d.as_micros() as u64), Ordering::Relaxed);
    let (token, ctl) = (track.token, Arc::new(SourceCtl::new(wake.clone())));
    let playback = Playback::new(track, ctl.clone(), shared.clone(), start, SWITCH_FADE_SECS);
    #[cfg(target_os = "android")]
    let route = android::attach(sink, Box::new(playback));
    #[cfg(not(target_os = "android"))]
    sink.mixer().add(playback);
    if let Some(old) = old {
        old.ctl.stop_with_fade(SWITCH_FADE_SECS);
    }
    *live = Some(Live {
        #[cfg(target_os = "android")]
        route,
        ctl,
        token,
        seen_joins: 0,
    });
}

fn restore_live(
    sink: &MixerDeviceSink,
    wake: &Arc<dyn Fn() + Send + Sync>,
    shared: &Arc<Shared>,
    streams: &Arc<Mutex<ActiveStreams>>,
    live: &mut Option<Live>,
    play: bool,
    emit: &impl Fn(Event),
) -> bool {
    let pos = Duration::from_micros(shared.pos_us.load(Ordering::Relaxed));
    let (cur, next) = {
        let st = streams.lock().unwrap_or_else(PoisonError::into_inner);
        (st.current.clone(), st.next.clone())
    };
    let Some((tok, audio, hint)) = cur else {
        shared.token.store(0, Ordering::Release);
        return false;
    };
    if audio.is_cancelled() {
        shared.token.store(0, Ordering::Release);
        return false;
    }
    let check = audio.clone();
    match Track::open(tok, audio, &hint, pos) {
        Ok(track) => {
            start_playback(sink, wake, shared, live, track, pos, play);
            if let Some((ntok, naudio, nhint)) = next
                && !naudio.is_cancelled()
                && let Some(l) = live.as_ref()
                && let Ok(ntrack) = Track::open(ntok, naudio, &nhint, Duration::ZERO)
            {
                *l.ctl.lock_next() = Some(ntrack);
            }
            true
        }
        Err(_) if check.is_cancelled() => {
            shared.token.store(0, Ordering::Release);
            false
        }
        Err(e) => {
            shared.token.store(0, Ordering::Release);
            emit(Event::Error { token: tok, message: e.to_string() });
            false
        }
    }
}

fn load_paused_metadata(token: u64, audio: AudioData, hint: &LoadHint, start: Duration, shared: &Arc<Shared>, live: &mut Option<Live>, emit: &impl Fn(Event)) {
    if let Some(old) = live.take() {
        old.ctl.stop_with_fade(0.0);
    }
    shared.paused.store(true, Ordering::Relaxed);
    shared.seek_us.store(NO_SEEK, Ordering::Relaxed);
    shared.tap.clear();
    shared.token.store(token, Ordering::Release);
    shared.pos_us.store(start.as_micros() as u64, Ordering::Relaxed);
    let check = audio.clone();
    match Track::open_sync(token, audio, hint) {
        Ok(track) => {
            shared.dur_us.store(track.duration.map_or(0, |d| d.as_micros() as u64), Ordering::Relaxed);
        }
        Err(_) if check.is_cancelled() => {}
        Err(e) => {
            shared.token.store(0, Ordering::Release);
            shared.pos_us.store(0, Ordering::Relaxed);
            emit(Event::Error { token, message: e.to_string() });
        }
    }
}

#[cfg(not(target_os = "android"))]
fn open_desktop(dev: Option<&str>, tx: Sender<Cmd>, generation: u64) -> Result<MixerDeviceSink, AudioError> {
    use std::sync::atomic::AtomicBool;
    let reported = Arc::new(AtomicBool::new(false));
    open_sink(dev, move |err: rodio::CpalError| {
        if matches!(err.kind(), rodio::CpalErrorKind::Xrun | rodio::CpalErrorKind::RealtimeDenied | rodio::CpalErrorKind::DeviceChanged) {
            return;
        }
        if !reported.swap(true, Ordering::Relaxed) {
            let _ = tx.send(Cmd::SinkDied(generation));
        }
    })
}

fn run(
    device_name: Option<String>,
    rx: mpsc::Receiver<Cmd>,
    wake_tx: Sender<Cmd>,
    shared: Arc<Shared>,
    streams: Arc<Mutex<ActiveStreams>>,
    on_event: Arc<dyn Fn(Event) + Send + Sync>,
    ready: mpsc::SyncSender<Result<(), AudioError>>,
) {
    #[cfg(target_os = "android")]
    let _ = device_name;
    #[cfg(not(target_os = "android"))]
    let mut current_device = device_name;
    #[cfg(target_os = "android")]
    let mut output = match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| android::Output::new(wake_tx.clone()))) {
        Ok(Ok(sink)) => sink,
        Ok(Err(e)) => {
            let _ = ready.send(Err(e));
            return;
        }
        Err(payload) => {
            let msg =
                payload.downcast_ref::<&str>().map(|s| (*s).to_owned()).or_else(|| payload.downcast_ref::<String>().cloned()).unwrap_or_else(|| "panic in audio init".to_owned());
            let _ = ready.send(Err(AudioError::Device(format!("audio init panic: {msg}"))));
            return;
        }
    };
    #[cfg(not(target_os = "android"))]
    let mut generation: u64 = 1;
    #[cfg(not(target_os = "android"))]
    let mut output: Option<MixerDeviceSink> = match open_desktop(current_device.as_deref(), wake_tx.clone(), 0) {
        Ok(sink) => {
            drop(sink);
            None
        }
        Err(e) => {
            let _ = ready.send(Err(e));
            return;
        }
    };
    if ready.send(Ok(())).is_err() {
        return;
    }
    let emit = |e: Event| on_event(e);
    let wake_cmd_tx = wake_tx.clone();
    let wake: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
        let _ = wake_cmd_tx.send(Cmd::Wake);
    });
    let mut live: Option<Live> = None;
    #[cfg(not(target_os = "android"))]
    let mut paused_since: Option<std::time::Instant> = None;
    #[cfg(not(target_os = "android"))]
    let mut reopen_deadline: Option<std::time::Instant> = None;
    #[cfg(not(target_os = "android"))]
    let mut reopen_failures: usize = 0;
    #[cfg(not(target_os = "android"))]
    let mut last_callbacks: u64 = 0;
    #[cfg(not(target_os = "android"))]
    let mut stall_ticks: u8 = 0;
    #[cfg(not(target_os = "android"))]
    const REOPEN_DELAYS_MS: [u64; 4] = [200, 500, 1000, 2000];

    loop {
        #[cfg(target_os = "android")]
        let Some(cmd) = output.receive(&rx, &mut live, &shared, &streams, &wake, &emit) else { break };
        #[cfg(not(target_os = "android"))]
        let cmd = if let Some(deadline) = reopen_deadline {
            let wait = deadline.saturating_duration_since(std::time::Instant::now());
            match rx.recv_timeout(wait) {
                Ok(c) => c,
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    reopen_deadline = None;
                    if !shared.paused.load(Ordering::Relaxed) {
                        generation = generation.wrapping_add(1);
                        if let Some(old) = live.take() {
                            old.ctl.stop_with_fade(0.0);
                        }
                        output = None;
                        match open_desktop(current_device.as_deref(), wake_tx.clone(), generation) {
                            Ok(new_sink) => {
                                reopen_failures = 0;
                                last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                                stall_ticks = 0;
                                restore_live(&new_sink, &wake, &shared, &streams, &mut live, true, &emit);
                                output = Some(new_sink);
                            }
                            Err(e) => {
                                if let Some(&delay) = REOPEN_DELAYS_MS.get(reopen_failures) {
                                    reopen_deadline = Some(std::time::Instant::now() + Duration::from_millis(delay));
                                    reopen_failures += 1;
                                } else {
                                    emit(Event::DeviceError(e.to_string()));
                                }
                            }
                        }
                    }
                    continue;
                }
            }
        } else if output.is_some() && (live.is_none() || shared.paused.load(Ordering::Relaxed)) {
            let since = *paused_since.get_or_insert_with(std::time::Instant::now);
            let wait = IDLE_RELEASE.saturating_sub(since.elapsed());
            if wait.is_zero() {
                generation = generation.wrapping_add(1);
                if let Some(old) = live.take() {
                    old.ctl.stop_with_fade(0.0);
                }
                output = None;
                paused_since = None;
                stall_ticks = 0;
                continue;
            }
            match rx.recv_timeout(wait) {
                Ok(c) => c,
                Err(RecvTimeoutError::Timeout) => {
                    if output.is_some() && (live.is_none() || shared.paused.load(Ordering::Relaxed)) {
                        generation = generation.wrapping_add(1);
                        if let Some(old) = live.take() {
                            old.ctl.stop_with_fade(0.0);
                        }
                        output = None;
                        paused_since = None;
                        stall_ticks = 0;
                    }
                    continue;
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        } else if output.is_some() && live.is_some() && !shared.paused.load(Ordering::Relaxed) {
            paused_since = None;
            match rx.recv_timeout(WATCHDOG_POLL) {
                Ok(c) => c,
                Err(RecvTimeoutError::Disconnected) => break,
                Err(RecvTimeoutError::Timeout) => {
                    if output.is_some() && live.is_some() && !shared.paused.load(Ordering::Relaxed) {
                        let cb = shared.callbacks.load(Ordering::Relaxed);
                        if cb != last_callbacks {
                            last_callbacks = cb;
                            stall_ticks = 0;
                        } else {
                            stall_ticks = stall_ticks.saturating_add(1);
                            if stall_ticks >= 2 {
                                stall_ticks = 0;
                                reopen_failures = 0;
                                generation = generation.wrapping_add(1);
                                if let Some(old) = live.take() {
                                    old.ctl.stop_with_fade(0.0);
                                }
                                output = None;
                                reopen_deadline = Some(std::time::Instant::now());
                            }
                        }
                    }
                    continue;
                }
            }
        } else {
            paused_since = None;
            stall_ticks = 0;
            let Ok(c) = rx.recv() else { break };
            c
        };

        #[cfg(not(target_os = "android"))]
        match cmd {
            Cmd::SinkDied(id) if id != generation => continue,
            Cmd::SinkDied(_) => {
                generation = generation.wrapping_add(1);
                if let Some(old) = live.take() {
                    old.ctl.stop_with_fade(0.0);
                }
                output = None;
                paused_since = None;
                stall_ticks = 0;
                if !shared.paused.load(Ordering::Relaxed) {
                    reopen_failures = 0;
                    reopen_deadline = Some(std::time::Instant::now() + Duration::from_millis(200));
                }
                continue;
            }
            Cmd::SetOutputDevice(name) => {
                current_device = name;
                let was_paused = shared.paused.load(Ordering::Relaxed);
                generation = generation.wrapping_add(1);
                reopen_deadline = None;
                reopen_failures = 0;
                paused_since = None;
                stall_ticks = 0;
                if let Some(old) = live.take() {
                    old.ctl.stop_with_fade(0.012);
                }
                output = None;
                if was_paused {
                    if let Err(e) = open_desktop(current_device.as_deref(), wake_tx.clone(), generation) {
                        emit(Event::DeviceError(e.to_string()));
                    } else {
                        generation = generation.wrapping_add(1);
                    }
                } else {
                    match open_desktop(current_device.as_deref(), wake_tx.clone(), generation) {
                        Ok(new_sink) => {
                            last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                            restore_live(&new_sink, &wake, &shared, &streams, &mut live, true, &emit);
                            output = Some(new_sink);
                        }
                        Err(e) => emit(Event::DeviceError(e.to_string())),
                    }
                }
                continue;
            }
            Cmd::EnsureOutput => {
                let want_play = !shared.paused.load(Ordering::Relaxed);
                if want_play {
                    paused_since = None;
                    if output.is_none() || reopen_deadline.is_some() || reopen_failures > 0 {
                        reopen_deadline = None;
                        reopen_failures = 0;
                        generation = generation.wrapping_add(1);
                        if let Some(old) = live.take() {
                            old.ctl.stop_with_fade(0.0);
                        }
                        output = None;
                        match open_desktop(current_device.as_deref(), wake_tx.clone(), generation) {
                            Ok(new_sink) => {
                                last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                                stall_ticks = 0;
                                restore_live(&new_sink, &wake, &shared, &streams, &mut live, true, &emit);
                                output = Some(new_sink);
                            }
                            Err(e) => {
                                emit(Event::DeviceError(e.to_string()));
                            }
                        }
                    } else if live.is_none() {
                        if let Some(sink) = output.as_ref() {
                            last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                            stall_ticks = 0;
                            restore_live(sink, &wake, &shared, &streams, &mut live, true, &emit);
                        }
                    } else {
                        last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                        stall_ticks = 1;
                    }
                }
                continue;
            }
            Cmd::Load { token, audio, hint, play, start } => {
                if audio.is_cancelled() {
                    continue;
                }
                let want_play = play && !shared.paused.load(Ordering::Relaxed);
                if !want_play {
                    generation = generation.wrapping_add(1);
                    reopen_deadline = None;
                    reopen_failures = 0;
                    paused_since = None;
                    stall_ticks = 0;
                    load_paused_metadata(token, audio, &hint, start, &shared, &mut live, &emit);
                    output = None;
                    continue;
                }
                reopen_deadline = None;
                reopen_failures = 0;
                paused_since = None;
                if output.is_none() {
                    generation = generation.wrapping_add(1);
                    match open_desktop(current_device.as_deref(), wake_tx.clone(), generation) {
                        Ok(new_sink) => {
                            last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                            stall_ticks = 0;
                            output = Some(new_sink);
                        }
                        Err(e) => {
                            emit(Event::DeviceError(e.to_string()));
                            emit(Event::Error { token, message: e.to_string() });
                            continue;
                        }
                    }
                }
                let check = audio.clone();
                match Track::open(token, audio, &hint, start) {
                    Ok(track) => {
                        if let Some(sink) = output.as_ref() {
                            last_callbacks = shared.callbacks.load(Ordering::Relaxed);
                            stall_ticks = 0;
                            start_playback(sink, &wake, &shared, &mut live, track, start, true);
                        }
                    }
                    Err(_) if check.is_cancelled() => {}
                    Err(e) => {
                        if let Some(old) = live.take() {
                            old.ctl.stop_with_fade(0.012);
                        }
                        shared.token.store(0, Ordering::Release);
                        shared.pos_us.store(0, Ordering::Relaxed);
                        emit(Event::Error { token, message: e.to_string() });
                    }
                }
                continue;
            }
            other => {
                let mut drop_output = false;
                match other {
                    Cmd::Shutdown => break,
                    Cmd::Wake => {}
                    Cmd::Enqueue { token, audio, hint } => {
                        if audio.is_cancelled() {
                            continue;
                        }
                        let check = audio.clone();
                        match &live {
                            None => {
                                let has_current = streams.lock().unwrap_or_else(PoisonError::into_inner).current.is_some();
                                if !has_current {
                                    emit(Event::Error { token, message: "nothing is playing to queue a track after".into() });
                                }
                            }
                            Some(l) => match Track::open(token, audio, &hint, Duration::ZERO) {
                                Ok(track) => *l.ctl.lock_next() = Some(track),
                                Err(_) if check.is_cancelled() => {}
                                Err(e) => emit(Event::Error { token, message: e.to_string() }),
                            },
                        }
                    }
                    Cmd::Unqueue => {
                        if let Some(l) = &live {
                            l.ctl.lock_next().take();
                        }
                    }
                    Cmd::Stop => {
                        if let Some(old) = live.take() {
                            old.ctl.stop_with_fade(0.012);
                            thread::sleep(Duration::from_millis(20));
                        }
                        shared.token.store(0, Ordering::Release);
                        shared.pos_us.store(0, Ordering::Relaxed);
                        drop_output = true;
                    }
                    Cmd::SetOutputDevice(_) | Cmd::EnsureOutput | Cmd::SinkDied(_) | Cmd::Load { .. } => unreachable!(),
                }
                if let Some(l) = live.as_mut() {
                    let joins = l.ctl.joins.load(Ordering::Acquire);
                    if joins != l.seen_joins {
                        l.seen_joins = joins;
                        l.token = shared.token.load(Ordering::Acquire);
                        {
                            let mut st = streams.lock().unwrap_or_else(PoisonError::into_inner);
                            if st.next.as_ref().is_some_and(|(t, _, _)| *t == l.token) {
                                st.current = st.next.take();
                            }
                        }
                        emit(Event::Advanced { token: l.token });
                    }
                    if l.ctl.finished.load(Ordering::Acquire) {
                        let ended = l.token;
                        let leftover = l.ctl.lock_next().take();
                        live = None;
                        match leftover {
                            Some(track) => {
                                let token = track.token;
                                let play = !shared.paused.load(Ordering::Relaxed);
                                {
                                    let mut st = streams.lock().unwrap_or_else(PoisonError::into_inner);
                                    if st.next.as_ref().is_some_and(|(t, _, _)| *t == token) {
                                        st.current = st.next.take();
                                    }
                                }
                                if let Some(sink) = output.as_ref() {
                                    start_playback(sink, &wake, &shared, &mut live, track, Duration::ZERO, play);
                                }
                                emit(Event::Advanced { token });
                            }
                            None => {
                                {
                                    let mut st = streams.lock().unwrap_or_else(PoisonError::into_inner);
                                    if st.current.as_ref().is_some_and(|(t, _, _)| *t == ended) {
                                        st.current = None;
                                    }
                                }
                                shared.token.store(0, Ordering::Release);
                                drop_output = true;
                                emit(Event::Ended { token: ended });
                            }
                        }
                    }
                }
                if drop_output {
                    generation = generation.wrapping_add(1);
                    reopen_deadline = None;
                    reopen_failures = 0;
                    output = None;
                    paused_since = None;
                    stall_ticks = 0;
                }
            }
        }

        #[cfg(target_os = "android")]
        {
            let mut park_output = false;
            match cmd {
                Cmd::RefreshOutput | Cmd::EnsureOutput | Cmd::SinkDied(_) => continue,
                Cmd::Shutdown => break,
                Cmd::Wake => {}
                Cmd::Load { token, audio, hint, play, start } => {
                    if audio.is_cancelled() {
                        continue;
                    }
                    let want_play = play && !shared.paused.load(Ordering::Relaxed);
                    if !want_play {
                        load_paused_metadata(token, audio, &hint, start, &shared, &mut live, &emit);
                        output.park();
                        continue;
                    }
                    if !output.ensure_open_for_load(&shared, &emit) {
                        emit(Event::Error { token, message: "failed to open audio output".into() });
                        continue;
                    }
                    let check = audio.clone();
                    match Track::open(token, audio, &hint, start) {
                        Ok(track) => {
                            if let Some(sink) = output.sink.as_ref() {
                                start_playback(sink, &wake, &shared, &mut live, track, start, true);
                            }
                        }
                        Err(_) if check.is_cancelled() => {}
                        Err(e) => {
                            if let Some(old) = live.take() {
                                old.ctl.stop_with_fade(0.012);
                            }
                            shared.token.store(0, Ordering::Release);
                            shared.pos_us.store(0, Ordering::Relaxed);
                            emit(Event::Error { token, message: e.to_string() });
                        }
                    }
                }
                Cmd::Enqueue { token, audio, hint } => {
                    if audio.is_cancelled() {
                        continue;
                    }
                    let check = audio.clone();
                    match &live {
                        None => {
                            let has_current = streams.lock().unwrap_or_else(PoisonError::into_inner).current.is_some();
                            if !has_current {
                                emit(Event::Error { token, message: "nothing is playing to queue a track after".into() });
                            }
                        }
                        Some(l) => match Track::open(token, audio, &hint, Duration::ZERO) {
                            Ok(track) => *l.ctl.lock_next() = Some(track),
                            Err(_) if check.is_cancelled() => {}
                            Err(e) => emit(Event::Error { token, message: e.to_string() }),
                        },
                    }
                }
                Cmd::Unqueue => {
                    if let Some(l) = &live {
                        l.ctl.lock_next().take();
                    }
                }
                Cmd::Stop => {
                    if let Some(old) = live.take() {
                        old.ctl.stop_with_fade(0.012);
                        thread::sleep(Duration::from_millis(20));
                    }
                    shared.token.store(0, Ordering::Release);
                    shared.pos_us.store(0, Ordering::Relaxed);
                    park_output = true;
                }
            }
            if let Some(l) = live.as_mut() {
                let joins = l.ctl.joins.load(Ordering::Acquire);
                if joins != l.seen_joins {
                    l.seen_joins = joins;
                    l.token = shared.token.load(Ordering::Acquire);
                    {
                        let mut st = streams.lock().unwrap_or_else(PoisonError::into_inner);
                        if st.next.as_ref().is_some_and(|(t, _, _)| *t == l.token) {
                            st.current = st.next.take();
                        }
                    }
                    emit(Event::Advanced { token: l.token });
                }
                if l.ctl.finished.load(Ordering::Acquire) {
                    let ended = l.token;
                    let leftover = l.ctl.lock_next().take();
                    live = None;
                    match leftover {
                        Some(track) => {
                            let token = track.token;
                            let play = !shared.paused.load(Ordering::Relaxed);
                            {
                                let mut st = streams.lock().unwrap_or_else(PoisonError::into_inner);
                                if st.next.as_ref().is_some_and(|(t, _, _)| *t == token) {
                                    st.current = st.next.take();
                                }
                            }
                            if let Some(sink) = output.sink.as_ref() {
                                start_playback(sink, &wake, &shared, &mut live, track, Duration::ZERO, play);
                            }
                            emit(Event::Advanced { token });
                        }
                        None => {
                            {
                                let mut st = streams.lock().unwrap_or_else(PoisonError::into_inner);
                                if st.current.as_ref().is_some_and(|(t, _, _)| *t == ended) {
                                    st.current = None;
                                }
                            }
                            shared.token.store(0, Ordering::Release);
                            park_output = true;
                            emit(Event::Ended { token: ended });
                        }
                    }
                }
            }
            if park_output {
                output.park();
            }
        }
    }

    if let Some(l) = live {
        l.ctl.stop_with_fade(0.012);
        thread::sleep(Duration::from_millis(40));
    }
    drop(output);
}
