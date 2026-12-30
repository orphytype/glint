use std::sync::Arc;

use glint_core::api::Track;
use rune::TextEdit;

use crate::app::{LibTab, Load, LyricsUi, NpTab, Page, SearchTab, Session, Source, State};
use crate::fixtures::Catalog;
use crate::i18n::{Lang, S};
use crate::net::Backend;

type Scene = fn(&mut State);

pub const SCENES: &[(&str, Scene)] = &[
    ("login", login),
    ("login-ru", login_ru),
    ("launch", launch),
    ("launch-holiday", launch_holiday),
    ("home", home),
    ("home-classic", home_classic),
    ("home-idle", home_idle),
    ("explore", explore),
    ("home-ru", home_ru),
    ("home-wheel", home_wheel),
    ("home-wheel-loading", home_wheel_loading),
    ("home-cloud", home_cloud),
    ("home-pins", home_pins),
    ("search", search),
    ("search-empty", search_empty),
    ("library", library),
    ("library-ru", library_ru),
    ("library-liked", library_liked),
    ("library-dislikes", library_dislikes),
    ("library-albums", library_albums),
    ("album", album),
    ("album-loading", album_loading),
    ("playlist", playlist),
    ("playlist-own", playlist_own),
    ("queue-from", queue_from),
    ("np-from-long", np_from_long),
    ("artist", artist),
    ("artist-disc-all", artist_disc_all),
    ("nowplaying", nowplaying),
    ("nowplaying-classic", nowplaying_classic),
    ("nowplaying-classic-closed", nowplaying_classic_closed),
    ("nowplaying-classic-light", nowplaying_classic_light),
    ("nowplaying-wave", nowplaying_wave),
    ("sheet-open", sheet_open),
    ("sheet-open-np", sheet_open_np),
    ("nowplaying-closed", nowplaying_closed),
    ("nowplaying-ru", nowplaying_ru),
    ("nowplaying-settings", nowplaying_settings),
    ("nowplaying-paused", nowplaying_paused),
    ("menu", menu),
    ("volume", volume),
    ("wave-playing", wave_playing),
    ("lrcred", lrcred),
    ("lyrics-blank", lyrics_blank),
    ("queue", queue),
    ("track-menu", track_menu),
    ("track-menu-ru", track_menu_ru),
    ("queue-menu", queue_menu),
    ("settings", settings),
    ("settings-lyrics", settings_lyrics),
    ("settings-ru", settings_ru),
    ("settings-ru-look", |s| settings_ru_on(s, crate::ui::settings::SetTab::General)),
    ("settings-ru-sound", |s| settings_ru_on(s, crate::ui::settings::SetTab::Sound)),
    ("settings-ru-player", |s| settings_ru_on(s, crate::ui::settings::SetTab::Player)),
    ("settings-ru-mini", |s| settings_ru_on(s, crate::ui::settings::SetTab::Player)),
    ("settings-ru-startup", |s| settings_ru_on(s, crate::ui::settings::SetTab::General)),
    ("settings-ru-storage", |s| settings_ru_on(s, crate::ui::settings::SetTab::Storage)),
    ("settings-ru-about", |s| settings_ru_on(s, crate::ui::settings::SetTab::About)),
    ("settings-update", settings_update),
    ("settings-find", settings_find),
    ("settings-find-player", settings_find_player),
    ("dock-quality", dock_quality),
    ("library-find", library_find),
    ("settings-playback", settings_playback),
    ("nowplaying-cover", nowplaying_cover),
    ("settings-desktop", settings_desktop),
    ("settings-about", settings_about),
    ("settings-keys", settings_keys),
    ("settings-keys-rebind", settings_keys_rebind),
    ("settings-storage", settings_storage),
    ("light", light),
    ("light-np", light_np),
    ("amber", amber),
    ("nowplaying-feat", nowplaying_feat),
    ("lyrics-none", lyrics_none),
    ("lyrics-count", lyrics_count),
    ("lyrics-count-run", lyrics_count_run),
    ("lyrics-count-scatter", lyrics_count_scatter),
    ("update-popover", update_popover),
    ("dock-menu", dock_menu),
    ("download-quality", download_quality),
    ("actions", actions),
    ("np-waves", np_waves),
    ("np-look", np_look),
    ("player-menu", player_menu),
    ("home-next", home_next),
    ("sheet", sheet),
    ("sheet-page", sheet_page),
    ("sheet-artist", sheet_artist),
    ("artist-all", artist_all),
    ("downloads", downloads),
    ("downloads-queue", downloads_queue),
    ("home-winter-toast", home_winter_toast),
    ("mobile-toast", mobile_toast),
    ("new-year", new_year_scene),
    ("new-year-still", new_year_still_scene),
    ("blizzard", blizzard_scene),
    ("np-swipe-mobile", np_swipe_mobile),
    ("np-single-mobile", np_single_mobile),
    ("design-board", design_board),
    ("design-board-light", design_board_light),
    ("design-board-music", design_board_music),
    ("design-board-controls", design_board_controls),
    ("mini-preview", mini_preview),
    ("toast-morph", toast_morph),
    ("name-dialog", name_dialog),
    #[cfg(feature = "dev-tools")]
    ("settings-dev", settings_dev),
];

