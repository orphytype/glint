use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{Store, io};

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct HomeSnapshot {
    pub account: Option<crate::api::Account>,
    pub avatar: Option<String>,
    pub home: Vec<crate::api::Shelf>,
    pub wheel: Vec<crate::api::WheelItem>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct PlaybackSnapshot {
    pub queue: Vec<crate::api::Track>,
    pub index: usize,
    pub pos_ms: u64,
    pub wave: Option<String>,
    pub saved_at_ms: u64,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LibrarySnapshot {
    pub liked: Vec<crate::api::Track>,
    pub playlists: Vec<crate::api::Playlist>,
    pub liked_playlists: Vec<crate::api::Playlist>,
    pub albums: Vec<crate::api::Album>,
    pub artists: Vec<crate::api::Artist>,
    pub top_artists: Vec<crate::api::TopArtist>,
    pub liked_cover: Option<String>,
}

impl Store {
    fn snapshot_file(&self, name: &str) -> Option<PathBuf> {
        self.cache.as_ref().map(|d| d.join(name))
    }

    pub fn load_home_snapshot(&self) -> Option<HomeSnapshot> {
        let bytes = std::fs::read(self.snapshot_file("home.json")?).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn library_snapshot_path(&self) -> Option<PathBuf> {
        self.snapshot_file("library.json")
    }

    pub fn read_library_snapshot(path: &Path) -> Option<LibrarySnapshot> {
        serde_json::from_slice(&std::fs::read(path).ok()?).ok()
    }

    pub fn save_snapshot<T: Serialize + Send + 'static>(&self, name: &'static str, value: T) {
        let Some(path) = self.snapshot_file(name) else { return };
        io::enqueue_json(path, value);
    }

    pub fn load_playback(&self) -> Option<PlaybackSnapshot> {
        let bytes = std::fs::read(self.snapshot_file("playback.json")?).ok()?;
        serde_json::from_slice(&bytes).ok()
    }

    pub fn save_playback(&self, snap: &PlaybackSnapshot) {
        let Some(path) = self.snapshot_file("playback.json") else { return };
        if let Some(dir) = path.parent()
            && !dir.is_dir()
        {
            let _ = std::fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_vec(snap) {
            io::write_atomic(&path, &json);
        }
    }

    pub fn save_playback_async(&self, snap: PlaybackSnapshot) {
        self.save_snapshot("playback.json", snap);
    }

    pub fn clear_snapshots(&self) {
        for name in ["home.json", "library.json", "playback.json"] {
            if let Some(p) = self.snapshot_file(name) {
                let _ = std::fs::remove_file(p);
            }
        }
    }
}
