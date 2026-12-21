#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Quality {
    Saver,
    Balanced,
    #[default]
    Best,
}

impl Quality {
    pub(crate) fn file_info_name(self) -> &'static str {
        match self {
            Quality::Saver => "nq",
            Quality::Balanced => "hq",
            Quality::Best => "lossless",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum SearchKind {
    #[default]
    All,
    Track,
    Album,
    Artist,
    Playlist,
}

impl SearchKind {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            SearchKind::All => "all",
            SearchKind::Track => "track",
            SearchKind::Album => "album",
            SearchKind::Artist => "artist",
            SearchKind::Playlist => "playlist",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Likeable {
    Album,
    Artist,
    Playlist,
}

impl Likeable {
    pub(super) fn names(self) -> (&'static str, &'static str) {
        match self {
            Likeable::Album => ("albums", "album-ids"),
            Likeable::Artist => ("artists", "artist-ids"),
            Likeable::Playlist => ("playlists", "playlist-ids"),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StreamInfo {
    pub urls: Vec<String>,
    pub codec: String,
    pub bitrate_kbps: u32,
    pub size_bytes: u64,
    pub key: Option<[u8; 16]>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WaveEvent {
    RadioStarted,
    TrackStarted,
    TrackFinished,
    Skip,
}

impl WaveEvent {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            WaveEvent::RadioStarted => "radioStarted",
            WaveEvent::TrackStarted => "trackStarted",
            WaveEvent::TrackFinished => "trackFinished",
            WaveEvent::Skip => "skip",
        }
    }
}