fn signed_in(s: &mut State) -> Arc<Catalog> {
    s.lang = Lang::En;
    let c = Arc::new(Catalog::new());
    s.backend = Backend::Fixture(c.clone());
    s.session = Session::Live;
    s.account = Some(c.account());
    s.avatar = Some(glint_core::api::cover::url(&crate::fixtures::avatar_template(), 200));
    s.home_seed = std::env::var("GLINT_SEED").ok().and_then(|v| v.parse().ok()).unwrap_or(7);
    s.home = Load::Ready(c.home());
    s.wheel_waves = c.wheel();
    let liked = c.liked_tracks();
    s.liked = liked.iter().map(|t| t.id.clone()).collect();
    s.library.tracks = Load::Ready(liked);
    s.library.playlists = Load::Ready(
        c.playlists
            .iter()
            .cloned()
            .map(|mut p| {
                p.tracks.clear();
                p
            })
            .collect(),
    );
    s.library.albums = Load::Ready(
        c.albums
            .iter()
            .step_by(3)
            .cloned()
            .map(|mut a| {
                a.volumes.clear();
                a
            })
            .collect(),
    );
    s.library.artists = Load::Ready(c.artists.clone());
    s.library.top_artists = Load::Ready(c.top_artists());
    s.library.liked_playlists = Load::Ready(c.liked_playlists());
    s.library.disliked_tracks = Load::Ready(c.disliked_tracks());
    s.library.disliked_artists = Load::Ready(c.disliked_artists());
    for track in c.liked_tracks().into_iter().take(6) {
        let id = track.id.clone();
        s.downloads.insert(id.clone(), crate::app::DownloadState::Done);
        s.download_titles.insert(id.clone(), track.full_title());
        s.download_order.push(id.clone());
        s.downloaded_tracks.insert(id, track);
    }
    c
}

fn play(s: &mut State, c: &Catalog, at: usize, pos_ms: u64) {
    let tracks: Vec<Track> = c.tracks.iter().take(14).cloned().collect();
    let track = tracks[at].clone();
    s.play_queue(tracks, at, Source::Manual);
    s.player.loading = false;
    s.player.pos_ms = pos_ms;
    s.lyrics = LyricsUi { for_track: Some(track.id.clone()), lyrics: Load::Ready(c.lyrics(&track)), active: None, hover: false, user_scroll_at: None };
}

fn ru(s: &mut State) {
    s.lang = Lang::Ru;
}

fn login(s: &mut State) {
    s.lang = Lang::En;
}

fn login_ru(s: &mut State) {
    ru(s);
}

fn launch(s: &mut State) {
    home(s);
    s.launch = Some(Default::default());
}

fn launch_holiday(s: &mut State) {
    home_ru(s);
    s.settings.winter_fx = true;
    s.page = Page::Explore;
    s.home = Load::Loading;
    s.launch = Some(Default::default());
}

fn home(s: &mut State) {
    let c = signed_in(s);
    play(s, &c, 2, 41_000);
}

