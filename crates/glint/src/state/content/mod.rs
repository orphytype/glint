mod detail;

use glint_core::api::Track;

use super::{DownloadState, LibTab, Load, Page, State};
use crate::i18n::{Lang, S};

pub fn playlist_owner_display(owner: Option<&glint_core::api::Owner>, lang: Lang) -> (String, bool) {
    let Some(o) = owner else {
        return (String::new(), false);
    };
    let login = o.login.trim();
    let name = o.name.as_deref().map(str::trim).unwrap_or("");
    let is_ym = login.starts_with("yamusic-") || login.eq_ignore_ascii_case("music-blog") || login.eq_ignore_ascii_case("yandexmusic") || name.starts_with("yamusic-");
    if is_ym {
        return (S::YandexMusic.get(lang).to_owned(), true);
    }
    let label = if !name.is_empty() { name } else { login };
    (label.to_owned(), false)
}

fn shuffle_with_seed<T>(slice: &mut [T], mut seed: u64) {
    if slice.len() <= 1 {
        return;
    }
    if seed == 0 {
        seed = 0x9e37_79b9_7f4a_7c15;
    }
    for i in (1..slice.len()).rev() {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        let r = seed.wrapping_mul(0x2545_f491_4f6c_dd1d);
        let j = (r as usize) % (i + 1);
        slice.swap(i, j);
    }
}

pub(in crate::state) fn filter_wheel_waves(items: Vec<glint_core::api::WheelItem>) -> Vec<glint_core::api::WheelItem> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for item in items {
        let key = item.key();
        if item.name.trim().is_empty() || !seen.insert(key) {
            continue;
        }
        out.push(item);
    }
    out
}

impl State {
    pub fn reload_content(&mut self) {
        if !matches!(self.home, Load::Ready(_)) {
            self.home = Load::Loading;
        }
        if !matches!(self.library.tracks, Load::Ready(_)) {
            self.library.tracks = Load::Loading;
        }
        if !matches!(self.library.playlists, Load::Ready(_)) {
            self.library.playlists = Load::Idle;
        }
        if !matches!(self.library.albums, Load::Ready(_)) {
            self.library.albums = Load::Idle;
        }
        if !matches!(self.library.artists, Load::Ready(_)) {
            self.library.artists = Load::Idle;
        }
        if !matches!(self.library.top_artists, Load::Ready(_)) {
            self.library.top_artists = Load::Idle;
        }
        if !matches!(self.library.liked_playlists, Load::Ready(_)) {
            self.library.liked_playlists = Load::Idle;
        }
        self.library.collections_fresh = false;
        let (b, uid) = (self.backend.clone(), self.account.as_ref().map_or(0, |a| a.uid));
        let (fc, fc_on) = (self.fkcensor.clone(), self.settings.fkcensor);
        let b2 = b.clone();
        let b3 = b.clone();
        self.job(async move { b2.home().await }, |s, _, res| match res {
            Ok(v) => {
                s.prefetch_shelves(&v);
                s.home = Load::Ready(v);
                s.save_home_snapshot();
            }
            Err(e) => {
                s.error_toast(&e);
                if !matches!(s.home, Load::Ready(_)) {
                    s.home = Load::Failed(e.to_string());
                }
            }
        });
        self.refresh_wheel_waves();
        self.job(async move { b.liked_tracks(uid, &fc, fc_on).await }, move |s, _, res| match res {
            Ok(v) => {
                s.unliked_kept.clear();
                s.liked = v.iter().map(|t| t.id.clone()).collect();
                s.prefetch_tracks(&v, 36);
                s.library.tracks = Load::Ready(v);
                s.save_library_snapshot();
            }
            Err(_) if matches!(s.library.tracks, Load::Ready(_)) => {}
            Err(e) => {
                let offline: Vec<Track> =
                    s.download_order.iter().filter(|id| matches!(s.downloads.get(*id), Some(DownloadState::Done))).filter_map(|id| s.downloaded_tracks.get(id).cloned()).collect();
                if !offline.is_empty() {
                    s.liked = offline.iter().map(|t| t.id.clone()).collect();
                    s.library.tracks = Load::Ready(offline);
                } else {
                    s.library.tracks = Load::Failed(e.to_string());
                }
            }
        });
        if uid > 0 {
            self.job(async move { b3.disliked_tracks(uid).await }, |s, _, res| {
                if let Ok(v) = res {
                    s.disliked = v.iter().map(|t| t.id.clone()).collect();
                    s.library.disliked_tracks = Load::Ready(v);
                }
            });
        }
        self.preload_library();
        self.backfill_offline_art();
    }

