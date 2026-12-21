use std::cell::RefCell;

use rune::{Live, LiveText, PopupAnchor, TextEdit};
use ym_api::{Album, Artist, Lyrics, Playlist, Track};
use ym_audio::{Engine, EqSettings};

use super::types::{AlbumSort, ArtistSort, DiscKind, DislikeTab, DownloadManagerTab, LibTab, Load, Page, PinnedItem, PlaylistSort, PlaylistTab, TrackSort};
use crate::i18n::{Lang, S};
use crate::store::Repeat;

#[derive(Clone, Debug, PartialEq)]
pub struct PlayingFrom {
    pub wave: bool,
    pub kind: S,
    pub name: FromName,
    pub page: Option<Page>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum FromName {
    Text(String),
    Word(S),
}

impl PlayingFrom {
    pub fn line(&self, lang: Lang) -> String {
        let name = match &self.name {
            FromName::Text(t) => t.trim(),
            FromName::Word(w) => w.get(lang).trim(),
        };
        if self.wave {
            if self.kind == S::WaveTitle {
                let title = S::WaveTitle.get(lang);
                if name.is_empty() || name.eq_ignore_ascii_case(title) || name == S::WaveOnYour.get(lang) {
                    return title.to_owned();
                }
                return name.to_owned();
            }
            if self.kind == S::WaveByCollection {
                return S::Collection.get(lang).to_owned();
            }
            if !name.is_empty() {
                return name.to_owned();
            }
            return self.kind.get(lang).to_owned();
        }
        if self.kind == S::Liked {
            return S::Liked.get(lang).to_owned();
        }
        if matches!(self.name, FromName::Word(S::ListeningHistory)) {
            return S::HistoryShort.get(lang).to_owned();
        }
        if self.kind == S::Single {
            return if name.is_empty() { S::Single.get(lang).to_owned() } else { name.to_owned() };
        }
        if !name.is_empty() {
            return name.to_owned();
        }
        self.kind.get(lang).to_owned()
    }

    pub fn line_for_track(&self, lang: Lang, track: Option<&Track>) -> String {
        if !self.wave && self.kind == S::Single {
            let name = match &self.name {
                FromName::Text(t) => t.trim(),
                FromName::Word(w) => w.get(lang).trim(),
            };
            if let Some(t) = track
                && (name.is_empty() || name.eq_ignore_ascii_case(t.title.trim()) || name.eq_ignore_ascii_case(t.full_title().trim()))
            {
                return S::Single.get(lang).to_owned();
            }
        }
        self.line(lang)
    }