fn home_classic(s: &mut State) {
    home(s);
    s.settings.wave_look.form = 1;
}

fn home_idle(s: &mut State) {
    let _c = signed_in(s);
    s.lang = Lang::Ru;
}

fn explore(s: &mut State) {
    home(s);
    s.page = Page::Explore;
}

fn home_pins(s: &mut State) {
    let c = signed_in(s);
    play(s, &c, 2, 41_000);
    s.pinned_items = (0..16)
        .map(|i| {
            let t = &c.tracks[i % c.tracks.len()];
            crate::app::PinnedItem { page: Page::Album(format!("pin-{i}")), title: t.full_title(), cover: t.cover_template().map(str::to_owned), artist: i % 3 == 0 }
        })
        .collect();
}

fn home_next(s: &mut State) {
    let c = signed_in(s);
    let album = |t: &Track| t.albums.first().map(|a| a.id.clone());
    let at = (0..13).find(|&i| album(&c.tracks[i]) != album(&c.tracks[i + 1])).unwrap_or(2);
    play(s, &c, at, 41_000);
}

fn home_ru(s: &mut State) {
    home(s);
    s.lang = Lang::Ru;
}

fn home_wheel(s: &mut State) {
    home_ru(s);
    let slot = 3.0;
    s.wave_arc = slot;
    s.wave_arc_to = slot;
    if let Some(w) = s.wheel_waves.get(3) {
        let key = w.key();
        let name = w.name.clone();
        s.wave_choice = key.clone();
        s.player.source = Source::Wave { preset: key, batch: None, session: None, round: 1 };
        s.playing_from = Some(crate::app::PlayingFrom { wave: true, kind: S::WaveTitle, name: crate::app::FromName::Text(name), page: Some(Page::Home) });
    }
}

fn home_wheel_loading(s: &mut State) {
    home_ru(s);
    s.wheel_loading = true;
}

fn home_cloud(s: &mut State) {
    home_ru(s);
    s.settings.wave_look.print = 1;
}

fn search(s: &mut State) {
    let c = signed_in(s);
    s.page = Page::Search;
    s.search.edit = TextEdit::new("neon");
    s.search.seen = "neon".into();
    s.search.query = "neon".into();
    s.search.results = Load::Ready(c.search("neon"));
    play(s, &c, 5, 12_000);
}

fn search_empty(s: &mut State) {
    let _c = signed_in(s);
    s.page = Page::Search;
    s.settings.search_history = ["neon", "Kitsune Radio", "slow light", "ambient"].map(String::from).to_vec();
}

fn library(s: &mut State) {
    let c = signed_in(s);
    s.page = Page::Library;
    play(s, &c, 1, 95_000);
}

fn library_ru(s: &mut State) {
    library(s);
    s.lang = Lang::Ru;
}

fn library_liked(s: &mut State) {
    library_ru(s);
    s.library.tab = LibTab::Tracks;
}

fn library_dislikes(s: &mut State) {
    library_ru(s);
    s.library.tab = LibTab::Dislikes;
}

fn library_albums(s: &mut State) {
    let c = signed_in(s);
    s.page = Page::Library;
    s.library.tab = LibTab::Albums;
    play(s, &c, 1, 95_000);
}

fn album_loading(s: &mut State) {
    let c = signed_in(s);
    let id = c.albums[2].id.clone();
    s.history.push((Page::Home, false));
    s.page = Page::Album(id.clone());
    s.begin_detail(Page::Album(id));
}

fn album(s: &mut State) {
    let c = signed_in(s);
    let id = c.albums[2].id.clone();
    s.history.push((Page::Home, false));
    s.page = Page::Album(id.clone());
    s.begin_detail(Page::Album(id.clone()));
    if let Some(a) = c.album(&id) {
        s.show_album(a);
    }
    play(s, &c, 9, 30_000);
}

fn playlist(s: &mut State) {
    let c = signed_in(s);
    let kind = c.playlists[0].kind;
    let uid = c.playlists[0].owner_uid();
    s.history.push((Page::Library, false));
    s.page = Page::Playlist(uid, kind);
    s.begin_detail(Page::Playlist(uid, kind));
    if let Some(p) = c.playlist(kind) {
        s.show_playlist(p);
    }
}

