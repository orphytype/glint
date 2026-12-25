use serde::{Deserialize, Deserializer, Serialize};

use super::media::{Album, Artist, Playlist, Track, de_id, de_opt_id};

#[derive(Debug, Clone)]
pub struct Page<T> {
    pub total: u32,
    pub per_page: u32,
    pub results: Vec<T>,
}

impl<T> Default for Page<T> {
    fn default() -> Self {
        Page { total: 0, per_page: 0, results: Vec::new() }
    }
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct SearchResult {
    pub text: String,
    #[serde(deserialize_with = "de_tracks_page")]
    pub tracks: Page<Track>,
    #[serde(deserialize_with = "de_albums_page")]
    pub albums: Page<Album>,
    #[serde(deserialize_with = "de_artists_page")]
    pub artists: Page<Artist>,
    #[serde(deserialize_with = "de_playlists_page")]
    pub playlists: Page<Playlist>,
}

macro_rules! lossy_page {
    ($name:ident, $t:ty) => {
        fn $name<'de, D: Deserializer<'de>>(d: D) -> Result<Page<$t>, D::Error> {
            #[derive(Deserialize, Default)]
            #[serde(rename_all = "camelCase", default)]
            struct Raw {
                total: u32,
                per_page: u32,
                results: Vec<serde_json::Value>,
            }
            let raw = Option::<Raw>::deserialize(d)?.unwrap_or_default();
            Ok(Page { total: raw.total, per_page: raw.per_page, results: raw.results.into_iter().filter_map(|v| serde_json::from_value(v).ok()).collect() })
        }
    };
}
lossy_page!(de_tracks_page, Track);
lossy_page!(de_albums_page, Album);
lossy_page!(de_artists_page, Artist);
lossy_page!(de_playlists_page, Playlist);

impl SearchResult {
    pub fn is_empty(&self) -> bool {
        self.tracks.results.is_empty() && self.albums.results.is_empty() && self.artists.results.is_empty() && self.playlists.results.is_empty()
    }
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
#[serde(default)]
pub struct Account {
    pub uid: i64,
    pub login: String,
    pub display_name: String,
    pub has_plus: bool,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct TrackRef {
    #[serde(deserialize_with = "de_id")]
    pub id: String,
    #[serde(deserialize_with = "de_opt_id")]
    pub album_id: Option<String>,
    pub timestamp: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase", default)]
pub struct DownloadInfo {
    pub codec: String,
    pub bitrate_in_kbps: u32,
    pub gain: bool,
    pub preview: bool,
    pub download_info_url: String,
    pub direct: bool,
}

#[derive(Debug, Clone, Default)]
pub struct RotorBatch {
    pub batch_id: Option<String>,
    pub tracks: Vec<Track>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default)]
pub struct MixCard {
    pub id: String,
    pub title: String,
    pub cover: Option<String>,
    pub color: Option<String>,
    pub target: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize, Serialize)]
pub enum ShelfKind {
    Personal,
    Editorial,
    NewReleases,
    Chart,
    Mixes,
    #[default]
    Catalog,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Shelf {
    pub kind: ShelfKind,
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub playlist_link: Option<(i64, i64)>,
    pub items: Vec<ShelfItem>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum ShelfItem {
    Playlist(Playlist),
    Album(Album),
    Track(Track),
    Artist(Artist),
    Mix(MixCard),
}

pub(crate) fn lossy_vec<T: serde::de::DeserializeOwned>(v: serde_json::Value) -> Vec<T> {
    match v {
        serde_json::Value::Array(items) => items.into_iter().filter_map(|i| serde_json::from_value(i).ok()).collect(),
        _ => Vec::new(),
    }
}

pub(crate) fn strip_nulls(v: &mut serde_json::Value) {
    match v {
        serde_json::Value::Object(map) => {
            map.retain(|_, member| !member.is_null());
            map.values_mut().for_each(strip_nulls);
        }
        serde_json::Value::Array(items) => items.iter_mut().for_each(strip_nulls),
        _ => {}
    }
}
