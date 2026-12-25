mod catalog;
mod playback;
mod stream;

use std::future::Future;
#[cfg(feature = "tooling")]
use std::sync::Arc;
use std::sync::LazyLock;

use crate::api::{Client, RotorBatch};
use tokio::sync::Semaphore;

#[cfg(feature = "tooling")]
use crate::fixtures::Catalog;

pub use stream::{AudioCodec, DownloadedAudioFile, StreamAudio, StreamQuality, sweep_temp_streams};
#[cfg(feature = "tooling")]
pub use stream::{fixture_max_quality, fixture_playing_quality};

pub type Result<T> = std::result::Result<T, crate::api::Error>;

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
    #[cfg(feature = "tooling")]
    Fixture(Arc<Catalog>),
    Live(Client),
}

static NET_LIMITER: LazyLock<Semaphore> = LazyLock::new(|| Semaphore::new(3));
static DECODE_LIMITER: LazyLock<Semaphore> = LazyLock::new(|| Semaphore::new(1));

pub(super) fn limiter() -> &'static Semaphore {
    &NET_LIMITER
}

pub fn decode_limiter() -> &'static Semaphore {
    &DECODE_LIMITER
}

pub(super) fn no_session() -> crate::api::Error {
    crate::api::Error::Unauthorized
}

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

pub(super) fn station_of(id: &str) -> (&str, &'static [&'static str]) {
    if id == "collection" {
        return ("user:onyourwave", &["settingDiversity:favorite"]);
    }
    if let Some(p) = crate::api::wave::preset(id) {
        return (p.station, p.seeds);
    }
    if id.split_once(':').is_some_and(|(ty, tag)| !ty.is_empty() && !tag.is_empty()) {
        return (id, &[]);
    }
    (crate::api::WAVE_PRESETS[0].station, crate::api::WAVE_PRESETS[0].seeds)
}

#[expect(clippy::too_many_arguments, reason = "optional endpoint, form/api keys, and metadata fields for holiday submission")]
pub async fn submit_santa_note(endpoint: &str, api_key: &str, form_field: &str, version: &str, platform: &str, lang: &str, message: &str, formatted: &str) -> bool {
    let Ok(client) = reqwest::Client::builder().timeout(std::time::Duration::from_secs(12)).build() else {
        return false;
    };
    let resp = if endpoint.contains("docs.google.com/forms") && !form_field.is_empty() {
        client.post(endpoint).form(&[(form_field, formatted)]).send().await
    } else if !api_key.is_empty() {
        let target = if endpoint.is_empty() { "https://api.web3forms.com/submit" } else { endpoint };
        let payload = serde_json::json!({
            "access_key": api_key,
            "subject": format!("Glint v{version} — Letter to Santa"),
            "from_name": format!("Glint {version} ({platform})"),
            "message": formatted,
        });
        client.post(target).json(&payload).send().await
    } else {
        let payload = serde_json::json!({
            "subject": format!("Glint v{version} — Letter to Santa"),
            "version": version,
            "platform": platform,
            "lang": lang,
            "message": message,
        });
        client.post(endpoint).json(&payload).send().await
    };
    resp.is_ok_and(|r| r.status().is_success() || r.status().is_redirection())
}