fn playlist_own(s: &mut State) {
    playlist(s);
    let list = s.detail.tracks.clone();
    s.play_all(list, false);
    s.player.loading = false;
    s.player.pos_ms = 30_000;
}

fn queue_from(s: &mut State) {
    playlist_own(s);
    s.np_open = true;
    s.np.t = 1.0;
    s.np_tab = NpTab::Queue;
}

fn np_from_long(s: &mut State) {
    nowplaying(s);
    s.lang = Lang::Ru;
    let name = crate::app::FromName::Text("Очень длинное название релиза, которое не помещается над обложкой".into());
    s.playing_from = Some(crate::app::PlayingFrom { wave: true, kind: S::WaveByRelease, name, page: None });
}

fn artist(s: &mut State) {
    let c = signed_in(s);
    let id = c.artists[0].id.clone();
    s.history.push((Page::Home, false));
    s.page = Page::Artist(id.clone());
    s.begin_detail(Page::Artist(id.clone()));
    if let Some(a) = c.artist(&id) {
        s.show_artist(a);
    }
    play(s, &c, 3, 120_000);
}

fn artist_disc_all(s: &mut State) {
    artist(s);
    s.detail.disc_expanded = true;
}

fn nowplaying(s: &mut State) {
    let c = signed_in(s);
    play(s, &c, 4, 52_000);
    s.np_open = true;
    s.np.t = 1.0;
    s.np_tab = NpTab::Lyrics;
}

fn nowplaying_classic(s: &mut State) {
    nowplaying(s);
    s.settings.player_layout = crate::store::PlayerLayout::Standard;
}

fn nowplaying_classic_closed(s: &mut State) {
    nowplaying_classic(s);
    s.np_tab = NpTab::Closed;
}

fn nowplaying_classic_light(s: &mut State) {
    nowplaying_classic_closed(s);
    s.settings.theme = crate::store::ThemeMode::Light;
}

fn nowplaying_wave(s: &mut State) {
    nowplaying(s);
    s.player.playing = false;
    let n = crate::fx::WAVE_N;
    let wave: Vec<f32> = (0..n)
        .map(|i| {
            let x = i as f32 / n as f32;
            let body = match x {
                x if x < 0.12 => 0.35 + 2.0 * x,
                x if x < 0.38 => 0.95,
                x if x < 0.48 => 0.55,
                x if x < 0.86 => 0.97,
                x => 0.97 * (1.0 - (x - 0.86) / 0.14),
            };
            (body - 0.08 * ((i * 7919) % 13) as f32 / 13.0).clamp(0.0, 1.0)
        })
        .collect();
    if let Some(id) = s.current().map(|t| t.id.clone()) {
        s.waveforms.insert(id, wave.into());
    }
}

fn nowplaying_cover(s: &mut State) {
    nowplaying(s);
    s.settings.player_layout = crate::store::PlayerLayout::Focus;
}

fn nowplaying_closed(s: &mut State) {
    nowplaying(s);
    s.np_tab = NpTab::Closed;
}

fn nowplaying_paused(s: &mut State) {
    nowplaying_closed(s);
    s.player.playing = false;
}

fn menu(s: &mut State) {
    home(s);
    s.menu_open = true;
}

fn volume(s: &mut State) {
    wave_playing(s);
    s.vol_open = true;
}

fn wave_playing(s: &mut State) {
    let c = signed_in(s);
    s.wave_choice = "calm".into();
    let tracks: Vec<Track> = c.tracks.iter().take(14).cloned().collect();
    let track = tracks[6].clone();
    s.play_queue(tracks, 6, Source::Wave { preset: "calm".into(), batch: None, session: None, round: 1 });
    s.player.loading = false;
    s.player.pos_ms = 33_000;
    s.lyrics = LyricsUi { for_track: Some(track.id.clone()), lyrics: Load::Ready(c.lyrics(&track)), active: None, hover: false, user_scroll_at: None };
}

