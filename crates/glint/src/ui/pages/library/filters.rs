use std::collections::HashMap;

use glint_core::api::Track;
use rune::{Cursor, El, row};

use crate::app::{LibTab, State};
use crate::i18n::{Lang, S};
use crate::theme as th;
use crate::ui::kit::{self, GlowPress as _, Hover as _, label};

fn track_genre_bucket(track: &Track) -> Option<String> {
    let raw = track.albums.iter().find_map(|a| a.genre.as_deref()).filter(|g| !g.trim().is_empty())?;
    let b = crate::genre::bucket(raw);
    (!b.is_empty()).then_some(b)
}

fn track_matches_mood(track: &Track, mood: &str) -> bool {
    if let Some(p) = track.track_parameters {
        let energy = p.energy.unwrap_or(0.5);
        let bpm = p.bpm.unwrap_or(110.0);
        let hue = p.hue.unwrap_or(120.0);
        return match mood {
            "energetic" => energy >= 0.66 || bpm >= 126.0,
            "fun" => energy >= 0.50 && ((30.0..=150.0).contains(&hue) || bpm >= 112.0),
            "sad" => energy <= 0.48 && ((185.0..=295.0).contains(&hue) || bpm <= 98.0),
            "calm" => energy <= 0.42 || bpm <= 90.0,
            _ => true,
        };
    }
    let g = track.albums.iter().find_map(|a| a.genre.as_deref()).unwrap_or("").to_ascii_lowercase();
    match mood {
        "energetic" => matches!(g.as_str(), "dnb" | "dubstep" | "phonk" | "edmgenre" | "dance" | "punk" | "hardcore" | "metal" | "sport" | "techno" | "house"),
        "fun" => matches!(g.as_str(), "pop" | "ruspop" | "foreignpop" | "dance" | "disco" | "funk" | "kpop" | "hyperpop" | "eurodance"),
        "sad" => matches!(g.as_str(), "emo" | "indie" | "local-indie" | "postrock" | "blues" | "romances" | "bard" | "alternative"),
        "calm" => matches!(g.as_str(), "ambient" | "lofi" | "lounge" | "relax" | "classical" | "classicalmusic" | "jazz" | "newage" | "meditation"),
        _ => true,
    }
}

pub(crate) fn track_matches_filter(track: &Track, filter: &str) -> bool {
    if filter.is_empty() {
        return true;
    }
    if let Some(mood) = filter.strip_prefix("mood:") {
        return track_matches_mood(track, mood);
    }
    if let Some(genre) = filter.strip_prefix("genre:") {
        return track_genre_bucket(track).as_deref() == Some(genre);
    }
    true
}

fn liked_filter_chips(tracks: &[Track], lang: Lang) -> Vec<(String, String)> {
    let mut chips: Vec<(String, String)> = vec![(String::new(), S::KindAll.get(lang).to_owned())];
    if tracks.iter().any(|t| track_matches_mood(t, "energetic")) {
        chips.push(("mood:energetic".into(), S::WaveEnergetic.get(lang).to_owned()));
    }
    let mut counts: HashMap<String, usize> = HashMap::new();
    for track in tracks {
        if let Some(bucket) = track_genre_bucket(track) {
            *counts.entry(bucket).or_insert(0) += 1;
        }
    }
    let mut genres: Vec<(String, usize)> = counts.into_iter().collect();
    genres.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    for (g, _) in genres.iter().take(3) {
        chips.push((format!("genre:{g}"), crate::genre::name(g, lang)));
    }
    for (mood, key) in [("fun", S::WaveFun), ("sad", S::WaveSad), ("calm", S::WaveCalm)] {
        if tracks.iter().any(|t| track_matches_mood(t, mood)) {
            chips.push((format!("mood:{mood}"), key.get(lang).to_owned()));
        }
    }
    for (g, _) in genres.iter().skip(3).take(6) {
        chips.push((format!("genre:{g}"), crate::genre::name(g, lang)));
    }
    chips
}

