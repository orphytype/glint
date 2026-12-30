use std::sync::Arc;

use glint_core::api::{Album, Artist, Playlist, SearchResult, Shelf, ShelfItem, Track, WheelItem};
use glint_core::audio::DiskCache;

use super::{LYRIC_LEAD_MS, Load, LyricsUi, State};
use crate::art::{ArtCache, COVER_CARD, COVER_LG, decode_px_for_key};
use crate::net::{self, Backend};

impl State {
    pub fn lyric_ms(&self) -> u32 {
        (self.player.pos_ms + LYRIC_LEAD_MS).min(u64::from(u32::MAX)) as u32
    }

    pub fn current(&self) -> Option<&Track> {
        self.player.index.and_then(|i| self.player.queue.get(i))
    }

    pub fn cover_key_px(template: Option<&str>, px: u32) -> Option<String> {
        template.map(|t| glint_core::api::cover::url(t, px))
    }

    pub fn cover_key(template: Option<&str>) -> Option<String> {
        Self::cover_key_px(template, COVER_CARD)
    }

    pub(crate) fn prefetch_template(&self, template: Option<&str>, lg: bool) {
        if self.headless {
            return;
        }
        let Some(tpl) = template else { return };
        let card = glint_core::api::cover::url(tpl, COVER_CARD);
        self.art.prefetch(&card);
        if lg && !cfg!(target_os = "android") {
            let large = glint_core::api::cover::url(tpl, COVER_LG);
            self.art.prefetch(&large);
        }
    }

    pub(crate) fn prefetch_tracks(&self, tracks: &[Track], limit: usize) {
        if self.headless {
            return;
        }
        for t in tracks.iter().take(limit) {
            self.prefetch_template(t.cover_template(), false);
        }
    }

    pub(crate) fn prefetch_albums(&self, albums: &[Album], limit: usize) {
        if self.headless {
            return;
        }
        for (i, a) in albums.iter().take(limit).enumerate() {
            self.prefetch_template(a.cover_template(), i < 16);
        }
    }

    pub(crate) fn prefetch_artists(&self, artists: &[Artist], limit: usize) {
        if self.headless {
            return;
        }
        for (i, a) in artists.iter().take(limit).enumerate() {
            self.prefetch_template(a.cover_template(), i < 14);
        }
    }

    pub(crate) fn prefetch_playlists(&self, playlists: &[Playlist], limit: usize) {
        if self.headless {
            return;
        }
        for (i, p) in playlists.iter().take(limit).enumerate() {
            self.prefetch_template(p.cover_template(), i < 14);
        }
    }

    pub(crate) fn prefetch_wheel(&self, items: &[WheelItem]) {
        if self.headless {
            return;
        }
        for item in items.iter().take(18) {
            self.prefetch_template(item.cover.as_deref(), false);
        }
    }

    pub(crate) fn prefetch_shelves(&self, shelves: &[Shelf]) {
        if self.headless {
            return;
        }
        let mut lg_budget = 24usize;
        for sh in shelves.iter().take(10) {
            for item in sh.items.iter().take(12) {
                let (tpl, wants_lg) = match item {
                    ShelfItem::Album(a) => (a.cover_template(), true),
                    ShelfItem::Playlist(p) => (p.cover_template(), true),
                    ShelfItem::Artist(a) => (a.cover_template(), true),
                    ShelfItem::Track(t) => (t.cover_template(), false),
                    ShelfItem::Mix(m) => (m.cover.as_deref(), false),
                };
                let lg = wants_lg && lg_budget > 0;
                if lg {
                    lg_budget -= 1;
                }
                self.prefetch_template(tpl, lg);
            }
        }
    }

    pub(crate) fn prefetch_search(&self, res: &SearchResult) {
        if self.headless {
            return;
        }
        self.prefetch_tracks(&res.tracks.results, 16);
        self.prefetch_albums(&res.albums.results, 12);
        self.prefetch_artists(&res.artists.results, 12);
        self.prefetch_playlists(&res.playlists.results, 10);
    }

    pub(crate) fn prefetch_queue(&self) {
        if self.headless {
            return;
        }
        let cur = self.player.index.unwrap_or(0);
        for (off, t) in self.player.queue.iter().skip(cur).take(20).enumerate() {
            self.prefetch_template(t.cover_template(), off < 4);
        }
    }