    pub fn retry_current_page(&mut self) {
        if let Some(mv) = self.mix_view.clone()
            && matches!(self.page, Page::Explore | Page::Search)
        {
            self.open_mix(mv.title, mv.target, mv.cover, mv.color);
            return;
        }
        match self.page.clone() {
            Page::Album(id) => self.open_album(&id),
            Page::Artist(id) => self.open_artist(&id),
            Page::Playlist(uid, kind) => self.open_playlist(uid, kind),
            Page::Search => {
                let q = self.search.query.clone();
                if !q.is_empty() {
                    self.run_search(q);
                } else {
                    self.reload_content();
                }
            }
            Page::Library => {
                self.reload_content();
                let tab = self.library.tab;
                self.load_library_tab(tab);
            }
            _ => self.reload_content(),
        }
    }

    pub fn refresh_wheel_waves(&mut self) {
        let show_bones = self.wheel_waves.is_empty();
        let seeds = if self.wave_choice == "onyourwave" { Vec::new() } else { self.wave_seeds(&self.wave_choice) };
        self.refresh_wheel_waves_for(&seeds, show_bones);
    }

    pub fn refresh_wheel_waves_for(&mut self, seeds: &[String], show_bones: bool) {
        self.wheel_gen = self.wheel_gen.wrapping_add(1);
        let wheel_gen = self.wheel_gen;
        if show_bones {
            let n = self.wheel_waves.len();
            if n > 0 {
                let base = self.wave_arc.round() as isize;
                for off in -3isize..=3 {
                    let idx = (base + off).rem_euclid(n as isize) as usize;
                    let key = self.wheel_waves[idx].key();
                    if key != "onyourwave" && !self.wheel_seen.contains(&key) {
                        self.wheel_seen.push(key);
                    }
                }
                if self.wheel_seen.len() > 24 {
                    let drop_n = self.wheel_seen.len() - 24;
                    self.wheel_seen.drain(..drop_n);
                }
            }
            self.wheel_loading = true;
            self.wave_arc = 0.0;
            self.wave_arc_to = 0.0;
            self.wave_arc_vel = 0.0;
        }
        let b = self.backend.clone();
        let seeds = seeds.to_vec();
        self.job(async move { b.wheel(&seeds).await }, move |s, _, res| {
            if s.wheel_gen != wheel_gen {
                return;
            }
            s.wheel_loading = false;
            if let Ok(items) = res {
                let mut filtered = filter_wheel_waves(items);
                if !filtered.is_empty() {
                    if show_bones {
                        let mix_seed = wheel_gen.wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ s.now.to_bits() ^ s.home_seed;
                        let active = s.wave_choice.clone();
                        let seen: std::collections::HashSet<&str> = s.wheel_seen.iter().map(String::as_str).collect();
                        let mut accent_item: Option<glint_core::api::WheelItem> = None;
                        let mut fresh_items = Vec::new();
                        let mut repeat_items = Vec::new();
                        for it in filtered.drain(..) {
                            if it.control_accent {
                                accent_item = Some(it);
                                continue;
                            }
                            let key = it.key();
                            if active != "onyourwave" && key == active {
                                repeat_items.push(it);
                            } else if !seen.contains(key.as_str()) {
                                fresh_items.push(it);
                            } else {
                                repeat_items.push(it);
                            }
                        }
                        let fresh_artists = fresh_items.iter().filter(|w| w.round).count();
                        if fresh_artists < 2 {
                            let existing: std::collections::HashSet<String> = fresh_items.iter().chain(repeat_items.iter()).map(glint_core::api::WheelItem::key).collect();
                            let mut pool: Vec<glint_core::api::Artist> = Vec::new();
                            if let Some(ar) = s.library.artists.get() {
                                pool.extend(ar.iter().cloned());
                            }
                            if let Some(top) = s.library.top_artists.get() {
                                for ta in top {
                                    if !pool.iter().any(|x| x.id == ta.artist.id) {
                                        pool.push(ta.artist.clone());
                                    }
                                }
                            }
                            pool.retain(|a| {
                                !a.id.is_empty()
                                    && !a.name.is_empty()
                                    && !a.is_various()
                                    && !seen.contains(format!("artist:{}", a.id).as_str())
                                    && !existing.contains(&format!("artist:{}", a.id))
                                    && format!("artist:{}", a.id) != active
                            });
                            shuffle_with_seed(&mut pool, mix_seed ^ 0xa5a5_5a5a);
                            let desc = match s.lang {
                                Lang::Ru => "В стиле артиста",
                                Lang::En => "Artist style",
                            };
                            for a in pool.into_iter().take(3 - fresh_artists.min(3)) {
                                fresh_items.push(glint_core::api::WheelItem {
                                    name: a.name.clone(),
                                    description: desc.to_owned(),
                                    cover: a.cover_template().map(str::to_owned),
                                    round: true,
                                    control_accent: false,
                                    color: None,
                                    seeds: vec![format!("artist:{}", a.id)],
                                });
                            }
                        }
                        shuffle_with_seed(&mut fresh_items, mix_seed);
                        shuffle_with_seed(&mut repeat_items, mix_seed ^ 0x517c_c1b7_2722_0a95);
                        let mut out = fresh_items;
                        out.extend(repeat_items);
                        if let Some(acc) = accent_item {
                            let at = 2.min(out.len());
                            out.insert(at, acc);
                        }
                        filtered = out;
                    }
                    s.prefetch_wheel(&filtered);
                    s.wheel_waves = filtered;
                    s.sync_wave_name_from_wheel();
                    s.save_home_snapshot();
                }
            }
        });
    }