    pub fn title_only(&self, lang: Lang, track: Option<&Track>) -> Option<String> {
        let kind_lbl = self.kind.get(lang).trim();
        let name = match &self.name {
            FromName::Text(t) => t.trim(),
            FromName::Word(w) => w.get(lang).trim(),
        };
        if self.wave {
            if self.kind == S::WaveTitle {
                let title = S::WaveTitle.get(lang);
                if name.is_empty() || name.eq_ignore_ascii_case(title) || name == S::WaveOnYour.get(lang) {
                    return None;
                }
                return Some(name.to_owned());
            }
            if self.kind == S::WaveByCollection {
                let col = S::Collection.get(lang);
                return (!col.eq_ignore_ascii_case(kind_lbl)).then(|| col.to_owned());
            }
            if !name.is_empty() && !name.eq_ignore_ascii_case(kind_lbl) {
                return Some(name.to_owned());
            }
            return None;
        }
        if self.kind == S::Liked {
            return None;
        }
        if matches!(self.name, FromName::Word(S::ListeningHistory)) {
            let hist = S::HistoryShort.get(lang);
            return (!hist.eq_ignore_ascii_case(kind_lbl)).then(|| hist.to_owned());
        }
        if self.kind == S::Single {
            if name.is_empty() || name.eq_ignore_ascii_case(kind_lbl) {
                return None;
            }
            if let Some(t) = track
                && (name.eq_ignore_ascii_case(t.title.trim()) || name.eq_ignore_ascii_case(t.full_title().trim()))
            {
                return None;
            }
            return Some(name.to_owned());
        }
        if !name.is_empty() && !name.eq_ignore_ascii_case(kind_lbl) {
            return Some(name.to_owned());
        }
        None
    }
}

#[derive(Default)]
pub struct Library {
    pub tab: LibTab,
    pub playlist_tab: PlaylistTab,
    pub dislike_tab: DislikeTab,
    pub dl_manager_tab: DownloadManagerTab,
    pub sort: TrackSort,
    pub dl_sort: TrackSort,
    pub playlist_sort: PlaylistSort,
    pub album_sort: AlbumSort,
    pub album_kind: DiscKind,
    pub artist_sort: ArtistSort,
    pub filter: TextEdit,
    pub search_open: bool,
    pub track_filter: String,
    pub dl_track_filter: String,
    pub shown: RefCell<Vec<usize>>,
    pub shown_key: RefCell<(String, String, TrackSort, usize, usize)>,
    pub downloaded_shown: RefCell<Vec<Track>>,
    pub downloaded_key: RefCell<(usize, usize, String, String, TrackSort)>,
    pub tracks: Load<Vec<Track>>,
    pub playlists: Load<Vec<Playlist>>,
    pub liked_playlists: Load<Vec<Playlist>>,
    pub albums: Load<Vec<Album>>,
    pub artists: Load<Vec<Artist>>,
    pub top_artists: Load<Vec<ym_api::TopArtist>>,
    pub disliked_tracks: Load<Vec<Track>>,
    pub disliked_artists: Load<Vec<Artist>>,
    pub playlists_fresh: bool,
    pub collections_fresh: bool,
    pub liked_cover: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Manual,
    Wave { preset: String, batch: Option<String>, session: Option<String>, round: u64 },
}

pub struct PendingLoad {
    pub token: u64,
    pub data: ym_audio::AudioData,
    pub hint: ym_audio::LoadHint,
    pub start: std::time::Duration,
}

pub struct Player {
    #[cfg(not(target_os = "android"))]
    pub engine: Option<Engine>,
    #[cfg(target_os = "android")]
    pub engine: Option<std::sync::Arc<Engine>>,
    pub engine_init: bool,
    pub engine_failed: bool,
    pub pending_load: Option<PendingLoad>,
    pub queue: Vec<Track>,
    pub original: Vec<Track>,
    pub index: Option<usize>,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub volume: f32,
    pub unmuted_volume: f32,
    pub playing: bool,
    pub loading: bool,
    pub pos_ms: u64,
    pub dur_ms: u64,
    pub token: u64,
    pub token_seed: u64,
    pub next: Option<(u64, usize)>,
    pub next_loading: Option<u64>,
    pub source: Source,
    pub wave_fetching: bool,
    pub wave_advance_pending: bool,
    pub wave_gen: u64,
    pub queue_cleared: bool,
    pub queue_retry_at: f64,
    pub queue_empty_streak: u32,
    pub sim_started: bool,
    pub eq: EqSettings,
    pub resume_ms: Option<u64>,
    pub seek_hold: Option<(u64, f64)>,
    pub current_audio: Option<crate::net::StreamQuality>,
    pub next_audio: Option<crate::net::StreamQuality>,
    pub stream_data: Option<ym_audio::AudioData>,
    pub next_stream_data: Option<ym_audio::AudioData>,
    pub buffered_frac: f32,
    pub fail_streak: u8,
}

#[derive(Default)]
pub struct LyricsUi {
    pub for_track: Option<String>,
    pub lyrics: Load<Lyrics>,
    pub active: Option<usize>,
    pub hover: bool,
    pub user_scroll_at: Option<f64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ToastKind {
    #[default]
    Info,
    Success,
    Error,
    Dislike,
}

#[derive(Clone, Debug)]
pub enum ToastAction {
    UndoDislike(Box<Track>),
}

impl ToastAction {
    pub fn label(&self) -> S {
        match self {
            ToastAction::UndoDislike(_) => S::Undo,
        }
    }
}

#[derive(Clone, Debug)]
pub struct Toast {
    pub id: u64,
    pub text: String,
    pub kind: ToastKind,
    pub action: Option<ToastAction>,
    pub born: f64,
    pub duration: f64,
    pub error: bool,
    pub shake_at: f64,
    pub closing: bool,
    pub pop_t: f32,
    pub pop_v: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DownloadActivity {
    pub total: usize,
    pub active: usize,
    pub done: usize,
    pub failed: usize,
    pub changed_at: f64,
}

#[derive(Clone)]
pub struct Lives {
    pub clock: LiveText,
    pub remaining: LiveText,
    pub seek_dock: Live<[f32; 4]>,
    pub seek_dock_thumb: Live<[f32; 4]>,
    pub seek_np: Live<[f32; 4]>,
    pub seek_np_thumb: Live<[f32; 4]>,
    pub seek_home: Live<[f32; 4]>,
    pub seek_home_thumb: Live<[f32; 4]>,
}

#[derive(Clone, Debug)]
pub struct CardMenu {
    pub page: Page,
    pub title: String,
    pub cover: Option<String>,
    pub like_key: Option<String>,
    pub link: Option<String>,
    pub station: Option<Station>,
}

#[derive(Clone, Debug)]
pub enum Popover {
    Actions { anchor: String },
    Card { item: CardMenu, anchor: String },
    Waves { choices: Vec<WaveChoice>, anchor: String },
    Quality { anchor: String },
    Stage { anchor: String },
    Pinned { item: PinnedItem, anchor: String },
    Liked { anchor: String },
    EqPreset { anchor: String },
    OutputDevice { anchor: String },
    TrackSort { anchor: String },
    LibSort { anchor: String },
    DiscSort { anchor: String },
    Update { anchor: String },
    SleepTimer { anchor: String },
}

#[derive(Clone, Debug)]
pub struct WaveChoice {
    pub station: Station,
    pub kind: String,
    pub name: String,
}

impl Popover {
    pub fn anchor(&self) -> &str {
        match self {
            Popover::Actions { anchor }
            | Popover::Card { anchor, .. }
            | Popover::Waves { anchor, .. }
            | Popover::Quality { anchor }
            | Popover::Stage { anchor }
            | Popover::Pinned { anchor, .. }
            | Popover::Liked { anchor }
            | Popover::EqPreset { anchor }
            | Popover::OutputDevice { anchor }
            | Popover::TrackSort { anchor }
            | Popover::LibSort { anchor }
            | Popover::DiscSort { anchor }
            | Popover::Update { anchor }
            | Popover::SleepTimer { anchor } => anchor,
        }
    }
}

#[derive(Clone, Debug)]
pub struct TrackMenu {
    pub track: Track,
    pub queue_index: Option<usize>,
    pub anchor: PopupAnchor,
    pub player: bool,
    pub pl_hover: bool,
    pub pl_panel_hover: bool,
    pub pl_bridge_hover: bool,
    pub pl_pinned: bool,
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

#[derive(Clone, Debug)]
pub enum Sheet {
    Track(Box<Track>),
    Page,
}

#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ClickRipple {
    pub id: u64,
    pub key: String,
    pub origin: [f32; 2],
    pub born: f64,
    pub solid: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RowDrag {
    pub queue: bool,
    pub start: usize,
    pub cur: usize,
    pub dy: f32,
}