fn filter_bar_with(s: &State, tracks: &[Track], bar_key: &'static str, prefix: &'static str, active: &str, on_pick: fn(&mut State, String)) -> Option<El> {
    type ChipCacheKey = (&'static str, usize, String, String, Lang);
    type ChipCache = (ChipCacheKey, Vec<(String, String)>);
    static CACHE: std::sync::OnceLock<std::sync::Mutex<ChipCache>> = std::sync::OnceLock::new();
    let cache = CACHE.get_or_init(|| std::sync::Mutex::new((("", 0, String::new(), String::new(), Lang::Ru), Vec::new())));
    let first_id = tracks.first().map(|t| t.id.clone()).unwrap_or_default();
    let last_id = tracks.last().map(|t| t.id.clone()).unwrap_or_default();
    let key = (bar_key, tracks.len(), first_id, last_id, s.lang);
    let chips = {
        let mut guard = cache.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if guard.0 != key {
            guard.1 = liked_filter_chips(tracks, s.lang);
            guard.0 = key;
        }
        guard.1.clone()
    };
    if chips.len() <= 1 {
        return None;
    }
    let pills: Vec<El> = chips
        .into_iter()
        .map(|(id, text)| {
            let on = active == id;
            let key = if id.is_empty() { format!("{prefix}-all") } else { format!("{prefix}-{id}") };
            let click_id = id;
            let ph = if kit::is_mobile() { 34.0 } else { 32.0 };
            let r = ph * 0.5;
            let kind = if on { crate::fx::SurfaceGlass::ControlActive } else { crate::fx::SurfaceGlass::Control };
            let mut pill = row()
                .key(key)
                .role("radio")
                .label(text.as_str())
                .checked(on)
                .h(ph)
                .px(if kit::is_mobile() { 13.0 } else { 14.0 })
                .radius(r)
                .continuous_corners()
                .center()
                .cursor(Cursor::Pointer)
                .glow_press(r)
                .on_press(move |s: &mut State| {
                    glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Select);
                    on_pick(s, click_id.clone());
                });
            if th::light() {
                pill = pill.shadow(2.0, 7.0, th::rgba(0x111118, if on { 0.08 } else { 0.05 }));
            }
            pill.child(crate::ui::design::surface_glass_layer(kind, r, if on { 0.25 } else { 0.0 }, false))
                .child(rune::el().absolute(0.0, 0.0).w_full().h_full().radius(r).continuous_corners().fill(rune::Color::TRANSPARENT).hov(th::glass_hover()))
                .child(label(text, rune::TextStyle::new(12.5, if on { 600.0 } else { 520.0 }).family(th::SANS).lh(16.0), if on { th::text() } else { th::text2() }))
        })
        .collect();
    let mut bar = row().key(bar_key).gap(8.0).py(2.0).scroll_x();
    if kit::is_mobile() {
        let pad = kit::page_pad();
        bar = bar.w(s.win_w.get().max(320.0)).ml(-pad).px(pad);
    } else {
        bar = bar.w_full().scroll_edge_fade(28.0);
    }
    Some(kit::wheel_to_page(bar.children(pills)))
}

pub(super) fn filter_bar(s: &State, tracks: &[Track]) -> Option<El> {
    filter_bar_with(s, tracks, "lib-filters", "lib-flt", s.library.track_filter.as_str(), |s, id| {
        if !id.is_empty() && s.library.track_filter == id {
            s.library.track_filter.clear();
        } else {
            s.library.track_filter = id;
        }
    })
}

pub(in crate::ui::pages) fn dl_filter_bar(s: &State, tracks: &[Track]) -> Option<El> {
    filter_bar_with(s, tracks, "dl-filters", "dl-flt", s.library.dl_track_filter.as_str(), |s, id| {
        if !id.is_empty() && s.library.dl_track_filter == id {
            s.library.dl_track_filter.clear();
        } else {
            s.library.dl_track_filter = id;
        }
        s.reset_scroll_key(LibTab::Downloads.scroll_key());
        s.reset_scroll_key("downloads");
    })
}

pub(in crate::ui::pages) fn format_listen_hours(seconds: u64, lang: Lang) -> String {
    let half_hours = (seconds as f64 / 1800.0).round() as u64;
    if half_hours == 0 {
        let mins = (seconds / 60).max(1);
        return match lang {
            Lang::Ru => format!("{mins} мин"),
            Lang::En => format!("{mins} min"),
        };
    }
    let whole = half_hours / 2;
    if half_hours % 2 == 1 {
        return match lang {
            Lang::Ru => format!("{whole},5 часа"),
            Lang::En => format!("{whole}.5 h"),
        };
    }
    match lang {
        Lang::Ru => {
            let word = match (whole % 10, whole % 100) {
                (1, n) if n != 11 => "час",
                (2..=4, n) if !(12..=14).contains(&n) => "часа",
                _ => "часов",
            };
            format!("{whole} {word}")
        }
        Lang::En => format!("{whole} h"),
    }
}
