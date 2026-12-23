use serde::{Deserialize, Deserializer, Serialize};

use crate::media::cover;

#[derive(Deserialize)]
#[serde(untagged)]
enum Loose {
    S(String),
    I(i64),
    U(u64),
    F(f64),
    B(bool),
}

fn loose_string(v: Loose) -> String {
    match v {
        Loose::S(s) => s,
        Loose::I(i) => i.to_string(),
        Loose::U(u) => u.to_string(),
        Loose::F(f) => format!("{f}"),
        Loose::B(b) => b.to_string(),
    }
}

pub(crate) fn de_id<'de, D: Deserializer<'de>>(d: D) -> Result<String, D::Error> {
    Ok(Option::<Loose>::deserialize(d)?.map(loose_string).unwrap_or_default())
}

pub(crate) fn de_opt_id<'de, D: Deserializer<'de>>(d: D) -> Result<Option<String>, D::Error> {
    Ok(Option::<Loose>::deserialize(d)?.map(loose_string).filter(|s| !s.is_empty()))
}

pub(crate) fn de_i64<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
    Ok(match Option::<Loose>::deserialize(d)? {
        Some(Loose::I(i)) => i,
        Some(Loose::U(u)) => u as i64,
        Some(Loose::F(f)) => f as i64,
        Some(Loose::S(s)) => s.trim().parse().unwrap_or(0),
        _ => 0,
    })
}

pub(super) fn de_vec_lossy<'de, D: Deserializer<'de>, T: serde::de::DeserializeOwned>(d: D) -> Result<Vec<T>, D::Error> {
    let raw = Option::<Vec<serde_json::Value>>::deserialize(d)?.unwrap_or_default();
    Ok(raw.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect())
}