fn nowplaying_ru(s: &mut State) {
    let c = signed_in(s);
    let at = c.tracks.iter().position(|t| t.title.chars().any(|ch| ('а'..='я').contains(&ch.to_ascii_lowercase()) || ch == 'ё')).unwrap_or(4);
    let tracks = c.tracks.clone();
    let track = tracks[at].clone();
    s.play_queue(tracks, at, Source::Manual);
    s.player.loading = false;
    s.player.pos_ms = 48_000;
    s.lyrics = LyricsUi { for_track: Some(track.id.clone()), lyrics: Load::Ready(c.lyrics(&track)), active: None, hover: false, user_scroll_at: None };
    s.lang = Lang::Ru;
    s.np_open = true;
    s.np.t = 1.0;
    s.np_tab = NpTab::Lyrics;
}

fn nowplaying_settings(s: &mut State) {
    nowplaying_ru(s);
    s.np_settings_open = true;
    s.np_settings_pop.t = 1.0;
}

fn track_menu(s: &mut State) {
    let c = signed_in(s);
    s.page = Page::Library;
    play(s, &c, 1, 95_000);
    let t = c.tracks[3].clone();
    s.open_track_menu(t, None, rune::PopupAnchor::Point(520.0, 250.0));
}

fn track_menu_ru(s: &mut State) {
    track_menu(s);
    s.lang = Lang::Ru;
}

fn queue_menu(s: &mut State) {
    let c = signed_in(s);
    play(s, &c, 1, 95_000);
    s.np_open = true;
    s.np.t = 1.0;
    s.np_tab = NpTab::Queue;
    let t = c.tracks[4].clone();
    s.open_track_menu(t, Some(4), rune::PopupAnchor::Key("np-more".into()));
}

fn queue(s: &mut State) {
    nowplaying(s);
    s.np_tab = NpTab::Queue;
}

fn settings(s: &mut State) {
    let c = signed_in(s);
    s.settings_open = true;
    s.player.eq.enabled = true;
    s.player.eq.gains_db = glint_core::audio::PRESETS[4].1;
    play(s, &c, 6, 20_000);
}

fn lrcred(s: &mut State) {
    nowplaying(s);
    s.lyrics.for_track = Some("scene".to_owned());
    if let Load::Ready(l) = &mut s.lyrics.lyrics {
        l.source = glint_core::api::LyricsSource::LrcRed;
        l.link = Some("https://lrc.red/s/GBAYE0601498".to_owned());
    }
}

fn lyrics_blank(s: &mut State) {
    nowplaying(s);
    s.lyrics.for_track = Some("scene".to_owned());
    s.lyrics.lyrics = Load::Ready(glint_core::api::Lyrics::from_lrc("[00:01.00]...\n[00:05.00]\u{2026}\n[00:09.00]\u{266a}", glint_core::api::LyricsSource::Lrclib));
}

fn nowplaying_feat(s: &mut State) {
    nowplaying(s);
    s.np_tab = NpTab::Closed;
    let c = Catalog::new();
    let all: Vec<glint_core::api::Artist> = c.artists.iter().take(4).cloned().collect();
    if let Some(i) = s.player.index
        && let Some(t) = s.player.queue.get_mut(i)
    {
        t.artists = all;
    }
}

fn lyrics_none(s: &mut State) {
    nowplaying(s);
    s.lyrics.for_track = Some("scene".to_owned());
    s.lyrics.lyrics = Load::Ready(glint_core::api::Lyrics::default());
}

fn lyrics_count(s: &mut State) {
    nowplaying(s);
    s.lyrics.for_track = Some("scene".to_owned());
    s.lyrics.lyrics = Load::Ready(glint_core::api::Lyrics::from_lrc(
        "[00:12.00]Neon on the water, the city hums\n[00:16.00]Every window is a little sun\n[00:20.00]We drive until the morning comes\n[00:24.00]And the static sings to everyone",
        glint_core::api::LyricsSource::Lrclib,
    ));
    s.player.pos_ms = 10_200;
    s.player.playing = false;
}

fn lyrics_count_run(s: &mut State) {
    lyrics_count(s);
    s.player.pos_ms = 9_600;
    s.player.playing = true;
}