    pub fn refresh_playlists(&mut self) {
        let (b, uid) = (self.backend.clone(), self.account.as_ref().map_or(0, |a| a.uid));
        if !matches!(self.library.playlists, Load::Ready(_)) {
            self.library.playlists = Load::Loading;
        }
        self.job(async move { b.playlists(uid).await }, |s, _, res| match res {
            Ok(v) => {
                s.prefetch_playlists(&v, 24);
                s.library.playlists = Load::Ready(v);
                s.library.playlists_fresh = true;
                s.save_library_snapshot();
            }
            Err(e) if !matches!(s.library.playlists, Load::Ready(_)) => s.library.playlists = Load::Failed(e.to_string()),
            Err(_) => {}
        });
    }

    pub fn load_library_tab(&mut self, tab: LibTab) {
        if self.library.tab != tab {
            let prev = self.library.tab;
            if prev == LibTab::Tracks || (prev == LibTab::Overview && tab != LibTab::Tracks) {
                self.flush_unliked_kept();
            }
            let dir = if tab == LibTab::Overview {
                -1.0
            } else if prev == LibTab::Overview {
                1.0
            } else {
                0.0
            };
            self.save_scroll_key(prev.scroll_key());
            self.art.bump_page();
            self.art_trim_at = Some(self.now + 0.35);
            self.library.filter.clear();
            self.library.search_open = false;
            if tab == LibTab::Overview {
                self.restore_scroll_key(tab.scroll_key());
            } else {
                self.reset_scroll_key(tab.scroll_key());
            }
            if self.page == Page::Library {
                self.kick_page_transition(dir);
            }
        }
        self.library.tab = tab;
        self.preload_library();
        if tab == LibTab::Dislikes {
            self.load_dislikes();
        }
    }

    pub fn load_dislikes(&mut self) {
        let Some(uid) = self.account.as_ref().map(|a| a.uid) else { return };
        let b = self.backend.clone();
        if matches!(self.library.disliked_tracks, Load::Idle | Load::Failed(_)) {
            self.library.disliked_tracks = Load::Loading;
            let b2 = b.clone();
            self.job(async move { b2.disliked_tracks(uid).await }, |s, _, res| match res {
                Ok(v) => {
                    s.disliked = v.iter().map(|t| t.id.clone()).collect();
                    s.library.disliked_tracks = Load::Ready(v);
                }
                Err(e) => s.library.disliked_tracks = Load::Failed(e.to_string()),
            });
        }
        if matches!(self.library.disliked_artists, Load::Idle | Load::Failed(_)) {
            self.library.disliked_artists = Load::Loading;
            self.job(async move { b.disliked_artists(uid).await }, |s, _, res| match res {
                Ok(v) => {
                    s.disliked_artists = v.iter().map(|a| a.id.clone()).collect();
                    s.library.disliked_artists = Load::Ready(v);
                }
                Err(e) => s.library.disliked_artists = Load::Failed(e.to_string()),
            });
        }
    }

