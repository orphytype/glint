#![forbid(unsafe_code)]

mod dsp;
mod io;
mod playback;

use std::time::Duration;

pub use dsp::analyzer::Analyzer;
pub use dsp::drive::Drive;
pub use dsp::equalizer::{self as eq, BAND_HZ, BANDS, EqSettings, MAX_GAIN_DB, PRESETS};
pub use dsp::tone::{Tone, midi};
pub use dsp::waveform::waveform;
pub use io::cache::DiskCache;
pub use io::stream::{StreamBuf, StreamHandle, StreamWriter, set_stream_dir};
pub use playback::backing::AudioData;
pub use playback::{Engine, list_output_devices};

pub(crate) use dsp::{analyzer, drive, tone};
pub(crate) use io::stream;
pub(crate) use playback::source;

#[derive(Debug, thiserror::Error)]
pub enum AudioError {
    #[error("no audio output: {0}")]
    Device(String),
    #[error("cannot decode this audio: {0}")]
    Decode(String),
    #[error("unsupported audio: {0}")]
    Unsupported(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Event {
    Advanced { token: u64 },
    Ended { token: u64 },
    Error { token: u64, message: String },
    DeviceError(String),
}

#[derive(Debug, Clone, Default)]
pub struct LoadHint {
    pub ext: Option<String>,
    pub duration: Option<Duration>,
}

impl LoadHint {
    pub fn ext(mut self, ext: &str) -> Self {
        self.ext = Some(ext.to_owned());
        self
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = Some(duration);
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlaybackState {
    pub token: Option<u64>,
    pub paused: bool,
    pub position: Duration,
    pub duration: Option<Duration>,
}

pub fn probe_duration_ms(audio: impl Into<AudioData>, ext: &str) -> Option<u64> {
    let track = source::Track::open_sync(0, audio.into(), &LoadHint::default().ext(ext)).ok()?;
    track.duration.map(|d| d.as_millis() as u64)
}
