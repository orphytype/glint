pub use glint_core::network::*;

use crate::art::{self, Decoded};
#[cfg(feature = "tooling")]
use crate::fixtures;

pub async fn decode_image(backend: &Backend, url: &str, max_side: u32) -> Option<Decoded> {
    let max_side = max_side.min(art::COVER_LG);
    #[cfg(feature = "tooling")]
    if let Some((hue, style, seed, size)) = fixtures::parse_cover_url(url) {
        let _permit = decode_limiter().acquire().await.ok()?;
        return tokio::task::spawn_blocking(move || {
            let size = size.min(max_side);
            Decoded { width: size, height: size, rgba: fixtures::cover_rgba(hue, style, seed, size) }
        })
        .await
        .ok();
    }
    let bytes = backend.image_bytes(url).await?;
    let _permit = decode_limiter().acquire().await.ok()?;
    tokio::task::spawn_blocking(move || art::decode(&bytes, max_side)).await.ok().flatten()
}

pub fn describe(e: &glint_core::api::Error, lang: crate::i18n::Lang) -> &'static str {
    use crate::i18n::S;
    match e {
        glint_core::api::Error::Network(_) => S::Offline.get(lang),
        glint_core::api::Error::RegionRestricted => S::NotAvailable.get(lang),
        glint_core::api::Error::Unauthorized => S::TokenRejected.get(lang),
        _ => S::PlaybackFailed.get(lang),
    }
}