fn lyrics_count_scatter(s: &mut State) {
    lyrics_count(s);
    s.lyrics.active = Some(0);
    s.player.pos_ms = 12_620;
    s.player.playing = false;
}

fn update_popover(s: &mut State) {
    home_ru(s);
    s.update_method = glint_update::Method::WindowsInstaller;
    s.update = crate::update::Ui::Ready(glint_update::ReleaseInfo {
        version: env!("CARGO_PKG_VERSION").into(),
        page_url: format!("https://github.com/orphytype/glint/releases/tag/v{}", env!("CARGO_PKG_VERSION")),
        notes: "Audio quality gets a pill in the mini player and a picker for batch downloads.\n• The quality menu shows each tier with its bitrate.\n• Covers load at the size each view needs, with the large Now Playing cover showing the cached one first.".into(),
    });
    s.open_popover(crate::app::Popover::Update { anchor: "update-pill".into() });
    s.pop.t = 1.0;
}

fn dock_menu(s: &mut State) {
    home_ru(s);
    s.open_player_menu(rune::PopupAnchor::Key("bar-more".into()));
    s.tmenu.t = 1.0;
}

fn download_quality(s: &mut State) {
    let c = signed_in(s);
    s.page = Page::Library;
    s.download_confirm = Some(c.liked_tracks());
}

fn actions(s: &mut State) {
    album(s);
    s.open_popover(crate::app::Popover::Actions { anchor: "d-more".into() });
    s.pop.t = 1.0;
}

fn np_waves(s: &mut State) {
    nowplaying(s);
    let Some(t) = s.current().cloned() else { return };
    let lang = s.lang;
    let mut choices = vec![crate::app::WaveChoice { station: crate::app::Station::Track(t.id.clone()), kind: S::ByTrack.get(lang).to_owned(), name: t.full_title() }];
    for a in &t.artists {
        choices.push(crate::app::WaveChoice { station: crate::app::Station::Artist(a.id.clone()), kind: S::ByArtist.get(lang).to_owned(), name: a.name.clone() });
    }
    if let Some(al) = t.albums.first() {
        choices.push(crate::app::WaveChoice { station: crate::app::Station::Album(al.id.clone()), kind: S::ByRelease.get(lang).to_owned(), name: al.title.clone() });
    }
    s.open_popover(crate::app::Popover::Waves { choices, anchor: "np-wave-more".into() });
    s.pop.t = 1.0;
}

fn np_look(s: &mut State) {
    nowplaying(s);
    s.np_settings_open = true;
    s.np_settings_pop.t = 1.0;
}

fn player_menu(s: &mut State) {
    nowplaying(s);
    s.open_player_menu(rune::PopupAnchor::Key("np-more".into()));
}

fn sheet(s: &mut State) {
    album(s);
    let t = s.detail.tracks[2].clone();
    s.open_sheet(crate::app::Sheet::Track(Box::new(t)));
    s.sheet_pop.t = 1.0;
}

fn sheet_open(s: &mut State) {
    album(s);
    let t = s.detail.tracks[2].clone();
    s.open_sheet(crate::app::Sheet::Track(Box::new(t)));
}

fn sheet_open_np(s: &mut State) {
    nowplaying(s);
    if let Some(t) = s.current().cloned() {
        s.open_sheet(crate::app::Sheet::Track(Box::new(t)));
    }
}

fn sheet_page(s: &mut State) {
    album(s);
    s.open_sheet(crate::app::Sheet::Page);
    s.sheet_pop.t = 1.0;
}

fn sheet_artist(s: &mut State) {
    artist(s);
    s.open_sheet(crate::app::Sheet::Page);
    s.sheet_pop.t = 1.0;
}

fn artist_all(s: &mut State) {
    artist(s);
    let c = Catalog::new();
    let id = c.artists[0].id.clone();
    let all = c.artist_tracks(&id);
    s.detail.tracks = all.clone();
    s.detail.all_tracks = Load::Ready(all);
    s.detail.showing_all = true;
}

fn settings_lyrics(s: &mut State) {
    settings(s);
    s.settings_tab = crate::ui::settings::SetTab::Player;
}

