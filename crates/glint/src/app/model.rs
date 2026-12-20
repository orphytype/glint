//! Domain models for playback, library, overlays, and live bindings.

use std::cell::RefCell;

use rune::{Live, LiveText, PopupAnchor, TextEdit};
use ym_api::{Album, Artist, Lyrics, Playlist, Track};
use ym_audio::{Engine, EqSettings};

use super::types::{AlbumSort, ArtistSort, DiscKind, DislikeTab, DownloadManagerTab, LibTab, Load, Page, PinnedItem, PlaylistSort, PlaylistTab, TrackSort};
use crate::i18n::{Lang, S};
use crate::store::Repeat;

/// Where what plays came from, as the player names it.
#[derive(Clone, Debug, PartialEq)]
pub struct PlayingFrom {
    /// My Wave (a mood or a wave by something), or a list.
    pub wave: bool,
    /// Kind label ("Album", "My Wave by artist"), kept as a key so it follows language changes.
    pub kind: S,
    pub name: FromName,
    pub page: Option<Page>,
}

/// What the source badge calls what plays: raw text or a localized string key.
#[derive(Clone, Debug, PartialEq)]
pub enum FromName {
    Text(String),
    Word(S),
}

impl PlayingFrom {
    /// Short, scannable source label for pills in Now Playing and on Home: omits verbose prefixes
    /// (since the pill shows a matching kind icon) so the badge never outgrows the track title.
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
    /// Collection search query, active genre/mood chip (`""` = all), and cached matching/sorted
    /// indices for liked tracks.
    pub filter: TextEdit,
    pub search_open: bool,
    pub track_filter: String,
    pub dl_track_filter: String,
    pub shown: RefCell<Vec<usize>>,
    /// Cache key for `shown`: trimmed query, genre/mood chip, active sort, track slice pointer, and length.
    pub shown_key: RefCell<(String, String, TrackSort, usize, usize)>,
    /// Cached filtered/ordered downloaded tracks for O(1) virtualized row indexing.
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
    /// Whether `playlists` came from the service this session (not only from the snapshot).
    pub playlists_fresh: bool,
    /// Whether liked albums, artists, top artists, and the Liked cover came from the service this session.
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
    /// Last non-zero volume before muting, restored on unmute in the player and tray.
    pub unmuted_volume: f32,
    /// The user wants sound (not paused).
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
    /// True when the user clicked Next at the end of a Wave queue and is waiting for the next batch.
    pub wave_advance_pending: bool,
    /// Incremented on every wave start so stale batches from replaced waves are ignored.
    pub wave_gen: u64,
    /// The user cleared the upcoming queue. While set, the queue is not refilled ahead.
    pub queue_cleared: bool,
    /// App time before which a failed or empty queue refill is not retried.
    pub queue_retry_at: f64,
    /// Consecutive refill batches that brought no new tracks. A few in a row are retried
    /// (the session advances per call); more than that pauses refills briefly.
    pub queue_empty_streak: u32,
    pub sim_started: bool,
    pub eq: EqSettings,
    /// Start position for the restored track when its audio first arrives.
    pub resume_ms: Option<u64>,
    /// A seek the engine has not caught up with yet, and when it was made.
    pub seek_hold: Option<(u64, f64)>,
    /// Format and bitrate of the audio currently loaded in the engine.
    pub current_audio: Option<crate::net::StreamQuality>,
    /// Format and bitrate of the prefetched next track (`next`).
    pub next_audio: Option<crate::net::StreamQuality>,
    /// Backing audio stream for the current track (polled for buffered progress).
    pub stream_data: Option<ym_audio::AudioData>,
    /// Backing audio stream for the prefetched next track.
    pub next_stream_data: Option<ym_audio::AudioData>,
    /// Fraction of the current track's audio buffered so far (`0.0..=1.0`).
    pub buffered_frac: f32,
    /// Consecutive track load/decode failures in a row; caps automatic skipping so an offline or
    /// I/O error cannot spin through the entire queue.
    pub fail_streak: u8,
}

