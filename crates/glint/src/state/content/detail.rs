use glint_core::api::{Album, ArtistPage, Playlist, Track};

use super::playlist_owner_display;
use crate::app::{Detail, FromName, Load, Page, PlayingFrom, Source, State};
use crate::i18n::S;

impl State {
    pub(crate) fn begin_detail(&mut self, page: Page) -> u64 {
        let is_artist = matches!(page, Page::Artist(_));
        self.detail = Detail { page: Some(page), generation: self.detail.generation + 1, state: Load::Loading, is_artist, ..Detail::default() };
        self.detail.generation
    }

    pub(crate) fn show_album(&mut self, a: Album) {
        let had_various = a.artists.iter().any(glint_core::api::Artist::is_various);
        let released_meta = crate::core::calendar::is_album_released(&a);
        self.detail.cover = a.cover_template().map(str::to_owned);
        self.detail.tracks = a.tracks().cloned().collect();
        let real_artists: Vec<glint_core::api::Artist> = a.artists.into_iter().filter(|r| !r.is_various()).collect();
        self.detail.like_key = Some(format!("album:{}", a.id));
        self.detail.album_id = Some(a.id.clone());
        let has_tracks = !self.detail.tracks.is_empty();
        let released = has_tracks || released_meta;
        if released
            && self.presaved_ids.remove(&a.id)
            && let Load::Ready(v) = &mut self.library.presaves
        {
            v.retain(|p| p.id != a.id);
        }
        self.detail.is_upcoming = !released && (a.upcoming || self.presaved_ids.contains(&a.id) || (a.available == Some(false) && !has_tracks));
        self.detail.link = Some(format!("https://music.yandex.ru/album/{}", a.id));
        self.detail.artist = real_artists.first().map(|r| r.id.clone()).filter(|id| !id.is_empty());
        self.detail.subtitle = real_artists.iter().map(|r| r.name.as_str()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ");
        let mut facts = Vec::new();
        if let Some(y) = a.year {
            facts.push((S::Year, y.to_string()));
        }
        if let Some(g) = a.genre.as_deref().filter(|g| !g.is_empty()) {
            facts.push((S::Genre, crate::genre::name(g, self.lang)));
        }
        if let Some(date) = a.release_date.as_deref().filter(|d| !d.is_empty()) {
            facts.push((S::ReleaseDate, crate::i18n::release_date(date, self.lang)));
        }
        if let Some(version) = a.version.as_deref().filter(|v| !v.is_empty()) {
            facts.push((S::Version, version.to_owned()));
        }
        facts.extend(self.length_facts());
        self.detail.artists = real_artists;
        self.detail.release_kind = a.kind.filter(|k| !k.is_empty()).or_else(|| had_various.then(|| "compilation".to_owned()));
        self.detail.year = a.year;
        self.detail.labels = a.labels;
        self.detail.likes = a.likes_count.filter(|n| *n > 0);
        self.detail.title = a.title;
        self.detail.facts = facts;
        self.detail.state = Load::Ready(());
        self.prefetch_template(self.detail.cover.as_deref(), true);
        self.prefetch_tracks(&self.detail.tracks, 24);
    }

    pub(crate) fn show_playlist(&mut self, p: Playlist) {
        let (owner_label, is_ym) = playlist_owner_display(p.owner.as_ref(), self.lang);
        let generated = p.generated_playlist_type.is_some();
        let own = self.account.as_ref().is_some_and(|a| a.uid == p.uid) && !is_ym && !generated;
        self.detail.like_key = (!own).then(|| format!("playlist:{}:{}", p.uid, p.kind));
        let owner = p.owner.as_ref().map(|o| o.login.as_str()).filter(|l| !l.is_empty()).map_or_else(|| p.uid.to_string(), str::to_owned);
        self.detail.link = Some(format!("https://music.yandex.ru/users/{owner}/playlists/{}", p.kind));
        self.detail.playlist_cover_custom = p.cover.as_ref().is_some_and(|c| c.custom);
        self.detail.cover = p.cover_template().map(str::to_owned);
        let mut tracks: Vec<Track> = p.resolved_tracks().cloned().collect();
        if own && p.kind != 3 {
            self.apply_local_playlist(p.uid, p.kind, &mut tracks);
        }
        let ids: std::collections::HashSet<String> = tracks.iter().map(|t| t.id.clone()).collect();
        self.playlist_track_ids.insert((p.uid, p.kind), ids);
        self.detail.tracks = tracks;
        let desc = p.description.as_deref().map(str::trim).unwrap_or_default().to_owned();
        let mut facts = self.length_facts();
        if !desc.is_empty() {
            facts.push((S::Description, desc.clone()));
        }
        self.detail.title = p.title;
        self.detail.playlist_description = desc;
        self.detail.subtitle = owner_label;
        self.detail.yandex_playlist = is_ym || generated;
        self.detail.playlist_private = p.visibility.as_deref() == Some("private");
        self.detail.facts = facts;
        self.detail.state = Load::Ready(());
        self.prefetch_template(self.detail.cover.as_deref(), true);
        self.prefetch_tracks(&self.detail.tracks, 32);
    }

    pub(crate) fn show_artist(&mut self, a: ArtistPage) {
        self.detail.like_key = Some(format!("artist:{}", a.artist.id));
        self.detail.link = Some(format!("https://music.yandex.ru/artist/{}", a.artist.id));
        let listeners = a.listeners();
        self.detail.monthly_listeners = listeners;
        self.detail.listeners_delta = a.listeners_delta();
        self.detail.photos = a.photos();
        self.detail.cover = a.artist.cover_template().map(str::to_owned).or_else(|| a.popular_tracks.first().and_then(|t| t.cover_template().map(str::to_owned)));
        let mut facts = Vec::new();
        if !a.artist.genres.is_empty() {
            facts.push((S::Genres, crate::genre::names(&a.artist.genres, self.lang)));
        }
        if !a.albums.is_empty() {
            facts.push((S::Albums, a.albums.len().to_string()));
        }
        if !a.similar_artists.is_empty() {
            facts.push((S::SimilarArtists, a.similar_artists.len().to_string()));
        }
        if let Some(listeners) = listeners {
            facts.push((S::MonthlyListeners, crate::i18n::group_digits(listeners, self.lang)));
        }
        if let Some(text) = a.artist.description.as_ref().map(|d| d.text.trim()).filter(|t| !t.is_empty()) {
            facts.push((S::Description, text.to_owned()));
        }
        self.detail.title = a.artist.name;
        self.detail.bandlink = a.bandlink_scanner_link.filter(|l| l.url.starts_with("https://"));
        self.detail.links = a.artist.links.into_iter().filter(|l| !l.href.is_empty() && !l.is_donation()).collect();
        self.detail.donation = a.donation;
        self.detail.facts = facts;
        self.detail.popular = a.popular_tracks.clone();
        self.detail.tracks = a.popular_tracks;
        self.detail.albums = a.albums;
        self.detail.upcoming_albums = a.upcoming_albums;
        self.detail.also_albums = a.also_albums;
        self.detail.disc_expanded = false;
        self.detail.similar = a.similar_artists;
        self.detail.state = Load::Ready(());
        self.prefetch_template(self.detail.cover.as_deref(), true);
        self.prefetch_tracks(&self.detail.tracks, 16);
        self.prefetch_albums(&self.detail.albums, 16);
        self.prefetch_albums(&self.detail.upcoming_albums, 8);
        self.prefetch_artists(&self.detail.similar, 12);
    }

    fn length_facts(&self) -> Vec<(S, String)> {
        let t = &self.detail.tracks;
        if t.is_empty() {
            return Vec::new();
        }
        let ms: u64 = t.iter().filter_map(|t| t.duration_ms).sum();
        vec![(S::Tracks, t.len().to_string()), (S::Duration, self.lang.duration(ms / 1000))]
    }

    fn detail_failed(&mut self, e: &glint_core::api::Error) {
        self.detail.state = Load::Failed(e.to_string());
        self.error_toast(e);
    }

    pub fn open_album(&mut self, id: &str) {
        let generation = self.begin_detail(Page::Album(id.into()));
        let (b, id, fc, fc_on) = (self.backend.clone(), id.to_owned(), self.fkcensor.clone(), self.settings.fkcensor);
        self.job(async move { b.album(&id, &fc, fc_on).await }, move |s, _, res| {
            if s.detail.generation == generation {
                match res {
                    Ok(a) => s.show_album(a),
                    Err(e) => s.detail_failed(&e),
                }
            }
        });
    }

    pub fn open_playlist(&mut self, uid: i64, kind: i64) {
        let generation = self.begin_detail(Page::Playlist(uid, kind));
        let (b, fc, fc_on) = (self.backend.clone(), self.fkcensor.clone(), self.settings.fkcensor);
        self.job(async move { b.playlist(uid, kind, &fc, fc_on).await }, move |s, _, res| {
            if s.detail.generation == generation {
                match res {
                    Ok(p) => s.show_playlist(p),
                    Err(e) => s.detail_failed(&e),
                }
            }
        });
    }

    pub fn play_album(&mut self, id: &str, title: &str) {
        let (b, id, title, fc, fc_on) = (self.backend.clone(), id.to_owned(), title.to_owned(), self.fkcensor.clone(), self.settings.fkcensor);
        self.job(async move { b.album(&id, &fc, fc_on).await }, move |s, _, res| match res {
            Ok(a) => {
                let tracks: Vec<Track> = a.tracks().cloned().collect();
                let k = crate::app::album_kind_name(&a);
                let kind = if k == S::Album && tracks.len() == 1 { S::Single } else { k };
                s.play_list_from(tracks, kind, title, Page::Album(a.id));
            }
            Err(e) => s.error_toast(&e),
        });
    }

    pub fn play_playlist(&mut self, uid: i64, kind: i64, title: &str) {
        let (b, title, fc, fc_on) = (self.backend.clone(), title.to_owned(), self.fkcensor.clone(), self.settings.fkcensor);
        self.job(async move { b.playlist(uid, kind, &fc, fc_on).await }, move |s, _, res| match res {
            Ok(p) => {
                let mut tracks: Vec<Track> = p.resolved_tracks().cloned().collect();
                if p.generated_playlist_type.is_none() {
                    s.apply_local_playlist(uid, kind, &mut tracks);
                }
                s.play_list_from(tracks, S::Playlist, title, Page::Playlist(uid, kind));
            }
            Err(e) => s.error_toast(&e),
        });
    }

    fn play_list_from(&mut self, tracks: Vec<Track>, kind: S, name: String, page: Page) {
        if tracks.is_empty() {
            return;
        }
        self.play_queue_skip_disliked(tracks, 0, Source::Manual);
        self.playing_from = Some(PlayingFrom { wave: false, kind, name: FromName::Text(name), page: Some(page) });
    }

    pub fn open_artist(&mut self, id: &str) {
        let generation = self.begin_detail(Page::Artist(id.into()));
        let (b, id, fc, fc_on) = (self.backend.clone(), id.to_owned(), self.fkcensor.clone(), self.settings.fkcensor);
        self.job(async move { b.artist(&id, &fc, fc_on).await }, move |s, _, res| {
            if s.detail.generation == generation {
                match res {
                    Ok(a) => s.show_artist(a),
                    Err(e) => s.detail_failed(&e),
                }
            }
        });
    }

    pub fn show_all_artist_tracks(&mut self, all: bool) {
        let Some(Page::Artist(id)) = self.detail.page.clone() else { return };
        if self.detail.showing_all != all {
            let base = format!("artist-{id}");
            let all_key = format!("{base}-all");
            if all {
                self.save_scroll_key(&base);
                self.reset_scroll_key(&all_key);
                self.kick_page_transition(1.0);
            } else {
                self.restore_scroll_key(&base);
                self.kick_page_transition(-1.0);
            }
        }
        self.detail.showing_all = all;
        if !all {
            self.detail.tracks = self.detail.popular.clone();
            self.detail_tracks_changed();
            return;
        }
        if let Load::Ready(v) = &self.detail.all_tracks {
            self.detail.tracks = v.clone();
            self.detail_tracks_changed();
            return;
        }
        self.detail.all_tracks = Load::Loading;
        let (b, generation, fc, fc_on) = (self.backend.clone(), self.detail.generation, self.fkcensor.clone(), self.settings.fkcensor);
        self.job(async move { b.artist_tracks(&id, &fc, fc_on).await }, move |s, _, res| {
            if s.detail.generation != generation {
                return;
            }
            match res {
                Ok(v) => {
                    if s.detail.showing_all {
                        s.detail.tracks = v.clone();
                        s.detail_tracks_changed();
                    }
                    s.detail.all_tracks = Load::Ready(v);
                }
                Err(e) => {
                    s.detail.all_tracks = Load::Failed(e.to_string());
                    s.detail.showing_all = false;
                    s.error_toast(&e);
                }
            }
        });
    }

    pub fn extend_artist_queue_with_all(&mut self, artist_id: String) {
        if let Load::Ready(all) = &self.detail.all_tracks {
            let extra = all.clone();
            self.append_unique_artist_tracks(&artist_id, extra);
            return;
        }
        if self.detail.all_tracks.is_loading() {
            return;
        }
        self.detail.all_tracks = Load::Loading;
        let (b, generation, fc, fc_on) = (self.backend.clone(), self.detail.generation, self.fkcensor.clone(), self.settings.fkcensor);
        let aid = artist_id.clone();
        self.job(async move { b.artist_tracks(&aid, &fc, fc_on).await }, move |s, _, res| {
            if let Ok(v) = res {
                if s.detail.generation == generation {
                    if s.detail.showing_all {
                        s.detail.tracks = v.clone();
                        s.detail_tracks_changed();
                    }
                    s.detail.all_tracks = Load::Ready(v.clone());
                }
                s.append_unique_artist_tracks(&artist_id, v);
            } else if s.detail.generation == generation {
                s.detail.all_tracks = Load::Idle;
            }
        });
    }

    fn append_unique_artist_tracks(&mut self, artist_id: &str, all: Vec<Track>) {
        let same_artist = self.playing_from.as_ref().and_then(|pf| pf.page.as_ref()).is_some_and(|p| matches!(p, Page::Artist(id) if id == artist_id));
        if !same_artist {
            return;
        }
        let existing: std::collections::HashSet<String> = self.player.queue.iter().map(|t| t.id.clone()).collect();
        for t in all {
            if !existing.contains(&t.id) {
                self.player.queue.push(t);
            }
        }
    }
}