fn settings_playback(s: &mut State) {
    settings(s);
    s.settings_tab = crate::ui::settings::SetTab::Sound;
}

fn settings_desktop(s: &mut State) {
    settings(s);
    s.settings_tab = crate::ui::settings::SetTab::Player;
}

fn settings_about(s: &mut State) {
    settings(s);
    s.settings_tab = crate::ui::settings::SetTab::About;
}

fn settings_keys(s: &mut State) {
    settings(s);
    s.settings_tab = crate::ui::settings::SetTab::Keys;
    s.settings.keys.insert("like".into(), "j".into());
}

fn settings_keys_rebind(s: &mut State) {
    settings_keys(s);
    s.rebind = Some(crate::keys::Act::Mute);
}

fn settings_storage(s: &mut State) {
    settings(s);
    s.settings_tab = crate::ui::settings::SetTab::Storage;
    s.disk_usage.set((14_300_000, 212_000_000, 48_000, s.now));
}

fn settings_update(s: &mut State) {
    settings(s);
    s.update_method = glint_update::Method::WindowsInstaller;
    s.update = crate::update::Ui::Ready(glint_update::ReleaseInfo {
        version: env!("CARGO_PKG_VERSION").into(),
        page_url: format!("https://github.com/orphytype/glint/releases/tag/v{}", env!("CARGO_PKG_VERSION")),
        notes: "Audio quality gets a pill in the mini player and a picker for batch downloads.\n• The quality menu shows each tier with its bitrate.".into(),
    });
}

fn settings_ru(s: &mut State) {
    settings(s);
    s.lang = Lang::Ru;
}

fn settings_find(s: &mut State) {
    settings_ru_on(s, crate::ui::settings::SetTab::General);
    s.settings_find = TextEdit::new("trei");
    s.settings_found = Some((crate::ui::settings::item_key(S::CloseToTray.get(Lang::Ru)), s.now + 600.0));
}

fn settings_find_player(s: &mut State) {
    settings_ru_on(s, crate::ui::settings::SetTab::Player);
    s.settings_find = TextEdit::new("плеер");
    s.settings_found = Some((crate::ui::settings::item_key(S::PlayerLayout.get(Lang::Ru)), s.now + 600.0));
}

fn dock_quality(s: &mut State) {
    library_ru(s);
    s.open_popover(crate::app::Popover::Quality { anchor: "bar-quality".into() });
    s.pop.t = 1.0;
}

fn library_find(s: &mut State) {
    library(s);
    s.library.filter = TextEdit::new("пульс машин");
}

fn settings_ru_on(s: &mut State, tab: crate::ui::settings::SetTab) {
    settings_ru(s);
    s.settings_tab = tab;
    s.disk_usage.set((14_300_000, 212_000_000, 48_000, s.now));
}

fn light(s: &mut State) {
    home(s);
    s.settings.theme = crate::store::ThemeMode::Light;
}

fn light_np(s: &mut State) {
    nowplaying(s);
    s.settings.theme = crate::store::ThemeMode::Light;
}

fn amber(s: &mut State) {
    home(s);
    s.settings.accent = 4;
    let _ = SearchTab::All;
}

fn downloads(s: &mut State) {
    let c = signed_in(s);
    s.lang = Lang::Ru;
    for track in c.tracks.iter().take(24) {
        let id = track.id.clone();
        if s.downloads.insert(id.clone(), crate::app::DownloadState::Done).is_none() {
            s.download_order.push(id.clone());
        }
        s.download_titles.insert(id.clone(), track.full_title());
        s.downloaded_tracks.insert(id, track.clone());
    }
    s.library.dl_manager_tab = crate::app::DownloadManagerTab::Tracks;
    s.page = Page::Downloads;
}

fn downloads_queue(s: &mut State) {
    downloads(s);
    let ids: Vec<String> = s.download_order.iter().take(4).cloned().collect();
    for (i, id) in ids.into_iter().enumerate() {
        let st = if i < 3 { crate::app::DownloadState::Downloading } else { crate::app::DownloadState::Failed };
        s.downloads.insert(id, st);
    }
    s.download_activity = Some(crate::app::DownloadActivity { total: 24, done: 20, active: 3, failed: 1, changed_at: s.now });
    s.library.dl_manager_tab = crate::app::DownloadManagerTab::Queue;
}