#[derive(Default)]
pub struct LyricsUi {
    pub for_track: Option<String>,
    pub lyrics: Load<Lyrics>,
    pub active: Option<usize>,
    /// True while the pointer hovers over the lyrics panel, softly revealing past lines.
    pub hover: bool,
    /// App clock (`State::now`) of the user's most recent manual scroll inside the lyrics panel.
    /// Auto-scrolling pauses for 4 seconds after manual scrolling and then returns to the active line.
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

/// Values that change every frame; bound to elements without re-running the view.
#[derive(Clone)]
pub struct Lives {
    pub clock: LiveText,
    pub remaining: LiveText,
    /// Native seek-bar fill rect `[x, y, w, h]` for the dock when shaders are off.
    pub seek_dock: Live<[f32; 4]>,
    /// Native seek-bar thumb rect `[x, y, w, h]` for the dock when shaders are off.
    pub seek_dock_thumb: Live<[f32; 4]>,
    /// Native seek-bar fill rect `[x, y, w, h]` for Now Playing when shaders are off.
    pub seek_np: Live<[f32; 4]>,
    /// Native seek-bar thumb rect `[x, y, w, h]` for Now Playing when shaders are off.
    pub seek_np_thumb: Live<[f32; 4]>,
    /// Native seek-bar fill rect `[x, y, w, h]` for Home's inline progress bar.
    pub seek_home: Live<[f32; 4]>,
    /// Native seek-bar thumb rect `[x, y, w, h]` for Home's inline progress bar.
    pub seek_home_thumb: Live<[f32; 4]>,
}

/// Context menu metadata for an album or playlist card's hover `"..."` button.
#[derive(Clone, Debug)]
pub struct CardMenu {
    pub page: Page,
    pub title: String,
    pub cover: Option<String>,
    pub like_key: Option<String>,
    pub link: Option<String>,
    pub station: Option<Station>,
}

/// What a popover lists.
#[derive(Clone, Debug)]
pub enum Popover {
    /// Actions for the open album, playlist or artist ("..." beside its buttons).
    Actions { anchor: String },
    /// Actions for a media card's hover `"..."` button.
    Card { item: CardMenu, anchor: String },
    /// Waves offered by a wave card's arrow: by track, by artist, by release.
    Waves { choices: Vec<WaveChoice>, anchor: String },
    /// Audio quality for the next track load.
    Quality { anchor: String },
    /// Now Playing backdrop style (`Settings::stage`).
    Stage { anchor: String },
    /// Actions for a cover in the pinned-items rail.
    Pinned { item: PinnedItem, anchor: String },
    /// Actions for the liked tracks collection.
    Liked { anchor: String },
    /// Equalizer presets, from Settings.
    EqPreset { anchor: String },
    /// Desktop audio output device picker, from Settings.
    OutputDevice { anchor: String },
    /// Track sort order for the open page.
    TrackSort { anchor: String },
    /// Track sort order for Liked tracks in Library.
    LibSort { anchor: String },
    /// Release sort order and kind filter on an artist page.
    DiscSort { anchor: String },
    /// Available app update summary and install action from the title bar icon.
    Update { anchor: String },
    /// Sleep timer duration picker.
    SleepTimer { anchor: String },
}

/// One wave option in a wave card popover.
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

/// Context menu for a single track, anchored to a cursor point or element key.
#[derive(Clone, Debug)]
pub struct TrackMenu {
    pub track: Track,
    pub queue_index: Option<usize>,
    pub anchor: PopupAnchor,
    /// Opened from the player bar or Now Playing, which already expose play and queue controls.
    pub player: bool,
    /// Hover over the "Add to playlist" row (the same flag follows the pointer across the
    /// gap bridge into the submenu).
    pub pl_hover: bool,
    /// Hover over the "Add to playlist" submenu panel itself.
    pub pl_panel_hover: bool,
    /// Hover over the gap bridge between the row and the submenu panel. Each surface keeps
    /// its own flag: the row, bridge and panel hand hover to each other, and a shared flag
    /// would let a leave event from the previous surface clear the next surface's hover.
    pub pl_bridge_hover: bool,
    /// The submenu was pinned open by clicking its row (for touch and keyboard users).
    pub pl_pinned: bool,
}

/// A wave seeded by a single track, artist, album, or the user's collection.
#[derive(Clone, Debug, PartialEq)]
pub enum Station {
    Track(String),
    Artist(String),
    Album(String),
    Collection,
}

impl Station {
    /// Its wave preset id for `net::Backend::wave`.
    pub fn id(&self) -> String {
        match self {
            Station::Track(id) => format!("track:{id}"),
            Station::Artist(id) => format!("artist:{id}"),
            Station::Album(id) => format!("album:{id}"),
            Station::Collection => "collection".to_owned(),
        }
    }

    /// Whether `preset` matches this station.
    pub fn is(&self, preset: &str) -> bool {
        self.id() == preset
    }
}

/// What the details drawer ("Details") displays.
#[derive(Clone, Debug)]
pub enum Sheet {
    Track(Box<Track>),
    /// The open album, playlist or artist (`State::detail`).
    Page,
}

/// Active boundless click-glow ripple mounted directly inside the pressed button.
#[allow(dead_code)]
#[derive(Clone, Debug)]
pub struct ClickRipple {
    pub id: u64,
    /// Element key (`El::key_ref`) so the ripple follows the button's position, clip, opacity,
    /// and unmounts automatically when the button leaves the view.
    pub key: String,
    /// Normalized click origin `[0..1, 0..1]` inside the button.
    pub origin: [f32; 2],
    /// App clock (`State::now`) when the press started.
    pub born: f64,
    /// True on solid high-contrast buttons (e.g. primary white button in dark mode).
    pub solid: bool,
}

/// Active track row drag-and-drop reorder state.
#[derive(Clone, Debug, PartialEq)]
pub struct RowDrag {
    /// Whether dragging in the play queue (`true`) or the open playlist (`false`).
    pub queue: bool,
    /// Row index where the drag started.
    pub start: usize,
    /// Current index of the dragged track after live swaps.
    pub cur: usize,
    /// Total vertical pointer displacement (`Drag.dy`).
    pub dy: f32,
}
