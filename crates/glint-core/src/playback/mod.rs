pub mod queue;

use std::time::{SystemTime, UNIX_EPOCH};

use crate::api::{PlayReport, Track};

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Manual,
    Wave { preset: String, batch: Option<String>, session: Option<String>, round: u64 },
}

#[derive(Clone, Debug, PartialEq)]
pub enum Station {
    Track(String),
    Artist(String),
    Album(String),
    Collection,
}

impl Station {
    pub fn id(&self) -> String {
        match self {
            Station::Track(id) => format!("track:{id}"),
            Station::Artist(id) => format!("artist:{id}"),
            Station::Album(id) => format!("album:{id}"),
            Station::Collection => "collection".to_owned(),
        }
    }

    pub fn is(&self, preset: &str) -> bool {
        self.id() == preset
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadState {
    Downloading,
    Done,
    Failed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DownloadFail {
    Offline,
    Unavailable,
    Region,
    SignIn,
    Storage,
    Service,
}

impl DownloadFail {
    pub fn of(e: &crate::api::Error) -> DownloadFail {
        match e {
            crate::api::Error::Network(_) => DownloadFail::Offline,
            crate::api::Error::RegionRestricted => DownloadFail::Region,
            crate::api::Error::Unauthorized => DownloadFail::SignIn,
            crate::api::Error::Http { status, .. } if *status == 429 || *status >= 500 => DownloadFail::Service,
            crate::api::Error::Http { .. } | crate::api::Error::Api(_) | crate::api::Error::Parse(_) => DownloadFail::Unavailable,
        }
    }

    pub fn lasting(self) -> bool {
        matches!(self, DownloadFail::Unavailable | DownloadFail::Region)
    }
}

/// 40 dB logarithmic volume curve with a short linear fade to silence below 4%.
pub fn taper(p: f32) -> f32 {
    const RANGE_DB: f32 = 40.0;
    if !p.is_finite() || p <= 0.0 {
        return 0.0;
    }
    let p = p.min(1.0);
    10f32.powf(-RANGE_DB * (1.0 - p) / 20.0) * (p / 0.04).min(1.0)
}

pub fn fmt_time(ms: u64) -> String {
    let mut out = String::with_capacity(8);
    write_time(&mut out, ms / 1000);
    out
}

pub fn write_time(out: &mut String, secs: u64) {
    use std::fmt::Write as _;
    if secs >= 3600 {
        let _ = write!(out, "{}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60);
    } else {
        let _ = write!(out, "{}:{:02}", secs / 60, secs % 60);
    }
}

pub struct Listen {
    pub track_id: String,
    pub album_id: Option<String>,
    pub play_id: String,
    pub length_secs: f64,
    pub played_secs: f64,
    pub end_secs: f64,
}

impl Listen {
    pub fn of(track: &Track) -> Listen {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        Listen {
            track_id: track.id.clone(),
            album_id: track.albums.first().map(|a| a.id.clone()),
            play_id: format!("{now:x}-{:x}-{:x}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)),
            length_secs: track.duration_ms.unwrap_or(0) as f64 / 1000.0,
            played_secs: 0.0,
            end_secs: 0.0,
        }
    }

    pub fn into_report(self, from: impl Into<String>) -> Option<PlayReport> {
        if self.played_secs < 1.0 {
            return None;
        }
        Some(PlayReport {
            track_id: self.track_id,
            album_id: self.album_id,
            playlist_id: None,
            from: from.into(),
            play_id: self.play_id,
            track_length_secs: self.length_secs,
            total_played_secs: self.played_secs,
            end_position_secs: self.end_secs,
        })
    }
}