    pub fn undislike_track(&mut self, track: &Track) {
        let id = track.id.clone();
        self.disliked.remove(&id);
        if let Load::Ready(list) = &mut self.library.disliked_tracks {
            list.retain(|t| t.id != id);
        }
        let (b, uid, t) = (self.backend.clone(), self.account.as_ref().map_or(0, |a| a.uid), track.clone());
        let text = self.tr(S::RemovedFromDislikes);
        self.toast_success_in(crate::app::ToastGroup::Dislike, text);
        let rollback_id = id;
        self.job(async move { b.undislike_track(uid, &t).await }, move |s, _, res| {
            if let Err(e) = res {
                s.disliked.insert(rollback_id);
                s.library.disliked_tracks = Load::Idle;
                s.error_toast(&e);
            }
        });
    }

    pub fn is_artist_disliked(&self, id: &str) -> bool {
        self.disliked_artists.contains(id)
    }

    pub fn dislike_artist(&mut self, artist: &glint_core::api::Artist) {
        let id = artist.id.clone();
        self.disliked_artists.insert(id.clone());
        let like_key = format!("artist:{id}");
        self.liked_items.remove(&like_key);
        if let Load::Ready(list) = &mut self.library.artists {
            list.retain(|a| a.id != id);
        }
        if let Load::Ready(list) = &mut self.library.disliked_artists {
            list.retain(|a| a.id != id);
            list.insert(0, artist.clone());
        }
        crate::haptic::medium();
        let (b, uid) = (self.backend.clone(), self.account.as_ref().map_or(0, |a| a.uid));
        let text = match self.lang {
            Lang::Ru => "Исполнитель добавлен в «Не нравится»",
            Lang::En => "Artist added to dislikes",
        };
        self.toast_in(crate::app::ToastGroup::Dislike, text);
        let rollback_id = id.clone();
        self.job(async move { b.dislike_artist(uid, &id).await }, move |s, _, res| {
            if let Err(e) = res {
                s.disliked_artists.remove(&rollback_id);
                s.library.disliked_artists = Load::Idle;
                s.error_toast(&e);
            }
        });
    }

    pub fn toggle_detail_dislike_artist(&mut self) {
        let Some(Page::Artist(id)) = self.detail.page.clone() else { return };
        let artist = glint_core::api::Artist { id: id.clone(), name: self.detail.title.clone(), og_image: self.detail.cover.clone(), ..Default::default() };
        if self.is_artist_disliked(&id) {
            self.undislike_artist(&artist);
        } else {
            self.dislike_artist(&artist);
        }
    }

    pub fn undislike_artist(&mut self, artist: &glint_core::api::Artist) {
        let id = artist.id.clone();
        self.disliked_artists.remove(&id);
        if let Load::Ready(list) = &mut self.library.disliked_artists {
            list.retain(|a| a.id != id);
        }
        let (b, uid) = (self.backend.clone(), self.account.as_ref().map_or(0, |a| a.uid));
        let text = self.tr(S::RemovedFromDislikes);
        self.toast_success_in(crate::app::ToastGroup::Dislike, text);
        let rollback_id = id.clone();
        self.job(async move { b.undislike_artist(uid, &id).await }, move |s, _, res| {
            if let Err(e) = res {
                s.disliked_artists.insert(rollback_id);
                s.library.disliked_artists = Load::Idle;
                s.error_toast(&e);
            }
        });
    }

    pub fn downloaded_list(&self) -> Vec<Track> {
        let mut seen = std::collections::HashSet::with_capacity(self.download_order.len());
        self.download_order
            .iter()
            .filter(|id| matches!(self.downloads.get(*id), Some(DownloadState::Done)) && seen.insert(id.as_str()))
            .filter_map(|id| self.downloaded_tracks.get(id).cloned())
            .collect()
    }

