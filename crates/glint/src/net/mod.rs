//! Everything that talks to the outside world lives behind [`Backend`]. Its methods are `async` and run on a private tokio runtime; the UI never
//! blocks on them, it hands over a closure that applies the result on the UI thread.

mod catalog;
mod playback;
mod stream;

use std::future::Future;
#[cfg(feature = "tooling")]
use std::sync::Arc;
use std::sync::LazyLock;

use tokio::sync::Semaphore;
use ym_api::{Client, RotorBatch};

#[cfg(feature = "tooling")]
use crate::fixtures::Catalog;

pub use stream::{AudioCodec, DownloadedAudioFile, StreamAudio, StreamQuality, sweep_temp_streams};
#[cfg(feature = "tooling")]
pub use stream::{fixture_max_quality, fixture_playing_quality};

pub type Result<T> = std::result::Result<T, ym_api::Error>;

/// The runtime every background job runs on.
static RT: LazyLock<tokio::runtime::Runtime> = LazyLock::new(|| {
    tokio::runtime::Builder::new_multi_thread()
        .worker_threads(2)
        .max_blocking_threads(4)
        .thread_stack_size(512 * 1024)
        .enable_all()
        .thread_name("glint-net")
        .build()
        .expect("tokio runtime")
});

pub fn runtime() -> &'static tokio::runtime::Runtime {
    &RT
}

pub fn spawn<T: Send + 'static>(fut: impl Future<Output = T> + Send + 'static) -> tokio::task::JoinHandle<T> {
    runtime().spawn(fut)
}

#[derive(Clone, Default)]
pub enum Backend {
    #[default]
    None,
    /// The made-up catalogue the headless scenes draw from.
    #[cfg(feature = "tooling")]
    Fixture(Arc<Catalog>),
    Live(Client),
}

static NET_LIMITER: LazyLock<Semaphore> = LazyLock::new(|| Semaphore::new(3));
static DECODE_LIMITER: LazyLock<Semaphore> = LazyLock::new(|| Semaphore::new(1));

pub(super) fn limiter() -> &'static Semaphore {
    &NET_LIMITER
}

/// Limits concurrent disk reads and image decodes so fast scrolling never floods weak CPUs or HDDs.
pub fn decode_limiter() -> &'static Semaphore {
    &DECODE_LIMITER
}

pub(super) fn no_session() -> ym_api::Error {
    ym_api::Error::Unauthorized
}

/// Result of fetching one batch of a Wave station or Rotor session.
pub struct WaveBatch {
    pub session: Option<String>,
    pub batch: RotorBatch,
}

pub(super) fn parse_hex_rgb(hex: &str) -> Option<[u8; 3]> {
    let hex = hex.trim().trim_start_matches('#');
    if hex.len() != 6 || !hex.is_ascii() {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([r, g, b])
}

/// The rotor station and seeds a wave id asks for (see [`Backend::wave`]).
pub(super) fn station_of(id: &str) -> (&str, &'static [&'static str]) {
    if id == "collection" {
        return ("user:onyourwave", &["settingDiversity:favorite"]);
    }
    if let Some(p) = ym_api::wave::preset(id) {
        return (p.station, p.seeds);
    }
    if id.split_once(':').is_some_and(|(ty, tag)| !ty.is_empty() && !tag.is_empty()) {
        return (id, &[]);
    }
    (ym_api::WAVE_PRESETS[0].station, ym_api::WAVE_PRESETS[0].seeds)
}

/// A short, human reason for a failed request, in the user's language.
pub fn describe(e: &ym_api::Error, lang: crate::i18n::Lang) -> &'static str {
    use crate::i18n::S;
    match e {
        ym_api::Error::Network(_) => S::Offline.get(lang),
        ym_api::Error::RegionRestricted => S::NotAvailable.get(lang),
        ym_api::Error::Unauthorized => S::TokenRejected.get(lang),
        _ => S::PlaybackFailed.get(lang),
    }
}