fn home_winter_toast(s: &mut State) {
    home_ru(s);
    s.settings.winter_fx = true;
    if let Some(track) = s.current().cloned() {
        let msg = s.tr(S::Disliked);
        s.toast_with_action(msg, crate::app::ToastKind::Dislike, crate::app::ToastAction::UndoDislike(Box::new(track)));
        s.island_pop = crate::app::Pop { t: 1.0, v: 0.0 };
    }
}

fn mobile_toast(s: &mut State) {
    home_winter_toast(s);
}

fn new_year_scene(s: &mut State) {
    home_ru(s);
    s.settings.winter_fx = true;
    s.open_new_year_greeting_phase(Some(2027), None);
    s.new_year_born = 0.0;
    s.new_year_pop = crate::app::Pop { t: 1.0, v: 0.0 };
}

fn new_year_still_scene(s: &mut State) {
    new_year_scene(s);
    s.new_year_born = -3.0;
}

fn blizzard_scene(s: &mut State) {
    home_ru(s);
    s.settings.winter_fx = true;
    s.blizzard_at = 0.0;
}

#[cfg(feature = "dev-tools")]
fn settings_dev(s: &mut State) {
    settings_ru(s);
    s.settings_tab = crate::ui::settings::SetTab::Dev;
}

fn design_board(s: &mut State) {
    let _ = signed_in(s);
    s.page = Page::DesignBoard;
    s.design_board.dark_override = Some(true);
    s.design_board.focus_section = 0;
}

fn design_board_light(s: &mut State) {
    design_board(s);
    s.design_board.dark_override = Some(false);
}

fn design_board_music(s: &mut State) {
    design_board(s);
    s.design_board.focus_section = 1;
}

fn design_board_controls(s: &mut State) {
    design_board(s);
    s.design_board.focus_section = 2;
}

fn np_single_mobile(s: &mut State) {
    home_ru(s);
    s.page = Page::Library;
    s.playing_from =
        Some(crate::app::PlayingFrom { wave: false, kind: S::Single, name: crate::app::FromName::Text("Сервитор".into()), page: Some(Page::Album("al-1".into())) });
    s.np_open = true;
    s.np = crate::app::Pop { t: 1.0, v: 0.0 };
}

fn np_swipe_mobile(s: &mut State) {
    np_single_mobile(s);
    s.np_open = false;
    s.np_dragging = true;
    s.np = crate::app::Pop { t: 0.78, v: 0.0 };
}

fn name_dialog(s: &mut State) {
    home_ru(s);
    s.ask_new_playlist(None);
    s.pop.t = 1.0;
}

fn mini_preview(s: &mut State) {
    home_ru(s);
    s.page = Page::DesignBoard;
    s.design_board.dark_override = Some(true);
    s.design_board.focus_section = 3;
}

fn toast_morph(s: &mut State) {
    home_ru(s);
    s.settings.winter_fx = false;
    // Simulate "Проверка…" morphing in-place into "У вас последняя версия" mid-transition.
    s.toast_loading_in(crate::app::ToastGroup::Update, s.tr(S::UpdateChecking));
    s.toast_success_in(crate::app::ToastGroup::Update, s.tr(S::UpToDate));
    let prev_text = s.tr(S::UpdateChecking).to_owned();
    if let Some(t) = s.toasts.last_mut() {
        t.prev = Some(Box::new(crate::app::ToastSnapshot { text: prev_text, kind: crate::app::ToastKind::Loading, error: false, action_label: None }));
        t.morph_t = 0.30;
        t.morph_v = 2.8;
        t.morph_gen = 1;
    }
    // Also show a second independent toast in Loading state to verify spinner badge styling.
    s.toast_loading_in(crate::app::ToastGroup::Downloads, s.tr(S::UpdateChecking));
    s.island_pop = crate::app::Pop { t: 1.0, v: 0.0 };
}