    pub fn ensure_downloaded_shown(&self) -> usize {
        let active_dl = (self.page == Page::Library && self.library.tab == LibTab::Downloads) || self.page == Page::Downloads;
        let q = if active_dl { self.library.filter.text.trim().to_owned() } else { String::new() };
        let flt = if active_dl { self.library.dl_track_filter.clone() } else { String::new() };
        let sort = if active_dl { self.library.dl_sort } else { super::TrackSort::Original };
        let key = (self.download_order.len(), self.downloaded_tracks.len(), q.clone(), flt.clone(), sort);
        let mut cached_key = self.library.downloaded_key.borrow_mut();
        let mut cached = self.library.downloaded_shown.borrow_mut();
        if *cached_key != key {
            let all = self.downloaded_list();
            let mut indices: Vec<usize> = if q.is_empty() {
                (0..all.len()).collect()
            } else {
                match crate::fuzzy_match::Query::new(&q) {
                    None => (0..all.len()).collect(),
                    Some(qr) => crate::fuzzy_match::best(all.iter().map(|t| {
                        let f = crate::ui::kit::track_fields(t);
                        qr.tier(&f.iter().map(String::as_str).collect::<Vec<_>>())
                    })),
                }
            };
            if !flt.is_empty() {
                indices.retain(|&i| crate::ui::pages::track_matches_filter(&all[i], &flt));
            }
            sort.sort_indices(&all, &mut indices);
            *cached = indices.into_iter().filter_map(|i| all.get(i).cloned()).collect();
            *cached_key = key;
        }
        cached.len()
    }

    pub fn preload_library(&mut self) {
        let Some(uid) = self.account.as_ref().map(|a| a.uid) else { return };
        if !self.library.playlists_fresh && !self.library.playlists.is_loading() {
            self.refresh_playlists();
        }
        if self.library.collections_fresh {
            return;
        }
        self.library.collections_fresh = true;
        let b = self.backend.clone();
        if !matches!(self.library.albums, Load::Ready(_)) {
            self.library.albums = Load::Loading;
        }
        let b2 = b.clone();
        self.job(async move { b2.liked_albums(uid).await }, |s, _, res| match res {
            Ok(v) => {
                s.prefetch_albums(&v, 24);
                s.library.albums = Load::Ready(v);
                s.save_library_snapshot();
            }
            Err(e) => {
                s.library.collections_fresh = false;
                if !matches!(s.library.albums, Load::Ready(_)) {
                    s.library.albums = Load::Failed(e.to_string());
                }
            }
        });
        if !matches!(self.library.artists, Load::Ready(_)) {
            self.library.artists = Load::Loading;
        }
        let b3 = b.clone();
        self.job(async move { b3.liked_artists(uid).await }, |s, _, res| match res {
            Ok(v) => {
                s.prefetch_artists(&v, 24);
                s.library.artists = Load::Ready(v);
                s.save_library_snapshot();
            }
            Err(e) => {
                s.library.collections_fresh = false;
                if !matches!(s.library.artists, Load::Ready(_)) {
                    s.library.artists = Load::Failed(e.to_string());
                }
            }
        });
        if !matches!(self.library.top_artists, Load::Ready(_)) {
            self.library.top_artists = Load::Loading;
        }
        let b4 = b.clone();
        self.job(async move { b4.top_artists(20).await }, |s, _, res| match res {
            Ok(v) => {
                for (i, ta) in v.iter().take(16).enumerate() {
                    s.prefetch_template(ta.artist.cover_template(), i < 10);
                }
                s.library.top_artists = Load::Ready(v);
                s.save_library_snapshot();
            }
            Err(_) => {
                if !matches!(s.library.top_artists, Load::Ready(_)) {
                    s.library.top_artists = Load::Ready(Vec::new());
                }
            }
        });
        if !matches!(self.library.liked_playlists, Load::Ready(_)) {
            self.library.liked_playlists = Load::Loading;
        }
        let b5 = b.clone();
        self.job(async move { b5.liked_playlists(uid).await }, |s, _, res| match res {
            Ok(v) => {
                s.prefetch_playlists(&v, 20);
                s.library.liked_playlists = Load::Ready(v);
                s.save_library_snapshot();
            }
            Err(_) => {
                if !matches!(s.library.liked_playlists, Load::Ready(_)) {
                    s.library.liked_playlists = Load::Ready(Vec::new());
                }
            }
        });
        let b6 = b.clone();
        if !matches!(self.library.presaves, Load::Ready(_)) {
            self.library.presaves = Load::Loading;
        }
        self.job(async move { b6.presaves(uid).await }, |s, _, res| match res {
            Ok(mut v) => {
                v.retain(|a| !crate::core::calendar::is_album_released(a));
                s.presaved_ids = v.iter().map(|a| a.id.clone()).collect();
                s.prefetch_albums(&v, 16);
                s.library.presaves = Load::Ready(v);
            }
            Err(_) => {
                if !matches!(s.library.presaves, Load::Ready(_)) {
                    s.library.presaves = Load::Ready(Vec::new());
                }
            }
        });
        self.job(async move { b.liked_cover(uid).await }, |s, _, res| {
            if let Ok(Some(tpl)) = res
                && s.library.liked_cover.as_deref() != Some(tpl.as_str())
            {
                s.prefetch_template(Some(&tpl), true);
                s.library.liked_cover = Some(tpl);
                s.save_library_snapshot();
            }
        });
    }

