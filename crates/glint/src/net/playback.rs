//! Audio streaming, offline file downloads, quality probing, and cover art fetching for [`Backend`].

use std::sync::Arc;

use ym_api::Track;

#[cfg(feature = "tooling")]
use super::fixture_max_quality;
use super::stream::{StreamSource, container_ext, estimate_bitrate_from_head, local_codec, read_file_head, sniff_ext, start_progressive_stream};
use super::{AudioCodec, Backend, DownloadedAudioFile, Result, StreamAudio, StreamQuality, decode_limiter, limiter, no_session};
use crate::art::{self, Decoded};
#[cfg(feature = "tooling")]
use crate::fixtures;
use crate::store::DownloadStore;

impl Backend {
    /// Streams the audio file of `track` directly to `tmp_path` on disk (or reuses an existing
    /// downloaded file path) without buffering whole FLAC/MP3 files in RAM.
    #[expect(clippy::too_many_arguments, reason = "download source, quality, cache, fkcensor, and staging path")]
    pub async fn download_audio_to_file(
        &self,
        track: &Track,
        quality: ym_api::Quality,
        downloads: Option<Arc<DownloadStore>>,
        fkcensor: &crate::fkcensor::FkCensor,
        fkcensor_on: bool,
        exact: bool,
        tmp_path: &std::path::Path,
    ) -> Result<DownloadedAudioFile> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Err(ym_api::Error::Api("the scene fixtures have no audio".into())),
            Backend::Live(c) => {
                if fkcensor_on {
                    fkcensor.ensure_loaded(c).await;
                }
                let replacement = fkcensor_on.then(|| fkcensor.replacement(&track.id)).flatten();
                let q = format!("{quality:?}");
                let find = |variant: &str| {
                    let disk = downloads.as_ref()?;
                    if exact { disk.get_audio_path(&format!("{}-{q}-{variant}", track.id)) } else { disk.find_audio_path(&track.id, &q, variant) }
                };
                if replacement.is_some()
                    && let Some((path, _)) = find("replacement")
                {
                    let head = read_file_head(&path);
                    let ext = sniff_ext(&head);
                    let is_mp4_flac = ext == "m4a" && crate::audio_tags::mp4_has_flac_path(&path);
                    return Ok(DownloadedAudioFile { path, ext, clean: true, is_temp: false, is_mp4_flac });
                }
                let local = find("original");
                if replacement.is_none()
                    && let Some((path, _)) = local.clone()
                {
                    let head = read_file_head(&path);
                    let ext = sniff_ext(&head);
                    let is_mp4_flac = ext == "m4a" && crate::audio_tags::mp4_has_flac_path(&path);
                    return Ok(DownloadedAudioFile { path, ext, clean: false, is_temp: false, is_mp4_flac });
                }
                if let Some(replacement) = replacement {
                    let fetched = if local.is_some() {
                        tokio::time::timeout(std::time::Duration::from_secs(4), c.fetch_fkcensor_audio_to_file(&replacement.url, tmp_path)).await.ok().and_then(Result::ok)
                    } else {
                        c.fetch_fkcensor_audio_to_file(&replacement.url, tmp_path).await.ok()
                    };
                    if let Some((_, head)) = fetched {
                        let ext = sniff_ext(&head);
                        let is_mp4_flac = ext == "m4a" && crate::audio_tags::mp4_has_flac_path(tmp_path);
                        return Ok(DownloadedAudioFile { path: tmp_path.to_path_buf(), ext, clean: true, is_temp: true, is_mp4_flac });
                    }
                }
                if let Some((path, _)) = local {
                    let head = read_file_head(&path);
                    let ext = sniff_ext(&head);
                    let is_mp4_flac = ext == "m4a" && crate::audio_tags::mp4_has_flac_path(&path);
                    return Ok(DownloadedAudioFile { path, ext, clean: false, is_temp: false, is_mp4_flac });
                }
                let info = c.stream(&track.id, quality).await?;
                let (_, head) = c.fetch_audio_to_file(&info, tmp_path).await?;
                let ext = container_ext(&head, &info.codec);
                let is_mp4_flac = ext == "m4a" && (info.codec.to_ascii_lowercase().contains("flac") || crate::audio_tags::mp4_has_flac_path(tmp_path));
                Ok(DownloadedAudioFile { path: tmp_path.to_path_buf(), ext, clean: false, is_temp: true, is_mp4_flac })
            }
            Backend::None => Err(no_session()),
        }
    }

    /// Opens a seekable disk-backed audio stream for playback so large FLAC/MP3 tracks never sit
    /// whole in RAM. Offline downloads open straight from disk; online streams write to a small
    /// temporary file deleted automatically when playback finishes.
    pub async fn audio_stream(
        &self,
        track: &Track,
        quality: ym_api::Quality,
        downloads: Option<Arc<DownloadStore>>,
        fkcensor: &crate::fkcensor::FkCensor,
        fkcensor_on: bool,
    ) -> Result<StreamAudio> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Err(ym_api::Error::Api("the scene fixtures have no audio".into())),
            Backend::Live(c) => {
                if fkcensor_on {
                    fkcensor.ensure_loaded(c).await;
                }
                let replacement = fkcensor_on.then(|| fkcensor.replacement(&track.id)).flatten();
                let q = format!("{quality:?}");
                let find_path = |variant: &str| {
                    let disk = downloads.as_ref()?;
                    disk.find_audio_path(&track.id, &q, variant)
                };
                if replacement.is_some()
                    && let Some((path, len)) = find_path("replacement")
                {
                    let head = read_file_head(&path);
                    let ext = sniff_ext(&head);
                    let codec = local_codec(&path, ext);
                    let quality = StreamQuality { codec, bitrate_kbps: estimate_bitrate_from_head(&head, len, ext, track.duration_ms) };
                    return Ok(StreamAudio { data: ym_audio::AudioData::file(path, len), ext, quality, from_disk: true, clean: true });
                }
                let local = find_path("original");
                if replacement.is_none()
                    && let Some((path, len)) = local.clone()
                {
                    let head = read_file_head(&path);
                    let ext = sniff_ext(&head);
                    let codec = local_codec(&path, ext);
                    let quality = StreamQuality { codec, bitrate_kbps: estimate_bitrate_from_head(&head, len, ext, track.duration_ms) };
                    return Ok(StreamAudio { data: ym_audio::AudioData::file(path, len), ext, quality, from_disk: true, clean: false });
                }
                if let Some(replacement) = replacement {
                    let opened = if local.is_some() {
                        tokio::time::timeout(std::time::Duration::from_secs(4), c.open_fkcensor_audio(&replacement.url, 0)).await.ok().and_then(Result::ok)
                    } else {
                        c.open_fkcensor_audio(&replacement.url, 0).await.ok()
                    };
                    if let Some(resp) = opened
                        && let Ok((data, len, head)) = start_progressive_stream(c.clone(), StreamSource::FkCensor { url: replacement.url }, resp).await
                    {
                        let ext = sniff_ext(&head);
                        let quality = StreamQuality { codec: AudioCodec::from_ext(ext), bitrate_kbps: estimate_bitrate_from_head(&head, len, ext, track.duration_ms) };
                        return Ok(StreamAudio { data, ext, quality, from_disk: false, clean: true });
                    }
                }
                if let Some((path, len)) = local {
                    let head = read_file_head(&path);
                    let ext = sniff_ext(&head);
                    let codec = local_codec(&path, ext);
                    let quality = StreamQuality { codec, bitrate_kbps: estimate_bitrate_from_head(&head, len, ext, track.duration_ms) };
                    return Ok(StreamAudio { data: ym_audio::AudioData::file(path, len), ext, quality, from_disk: true, clean: false });
                }
                let info = c.stream(&track.id, quality).await?;
                let resp = c.open_audio(&info, 0).await?;
                let source = StreamSource::Yandex { track_id: track.id.clone(), quality, info: info.clone() };
                let (data, len, head) = start_progressive_stream(c.clone(), source, resp).await?;
                // Container hint for Symphonia must match the actual byte wrapper (`m4a` for
                // `flac-mp4` / `aac-mp4`, `flac` for raw FLAC), while display codec reflects the
                // audio stream inside (`flac-mp4` -> FLAC).
                let ext = container_ext(&head, &info.codec);
                let codec = match AudioCodec::from_codec(&info.codec) {
                    AudioCodec::Other => AudioCodec::from_ext(ext),
                    c => c,
                };
                let est_kbps = estimate_bitrate_from_head(&head, len, ext, track.duration_ms);
                let bitrate_kbps = if codec == AudioCodec::Flac && est_kbps > 320 {
                    est_kbps
                } else if info.bitrate_kbps > 0 {
                    info.bitrate_kbps
                } else {
                    est_kbps
                };
                Ok(StreamAudio { data, ext, quality: StreamQuality { codec, bitrate_kbps }, from_disk: false, clean: false })
            }
            Backend::None => Err(no_session()),
        }
    }

    /// Probes the highest audio format and bitrate Yandex offers for `track` without downloading it.
    pub async fn max_quality(&self, track: &Track) -> Option<StreamQuality> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Some(fixture_max_quality(track)),
            Backend::Live(c) => {
                let info = c.stream(&track.id, ym_api::Quality::Best).await.ok()?;
                let codec = AudioCodec::from_codec(&info.codec);
                let bitrate_kbps = if codec == AudioCodec::Flac && (info.bitrate_kbps == 0 || info.bitrate_kbps <= 320) {
                    if let Some(dur_ms) = track.duration_ms.filter(|&d| d > 0) {
                        c.audio_size(&info).await.map_or(info.bitrate_kbps, |sz| ((sz * 8 + dur_ms / 2) / dur_ms) as u32)
                    } else {
                        info.bitrate_kbps
                    }
                } else if info.bitrate_kbps > 0 {
                    info.bitrate_kbps
                } else if let Some(dur_ms) = track.duration_ms.filter(|&d| d > 0) {
                    c.audio_size(&info).await.map_or(0, |sz| ((sz * 8 + dur_ms / 2) / dur_ms) as u32)
                } else {
                    0
                };
                Some(StreamQuality { codec, bitrate_kbps })
            }
            Backend::None => None,
        }
    }

    /// Raw image bytes from the CDN (JPEG/WebP/PNG), without decoding or re-encoding.
    pub async fn image_bytes(&self, url: &str) -> Option<Arc<[u8]>> {
        let _permit = limiter().acquire().await.ok()?;
        let Backend::Live(c) = self else { return None };
        let bytes = c.fetch_image(url).await.ok()?;
        Some(bytes.into())
    }

    /// A cover as pixels, for fixtures or callers that need decoded RGBA directly.
    pub async fn image(&self, url: &str, max_side: u32) -> Option<Decoded> {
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
        let bytes = self.image_bytes(url).await?;
        let _permit = decode_limiter().acquire().await.ok()?;
        tokio::task::spawn_blocking(move || art::decode(&bytes, max_side)).await.ok().flatten()
    }
}