pub(super) fn de_tracks<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Track>, D::Error> {
    de_vec_lossy(d)
}
pub(super) fn de_albums<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Album>, D::Error> {
    de_vec_lossy(d)
}
pub(super) fn de_artists<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Artist>, D::Error> {
    de_vec_lossy(d)
}
pub(super) fn de_playlist_tracks<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<PlaylistTrack>, D::Error> {
    de_vec_lossy(d)
}
pub(super) fn de_volumes<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<Vec<Track>>, D::Error> {
    let raw = Option::<Vec<Vec<serde_json::Value>>>::deserialize(d)?.unwrap_or_default();
    Ok(raw.into_iter().map(|v| v.into_iter().filter_map(|t| serde_json::from_value(t).ok()).collect()).collect())
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ImageRef {
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub uri: Option<String>,
    pub items_uri: Vec<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Artist {
    #[serde(deserialize_with = "de_id")]
    pub id: String,
    pub name: String,
    pub cover: Option<ImageRef>,
    pub og_image: Option<String>,
    pub various: bool,
    pub genres: Vec<String>,
    pub stats: Option<ArtistStats>,
    pub description: Option<ArtistDescription>,
    pub links: Vec<ArtistLink>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ArtistStats {
    pub last_month_listeners: Option<u64>,
    pub last_month_listeners_delta: Option<i64>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ArtistDescription {
    pub text: String,
    pub uri: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct ArtistLink {
    pub title: String,
    pub href: String,
    #[serde(rename = "type")]
    pub kind: String,
    pub social_network: Option<String>,
}

impl ArtistLink {
    pub fn is_donation(&self) -> bool {
        let k = self.kind.to_ascii_lowercase();
        let h = self.href.to_ascii_lowercase();
        k.contains("donat") || ["boosty.to", "donationalerts.", "patreon.com", "donatty.", "dalink.to", "tips.yandex", "cloudtips."].iter().any(|d| h.contains(d))
    }
}

impl Artist {
    pub fn is_various(&self) -> bool {
        if self.various || self.id == "171" {
            return true;
        }
        let n = self.name.trim();
        n.eq_ignore_ascii_case("сборник") || n.eq_ignore_ascii_case("various artists")
    }

    pub fn cover_template(&self) -> Option<&str> {
        self.cover.as_ref().and_then(|c| c.uri.as_deref()).or(self.og_image.as_deref())
    }

    pub fn cover_url(&self, size: u32) -> Option<String> {
        self.cover_template().map(|t| cover::url(t, size))
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct LyricsInfo {
    pub has_available_sync_lyrics: bool,
    pub has_available_text_lyrics: bool,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct TrackParameters {
    pub bpm: Option<f32>,
    pub energy: Option<f32>,
    pub hue: Option<f32>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct R128 {
    pub i: f32,
    pub tp: f32,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Track {
    #[serde(deserialize_with = "de_id")]
    pub id: String,
    #[serde(deserialize_with = "de_opt_id")]
    pub real_id: Option<String>,
    pub title: String,
    pub version: Option<String>,
    pub available: Option<bool>,
    pub duration_ms: Option<u64>,
    #[serde(deserialize_with = "de_artists")]
    pub artists: Vec<Artist>,
    #[serde(deserialize_with = "de_albums")]
    pub albums: Vec<Album>,
    pub cover_uri: Option<String>,
    pub og_image: Option<String>,
    pub lyrics_info: Option<LyricsInfo>,
    pub content_warning: Option<String>,
    pub track_parameters: Option<TrackParameters>,
    pub r128: Option<R128>,
}

pub(crate) fn id_base(id: &str) -> &str {
    id.split(':').next().unwrap_or(id)
}

impl Track {
    pub fn full_title(&self) -> String {
        match self.version.as_deref().filter(|v| !v.is_empty()) {
            Some(v) => format!("{} ({v})", self.title),
            None => self.title.clone(),
        }
    }

    pub fn artists_line(&self) -> String {
        self.artists.iter().map(|a| a.name.as_str()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ")
    }

    pub fn primary_artist(&self) -> &str {
        self.artists.first().map_or("", |a| a.name.as_str())
    }

    pub fn duration_secs(&self) -> f32 {
        self.duration_ms.unwrap_or(0) as f32 / 1000.0
    }

    pub fn is_available(&self) -> bool {
        self.available.unwrap_or(true)
    }

    pub fn is_explicit(&self) -> bool {
        self.content_warning.as_deref() == Some("explicit")
    }

    pub fn album(&self) -> Option<&Album> {
        self.albums.first()
    }

    pub fn cover_template(&self) -> Option<&str> {
        self.cover_uri.as_deref().or(self.og_image.as_deref()).or_else(|| self.albums.first().and_then(|a| a.cover_template()))
    }

    pub fn cover_url(&self, size: u32) -> Option<String> {
        self.cover_template().map(|t| cover::url(t, size))
    }

    pub fn compound_id(&self) -> String {
        match self.albums.first() {
            Some(a) if !a.id.is_empty() => format!("{}:{}", self.id, a.id),
            _ => self.id.clone(),
        }
    }

    pub fn has_synced_lyrics(&self) -> bool {
        self.lyrics_info.as_ref().is_some_and(|l| l.has_available_sync_lyrics)
    }

    pub fn r128_gain_linear(&self) -> f32 {
        let Some(r) = self.r128 else {
            return 1.0;
        };
        if !r.i.is_finite() || r.i > 0.0 || r.i < -60.0 {
            return 1.0;
        }
        let mut gain_db = -14.0 - r.i;
        if r.tp.is_finite() && r.tp > -60.0 && r.tp < 12.0 {
            gain_db = gain_db.min(-1.0 - r.tp);
        }
        10f32.powf(gain_db / 20.0).clamp(0.25, 2.0)
    }

    pub fn same_track(&self, other: &Track) -> bool {
        let mine = [id_base(&self.id), self.real_id.as_deref().map(id_base).unwrap_or_default()];
        let theirs = [id_base(&other.id), other.real_id.as_deref().map(id_base).unwrap_or_default()];
        mine.iter().any(|a| !a.is_empty() && theirs.contains(a))
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Album {
    #[serde(deserialize_with = "de_id")]
    pub id: String,
    pub title: String,
    pub version: Option<String>,
    pub year: Option<i32>,
    pub release_date: Option<String>,
    pub cover_uri: Option<String>,
    pub og_image: Option<String>,
    pub genre: Option<String>,
    pub track_count: Option<u32>,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    #[serde(deserialize_with = "de_artists")]
    pub artists: Vec<Artist>,
    #[serde(deserialize_with = "de_volumes")]
    pub volumes: Vec<Vec<Track>>,
    #[serde(deserialize_with = "de_labels")]
    pub labels: Vec<String>,
    pub likes_count: Option<u64>,
    pub content_warning: Option<String>,
    pub available: Option<bool>,
    pub upcoming: bool,
}

impl Album {
    pub fn is_explicit(&self) -> bool {
        self.content_warning.as_deref() == Some("explicit")
    }
}

pub(super) fn de_labels<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    let v = serde_json::Value::deserialize(d)?;
    let items = v.as_array().cloned().unwrap_or_default();
    Ok(items
        .iter()
        .filter_map(|l| l.as_str().map(str::to_owned).or_else(|| l.get("name").and_then(serde_json::Value::as_str).map(str::to_owned)))
        .map(|n| n.trim().to_owned())
        .filter(|n| !n.is_empty() && n != "-")
        .collect())
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct TopArtist {
    pub artist: Artist,
    pub seconds: u64,
    pub position: u32,
    pub progress: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(default)]
pub struct Credit {
    pub title: String,
    pub value: String,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct OutLink {
    pub title: String,
    pub subtitle: Option<String>,
    pub url: String,
}

impl Album {
    pub fn artists_line(&self) -> String {
        self.artists.iter().filter(|a| !a.is_various()).map(|a| a.name.as_str()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ")
    }

    pub fn cover_template(&self) -> Option<&str> {
        self.cover_uri.as_deref().or(self.og_image.as_deref())
    }

    pub fn cover_url(&self, size: u32) -> Option<String> {
        self.cover_template().map(|t| cover::url(t, size))
    }

    pub fn tracks(&self) -> impl Iterator<Item = &Track> {
        self.volumes.iter().flatten()
    }

    pub fn subtitle(&self) -> String {
        let mut parts = vec![self.artists_line()];
        if let Some(y) = self.year {
            parts.push(y.to_string());
        }
        parts.retain(|p| !p.is_empty());
        parts.join(" · ")
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Owner {
    #[serde(deserialize_with = "de_i64")]
    pub uid: i64,
    pub login: String,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct PlaylistTrack {
    #[serde(deserialize_with = "de_id")]
    pub id: String,
    pub track: Option<Track>,
}

impl PlaylistTrack {
    pub fn matches(&self, track: &Track) -> bool {
        self.matches_id(&track.id) || track.real_id.as_deref().is_some_and(|id| self.matches_id(id))
    }

    pub fn matches_id(&self, id: &str) -> bool {
        let id = id_base(id);
        if id.is_empty() {
            return false;
        }
        id_base(&self.id) == id || self.track.as_ref().is_some_and(|t| id_base(&t.id) == id || t.real_id.as_deref().is_some_and(|r| id_base(r) == id))
    }
}

#[derive(Debug, Clone, Default, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Playlist {
    #[serde(deserialize_with = "de_i64")]
    pub uid: i64,
    #[serde(deserialize_with = "de_i64")]
    pub kind: i64,
    pub title: String,
    pub description: Option<String>,
    pub track_count: Option<u32>,
    pub duration_ms: Option<u64>,
    pub cover: Option<ImageRef>,
    pub og_image: Option<String>,
    pub owner: Option<Owner>,
    #[serde(deserialize_with = "de_playlist_tracks")]
    pub tracks: Vec<PlaylistTrack>,
    pub generated_playlist_type: Option<String>,
    #[serde(deserialize_with = "de_i64")]
    pub revision: i64,
    pub visibility: Option<String>,
    pub modified: Option<String>,
    pub created: Option<String>,
}

impl Playlist {
    pub fn key(&self) -> String {
        let uid = if self.uid != 0 { self.uid } else { self.owner.as_ref().map_or(0, |o| o.uid) };
        format!("{uid}:{}", self.kind)
    }

    pub fn owner_uid(&self) -> i64 {
        if self.uid != 0 { self.uid } else { self.owner.as_ref().map_or(0, |o| o.uid) }
    }

    pub fn cover_template(&self) -> Option<&str> {
        self.cover.as_ref().and_then(|c| c.uri.as_deref().or_else(|| c.items_uri.first().map(String::as_str))).or(self.og_image.as_deref())
    }

    pub fn cover_url(&self, size: u32) -> Option<String> {
        self.cover_template().map(|t| cover::url(t, size))
    }

    pub fn resolved_tracks(&self) -> impl Iterator<Item = &Track> {
        self.tracks.iter().filter_map(|t| t.track.as_ref())
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ArtistPage {
    pub artist: Artist,
    #[serde(deserialize_with = "de_tracks")]
    pub popular_tracks: Vec<Track>,
    #[serde(deserialize_with = "de_albums")]
    pub albums: Vec<Album>,
    #[serde(deserialize_with = "de_albums")]
    pub upcoming_albums: Vec<Album>,
    #[serde(skip)]
    pub also_albums: Vec<Album>,
    #[serde(deserialize_with = "de_artists")]
    pub similar_artists: Vec<Artist>,
    pub stats: Option<ArtistStats>,
    pub all_covers: Vec<ImageRef>,
    pub bandlink_scanner_link: Option<OutLink>,
    #[serde(skip)]
    pub donation: Option<String>,
}

impl ArtistPage {
    pub fn listeners(&self) -> Option<u64> {
        self.stats.as_ref().and_then(|s| s.last_month_listeners).or_else(|| self.artist.stats.as_ref().and_then(|s| s.last_month_listeners))
    }

    pub fn listeners_delta(&self) -> Option<i64> {
        self.stats.as_ref().and_then(|s| s.last_month_listeners_delta).or_else(|| self.artist.stats.as_ref().and_then(|s| s.last_month_listeners_delta))
    }

    pub fn photos(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for c in &self.all_covers {
            if let Some(u) = c.uri.as_deref().filter(|u| !u.is_empty())
                && !out.iter().any(|o| o == u)
            {
                out.push(u.to_owned());
            }
        }
        out
    }
}

pub(crate) fn donation_url(v: &serde_json::Value, artist: &Artist) -> Option<String> {
    let url_in = |d: &serde_json::Value| -> Option<String> {
        if let Some(s) = d.as_str() {
            return s.starts_with("http").then(|| s.to_owned());
        }
        ["url", "href", "link", "uri"].iter().find_map(|k| d.get(*k).and_then(serde_json::Value::as_str)).filter(|s| s.starts_with("http")).map(str::to_owned)
    };
    for d in [v.get("donation"), v.pointer("/artist/donation"), v.get("donations"), v.pointer("/artist/donations")].into_iter().flatten() {
        if let Some(u) = url_in(d).or_else(|| d.as_array().and_then(|a| a.iter().find_map(url_in))) {
            return Some(u);
        }
    }
    artist.links.iter().find(|l| l.is_donation()).map(|l| l.href.clone())
}