    pub fn is_presaved(&self, album_id: &str) -> bool {
        self.presaved_ids.contains(album_id)
    }

    pub fn toggle_presave(&mut self, album_id: &str, preview: Option<glint_core::api::Album>) {
        let id = album_id.to_owned();
        if id.is_empty() {
            return;
        }
        let add = !self.presaved_ids.contains(&id);
        if add {
            self.presaved_ids.insert(id.clone());
            if let Load::Ready(v) = &mut self.library.presaves
                && !v.iter().any(|a| a.id == id)
                && let Some(mut al) = preview.clone()
            {
                al.upcoming = true;
                v.insert(0, al);
            }
        } else {
            self.presaved_ids.remove(&id);
            if let Load::Ready(v) = &mut self.library.presaves {
                v.retain(|a| a.id != id);
            }
        }
        let text = self.tr(if add { S::PresaveAdded } else { S::PresaveRemoved });
        self.toast(text);
        let (b, uid) = (self.backend.clone(), self.account.as_ref().map_or(0, |a| a.uid));
        let id_job = id.clone();
        self.job(async move { b.set_presave(uid, &id_job, add).await }, move |s, _, res| {
            if let Err(e) = res {
                if add {
                    s.presaved_ids.remove(&id);
                    if let Load::Ready(v) = &mut s.library.presaves {
                        v.retain(|a| a.id != id);
                    }
                } else {
                    s.presaved_ids.insert(id.clone());
                    if let Load::Ready(v) = &mut s.library.presaves
                        && !v.iter().any(|a| a.id == id)
                        && let Some(mut al) = preview
                    {
                        al.upcoming = true;
                        v.insert(0, al);
                    }
                }
                s.error_toast(&e);
            }
        });
    }

    pub fn open_mix(&mut self, title: String, target: String, cover: Option<String>, color: Option<String>) {
        if target.trim().is_empty() {
            return;
        }
        let next_gen = self.mix_view.as_ref().map_or(1, |m| m.generation.wrapping_add(1));
        self.mix_view = Some(super::MixBrowse { title, target: target.clone(), cover, color, shelves: Load::Loading, generation: next_gen });
        self.reset_scroll_key("mix-browse");
        self.kick_page_transition(1.0);
        let b = self.backend.clone();
        self.job(async move { b.mix_collection(&target).await }, move |s, _, res| {
            if let Ok(v) = &res {
                s.prefetch_shelves(v);
            }
            let Some(mv) = s.mix_view.as_mut().filter(|m| m.generation == next_gen) else { return };
            match res {
                Ok(v) => mv.shelves = Load::Ready(v),
                Err(e) => {
                    mv.shelves = Load::Failed(e.to_string());
                    s.error_toast(&e);
                }
            }
        });
    }

    pub fn close_mix(&mut self) {
        if self.mix_view.take().is_some() {
            self.kick_page_transition(-1.0);
        }
    }

    pub fn liked_link(&self) -> Option<String> {
        let login = self.account.as_ref().map(|a| a.login.trim()).filter(|l| !l.is_empty())?;
        Some(format!("https://music.yandex.ru/users/{login}/playlists/3"))
    }
}
