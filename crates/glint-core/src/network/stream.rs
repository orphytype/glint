use crate::api::Client;
#[cfg(feature = "tooling")]
use crate::api::Track;

use std::sync::Arc;

use super::{Result, spawn};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AudioCodec {
    Flac,
    Aac,
    Mp3,
    Other,
}

impl AudioCodec {
    pub fn from_codec(codec: &str) -> AudioCodec {
        let c = codec.to_ascii_lowercase();
        if c.contains("flac") {
            AudioCodec::Flac
        } else if c.contains("aac") || c.contains("m4a") || c.contains("mp4") {
            AudioCodec::Aac
        } else if c.contains("mp3") {
            AudioCodec::Mp3
        } else {
            AudioCodec::Other
        }
    }

    pub fn from_ext(ext: &str) -> AudioCodec {
        match ext {
            "flac" => AudioCodec::Flac,
            "m4a" => AudioCodec::Aac,
            "mp3" => AudioCodec::Mp3,
            _ => AudioCodec::Other,
        }
    }

    pub fn name(self) -> Option<&'static str> {
        match self {
            AudioCodec::Flac => Some("FLAC"),
            AudioCodec::Aac => Some("AAC"),
            AudioCodec::Mp3 => Some("MP3"),
            AudioCodec::Other => None,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StreamQuality {
    pub codec: AudioCodec,
    pub bitrate_kbps: u32,
}

impl StreamQuality {
    pub fn format_full(self, lang: crate::Lang) -> String {
        let kbps = match lang {
            crate::Lang::Ru => "кбит/с",
            crate::Lang::En => "kbps",
        };
        match (self.codec.name(), self.bitrate_kbps) {
            (Some(c), b) if b > 0 => format!("{c} · {b} {kbps}"),
            (Some(c), _) => c.to_owned(),
            (None, b) if b > 0 => format!("{b} {kbps}"),
            _ => String::new(),
        }
    }

    pub fn format_compact(self, lang: crate::Lang) -> String {
        let kbps = match lang {
            crate::Lang::Ru => "кбит/с",
            crate::Lang::En => "kbps",
        };
        match (self.codec, self.bitrate_kbps) {
            (AudioCodec::Flac, b) if b > 0 => format!("FLAC {b}"),
            (AudioCodec::Flac, _) => "FLAC".to_owned(),
            (_, b) if b > 0 => format!("{b} {kbps}"),
            _ => String::new(),
        }
    }

    pub fn is_higher_than(self, other: StreamQuality) -> bool {
        (self.codec == AudioCodec::Flac && other.codec != AudioCodec::Flac) || self.bitrate_kbps > other.bitrate_kbps.saturating_add(24)
    }
}

#[cfg(feature = "tooling")]
pub fn fixture_max_quality(track: &Track) -> StreamQuality {
    let h = track.id.bytes().fold(2166136261u32, |a, b| (a ^ u32::from(b)).wrapping_mul(16777619));
    if h % 3 != 0 { StreamQuality { codec: AudioCodec::Flac, bitrate_kbps: 840 + (h % 180) } } else { StreamQuality { codec: AudioCodec::Mp3, bitrate_kbps: 320 } }
}

#[cfg(feature = "tooling")]
pub fn fixture_playing_quality(track: &Track, pref: crate::storage::QualityPref) -> StreamQuality {
    match pref {
        crate::storage::QualityPref::Saver => StreamQuality { codec: AudioCodec::Aac, bitrate_kbps: 64 },
        crate::storage::QualityPref::Balanced => StreamQuality { codec: AudioCodec::Mp3, bitrate_kbps: 192 },
        crate::storage::QualityPref::Best => fixture_max_quality(track),
    }
}

pub struct DownloadedAudioFile {
    pub path: std::path::PathBuf,
    pub ext: &'static str,
    pub clean: bool,
    pub is_temp: bool,
    pub is_mp4_flac: bool,
}

pub struct StreamAudio {
    pub data: crate::audio::AudioData,
    pub ext: &'static str,
    pub quality: StreamQuality,
    pub from_disk: bool,
    pub clean: bool,
}

pub fn sweep_temp_streams(dir: Option<std::path::PathBuf>) {
    let dir = dir.unwrap_or_else(|| std::env::temp_dir().join("glint-stream"));
    let Ok(entries) = std::fs::read_dir(&dir) else { return };
    for entry in entries.flatten() {
        let _ = std::fs::remove_file(entry.path());
    }
}

pub(super) const STREAM_PROBE_BYTES: usize = 32 * 1024;
pub(super) const STREAM_RETRIES: u32 = 4;
pub(super) const MAX_STREAM_BYTES: u64 = 4 << 30;

#[derive(Clone)]
pub(super) enum StreamSource {
    Yandex { track_id: String, quality: crate::api::Quality, info: crate::api::StreamInfo },
    FkCensor { url: String },
}

impl StreamSource {
    pub(super) async fn open(&mut self, client: &Client, from: u64, refresh_url: bool) -> Result<crate::api::AudioResponse> {
        match self {
            StreamSource::Yandex { track_id, quality, info } => {
                if refresh_url && let Ok(fresh) = client.stream(track_id, *quality).await {
                    *info = fresh;
                }
                match client.open_audio(info, from).await {
                    Ok(resp) => Ok(resp),
                    Err(crate::api::Error::Http { status: 401 | 403 | 410, .. }) if !refresh_url => {
                        *info = client.stream(track_id, *quality).await?;
                        client.open_audio(info, from).await
                    }
                    Err(e) => Err(e),
                }
            }
            StreamSource::FkCensor { url } => client.open_fkcensor_audio(url, from).await,
        }
    }
}

pub(super) async fn start_progressive_stream(client: Client, mut source: StreamSource, mut resp: crate::api::AudioResponse) -> Result<(crate::audio::AudioData, u64, Vec<u8>)> {
    let total_hint = resp.total_len;
    let (handle, writer) = crate::audio::StreamBuf::create(total_hint, resp.accepts_ranges).map_err(|e| crate::api::Error::Api(e.to_string()))?;
    let mut head = Vec::with_capacity(4096);
    let mut offset = 0u64;
    let mut eof = false;

    while offset < STREAM_PROBE_BYTES as u64 {
        match resp.next_chunk().await? {
            Some(chunk) => {
                if offset.saturating_add(chunk.len() as u64) > MAX_STREAM_BYTES {
                    writer.fail("response is too large".into());
                    return Err(crate::api::Error::Api("response is too large".into()));
                }
                if head.len() < 4096 {
                    let take = (4096 - head.len()).min(chunk.len());
                    head.extend_from_slice(&chunk[..take]);
                }
                writer.write(offset, &chunk).map_err(|e| crate::api::Error::Api(e.to_string()))?;
                offset += chunk.len() as u64;
            }
            None => {
                eof = true;
                break;
            }
        }
    }

    let reported_len = total_hint.unwrap_or(offset);
    if eof {
        writer.reached_eof(offset);
        return Ok((crate::audio::AudioData::stream(handle), offset, head));
    }

    let notify = Arc::new(tokio::sync::Notify::new());
    {
        let n = notify.clone();
        writer.set_waker(move || n.notify_one());
    }

    spawn(async move {
        let mut active: Option<crate::api::AudioResponse> = Some(resp);
        let mut pos = offset;
        let mut failures = 0u32;

        loop {
            if writer.is_aborted() {
                return;
            }
            if let Some(target) = writer.take_seek_request() {
                active = None;
                pos = target;
                failures = 0;
                match source.open(&client, target, false).await {
                    Ok(next) => {
                        if target > 0 && !next.partial {
                            writer.set_seekable(false);
                            pos = 0;
                        }
                        if let Some(len) = next.total_len {
                            writer.set_len(len);
                        }
                        active = Some(next);
                    }
                    Err(e) => {
                        if writer.is_aborted() {
                            return;
                        }
                        failures += 1;
                        if failures > STREAM_RETRIES {
                            writer.fail(e.to_string());
                            return;
                        }
                    }
                }
                continue;
            }

            let Some(cur) = active.as_mut() else {
                if failures > 0 {
                    let delay = std::time::Duration::from_secs(1u64 << (failures - 1).min(3));
                    tokio::select! {
                        () = tokio::time::sleep(delay) => {}
                        () = notify.notified() => {
                            if writer.is_aborted() {
                                return;
                            }
                            if writer.has_seek_request() {
                                continue;
                            }
                        }
                    }
                    match source.open(&client, pos, true).await {
                        Ok(next) => {
                            if pos > 0 && !next.partial {
                                writer.set_seekable(false);
                                pos = 0;
                            }
                            if let Some(len) = next.total_len {
                                writer.set_len(len);
                            }
                            active = Some(next);
                        }
                        Err(e) => {
                            failures += 1;
                            if failures > STREAM_RETRIES {
                                writer.fail(e.to_string());
                                return;
                            }
                        }
                    }
                } else {
                    notify.notified().await;
                }
                continue;
            };

            let chunk = tokio::select! {
                biased;
                () = notify.notified() => {
                    if writer.is_aborted() {
                        return;
                    }
                    continue;
                }
                res = cur.next_chunk() => res,
            };

            match chunk {
                Ok(Some(bytes)) => {
                    if pos.saturating_add(bytes.len() as u64) > MAX_STREAM_BYTES {
                        writer.fail("response is too large".into());
                        return;
                    }
                    if let Err(e) = writer.write(pos, &bytes) {
                        writer.fail(e.to_string());
                        return;
                    }
                    pos += bytes.len() as u64;
                    failures = 0;
                }
                Ok(None) => {
                    active = None;
                    if writer.reached_eof(pos) {
                        return;
                    }
                }
                Err(e) => {
                    active = None;
                    if writer.is_aborted() {
                        return;
                    }
                    failures += 1;
                    if failures > STREAM_RETRIES {
                        writer.fail(e.to_string());
                        return;
                    }
                }
            }
        }
    });

    Ok((crate::audio::AudioData::stream(handle), reported_len, head))
}

pub(super) fn read_file_head(path: &std::path::Path) -> Vec<u8> {
    use std::io::Read as _;
    let Ok(mut f) = std::fs::File::open(path) else { return Vec::new() };
    let mut buf = vec![0u8; 4096];
    let n = f.read(&mut buf).unwrap_or(0);
    buf.truncate(n);
    buf
}

pub(super) fn estimate_bitrate_from_head(head: &[u8], total_len: u64, ext: &str, duration_ms: Option<u64>) -> u32 {
    let Some(dur_ms) = duration_ms.filter(|&d| d > 0) else { return 0 };
    let header_bytes: u64 = if ext == "flac" && head.starts_with(b"fLaC") {
        let mut off = 4usize;
        while off + 4 <= head.len() {
            let h = head[off];
            let len = ((head[off + 1] as usize) << 16) | ((head[off + 2] as usize) << 8) | (head[off + 3] as usize);
            off = off.saturating_add(4).saturating_add(len);
            if h & 0x80 != 0 {
                break;
            }
        }
        off as u64
    } else if head.len() > 10 && &head[0..3] == b"ID3" {
        ((u64::from(head[6] & 0x7f) << 21) | (u64::from(head[7] & 0x7f) << 14) | (u64::from(head[8] & 0x7f) << 7) | u64::from(head[9] & 0x7f)) + 10
    } else {
        0
    };
    let payload = if header_bytes < total_len { total_len - header_bytes } else { total_len };
    ((payload * 8 + dur_ms / 2) / dur_ms) as u32
}

pub(super) fn sniff_ext(bytes: &[u8]) -> &'static str {
    match bytes {
        [b'f', b'L', b'a', b'C', ..] => "flac",
        [b'O', b'g', b'g', b'S', ..] => "ogg",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'A', b'V', b'E', ..] => "wav",
        [_, _, _, _, b'f', b't', b'y', b'p', ..] => "m4a",
        _ => "mp3",
    }
}

pub(super) fn container_ext(head: &[u8], codec: &str) -> &'static str {
    match head {
        [b'f', b'L', b'a', b'C', ..] => "flac",
        [b'O', b'g', b'g', b'S', ..] => "ogg",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'A', b'V', b'E', ..] => "wav",
        [_, _, _, _, b'f', b't', b'y', b'p', ..] => "m4a",
        _ => {
            let c = codec.to_ascii_lowercase();
            if c.contains("mp4") || c.contains("aac") {
                "m4a"
            } else if c.contains("flac") {
                "flac"
            } else {
                "mp3"
            }
        }
    }
}

pub(super) fn local_codec(path: &std::path::Path, ext: &str) -> AudioCodec {
    if ext == "m4a" && crate::tags::mp4_has_flac_path(path) {
        return AudioCodec::Flac;
    }
    AudioCodec::from_ext(ext)
}