    pub fn load_lyrics_for_current(&mut self) {
        let Some(track) = self.current().cloned() else { return };
        if self.lyrics.for_track.as_deref() == Some(track.id.as_str()) {
            if self.lyrics_missing() && self.np_tab == super::NpTab::Lyrics {
                self.set_np_tab(super::NpTab::Closed);
            }
            return;
        }
        self.lyrics = LyricsUi { for_track: Some(track.id.clone()), lyrics: Load::Loading, active: None, hover: self.lyrics.hover, user_scroll_at: None };
        self.lyrics_gen = self.lyrics_gen.wrapping_add(1);
        let (b, fc, fc_on) = (self.backend.clone(), self.fkcensor.clone(), self.settings.fkcensor);
        let id = track.id.clone();
        let lookup_id = id.clone();
        let downloads = self.download_store.clone();
        self.job(
            async move {
                if let Some(store) = &downloads
                    && let Some(item) = store.get(&lookup_id)
                {
                    return item.lyrics;
                }
                b.lyrics(&track, &fc, fc_on).await.unwrap_or_default()
            },
            move |s, _, l| {
                if s.lyrics.for_track.as_deref() == Some(id.as_str()) {
                    let has_words = !l.instrumental && l.has_words();
                    s.lyrics.lyrics = Load::Ready(l);
                    s.lyrics.user_scroll_at = None;
                    s.ly_panel.set(has_words);
                    s.lyrics_gen = s.lyrics_gen.wrapping_add(1);
                    s.scroll_lyrics = true;
                    s.lyrics_snap = 2;
                    s.lyrics_opened_at = s.now;
                    // Permanently close the lyrics view when a track has no words so it animates
                    // back smoothly and never pops back open unexpectedly on a later track.
                    if !has_words && s.np_tab == super::NpTab::Lyrics {
                        s.set_np_tab(super::NpTab::Closed);
                    }
                }
            },
        );
    }

    pub(super) fn drive_art(&mut self) -> bool {
        for key in self.art.take_wanted() {
            if self.headless {
                #[cfg(feature = "tooling")]
                if let Some(img) = paint_fixture_cover(&key) {
                    self.art.finish(&key, Some(img), None);
                }
                continue;
            }
            spawn_cover_load(self.backend.clone(), self.art.clone(), key, self.cache.clone(), self.download_store.clone());
        }
        let landed = self.art.watched_landed();
        let fresh = landed != self.art_landed;
        self.art_landed = landed;
        let Some(track) = self.current() else { return fresh };
        let Some(tpl) = track.cover_template() else { return fresh };
        if self.palette_key.is_some() && self.palette_tpl.as_deref() == Some(tpl) {
            return fresh;
        }
        let key = glint_core::api::cover::url(tpl, COVER_CARD);
        if self.palette_key.as_deref() != Some(key.as_str()) {
            let _ = self.art.pixels(&key);
        }
        if let Some(p) = self.art.palette(&key)
            && let Some(thumb) = self.art.thumb(&key)
        {
            let tpl = tpl.to_owned();
            self.palette = p;
            self.cover_thumb = Some(thumb);
            self.palette_key = Some(key);
            self.palette_tpl = Some(tpl);
            return true;
        }
        fresh
    }
}

#[cfg(feature = "tooling")]
fn paint_fixture_cover(key: &str) -> Option<crate::art::Decoded> {
    let (hue, style, seed, size) = crate::fixtures::parse_cover_url(key)?;
    let size = size.min(decode_px_for_key(key));
    let rgba = crate::fixtures::cover_rgba(hue, style, seed, size);
    Some(crate::art::Decoded { width: size, height: size, rgba })
}

fn spawn_cover_load(backend: Backend, art: ArtCache, key: String, disk: Option<Arc<DiskCache>>, downloads: Option<Arc<crate::store::DownloadStore>>) {
    net::spawn(async move {
        let decode_px = decode_px_for_key(&key);
        let from_ram = art.encoded(&key);
        let hit = {
            let _permit = net::decode_limiter().acquire().await.ok();
            let art2 = art.clone();
            let k2 = key.clone();
            let disk2 = disk.clone();
            let dl2 = downloads.clone();
            tokio::task::spawn_blocking(move || {
                let raw = from_ram.or_else(|| disk2.as_ref().and_then(|d| d.get(&k2))).or_else(|| dl2.as_ref().and_then(|dl| dl.get_art(&k2)))?;
                let img = crate::art::decode(&raw, decode_px)?;
                art2.finish(&k2, Some(img), Some(raw));
                Some(())
            })
            .await
            .ok()
            .flatten()
            .is_some()
        };
        if hit {
            return;
        }
        if let Some(raw) = backend.image_bytes(&key).await {
            let _permit = net::decode_limiter().acquire().await.ok();
            let art2 = art.clone();
            let k2 = key.clone();
            let disk2 = disk.clone();
            let _ = tokio::task::spawn_blocking(move || {
                if let Some(img) = crate::art::decode(&raw, decode_px) {
                    if let Some(d) = disk2 {
                        let _ = d.put(&k2, &raw);
                    }
                    art2.finish(&k2, Some(img), Some(raw));
                } else {
                    art2.finish(&k2, None, None);
                }
            })
            .await;
            return;
        }
        if let Some(img) = net::decode_image(&backend, &key, decode_px).await {
            let _ = tokio::task::spawn_blocking(move || art.finish(&key, Some(img), None)).await;
        } else {
            art.finish(&key, None, None);
        }
    });
}
