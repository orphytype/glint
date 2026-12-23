use rune::{Cursor, El, TextStyle, Transition, col, el, icon, row};
use ym_api::Album;

use crate::app::{Page, State};
use crate::i18n::S;
use crate::theme as th;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, label};
use crate::ui::pages::shared::{Preview, facts_line};

pub(super) const SPOTLIGHT_W: f32 = 204.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum SpotlightKind {
    Presave,
    New,
    Latest,
}

fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = y - i64::from(m <= 2);
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = m + if m > 2 { -3 } else { 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn days_since_release(date: &str) -> Option<i64> {
    let s = date.trim();
    if s.len() < 10 {
        return None;
    }
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let m: i64 = s.get(5..7)?.parse().ok()?;
    let d: i64 = s.get(8..10)?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let rel = days_from_civil(y, m, d);
    let now_secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64;
    let today = now_secs.div_euclid(86_400);
    Some(today - rel)
}

fn pick_spotlight(s: &State) -> Option<(SpotlightKind, Album)> {
    let d = &s.detail;
    if let Some(up) = d.upcoming_albums.first() {
        return Some((SpotlightKind::Presave, up.clone()));
    }
    if let Some(up) = d.albums.iter().find(|a| a.upcoming || a.release_date.as_deref().and_then(days_since_release).is_some_and(|days| days < 0)) {
        return Some((SpotlightKind::Presave, up.clone()));
    }
    let newest = d.albums.iter().max_by(|a, b| {
        let da = a.release_date.as_deref().unwrap_or("");
        let db = b.release_date.as_deref().unwrap_or("");
        (a.year.unwrap_or(0), da).cmp(&(b.year.unwrap_or(0), db))
    })?;
    let is_new = newest.release_date.as_deref().and_then(days_since_release).is_some_and(|days| (0..=30).contains(&days));
    Some((if is_new { SpotlightKind::New } else { SpotlightKind::Latest }, newest.clone()))
}

pub(super) fn artist_spotlight(s: &State, size: f32) -> Option<El> {
    let (kind, album) = pick_spotlight(s)?;
    let lang = s.lang;
    let heading = match kind {
        SpotlightKind::Presave => S::Presave,
        SpotlightKind::New => S::NewRelease,
        SpotlightKind::Latest => S::LatestRelease,
    }
    .get(lang);
    let id = album.id.clone();
    let cover_r = 16.0;
    let light = th::light();
    let mut art = el().w(size).h(size).radius(cover_r).continuous_corners().shadow(8.0, 22.0, th::rgba(0x000000, if light { 0.16 } else { 0.40 })).child(kit::cover(
        s,
        album.cover_template(),
        size,
        cover_r,
    ));

    let btn_sz = 40.0;
    let btn_r = btn_sz * 0.5;
    let pill_bg = th::rgba(0x14151a, 0.84);
    let pill_hov = th::rgba(0x20222a, 0.94);
    if kind == SpotlightKind::Presave {
        let saved = s.is_presaved(&id);
        let heart_ic = if saved { &icons::HEART_FILL } else { &icons::HEART };
        let heart_col = if saved { th::like_red() } else { th::rgb(0xffffff) };
        let aid = id.clone();
        let preview_al = album.clone();
        let tip = if saved { S::Presaved } else { S::Presave }.get(lang);
        let heart_btn = row()
            .key("d-spot-presave")
            .role("button")
            .label(tip)
            .help(tip)
            .pin(None, None, Some(10.0), Some(10.0))
            .w(btn_sz)
            .h(btn_sz)
            .radius(btn_r)
            .continuous_corners()
            .center()
            .cursor(Cursor::Pointer)
            .fill(pill_bg)
            .hov(pill_hov)
            .glow_press(btn_r)
            .on_press(move |s: &mut State| s.toggle_presave(&aid, Some(preview_al.clone())))
            .child(icon(heart_ic, 18.0).color(heart_col));
        art = art.child(heart_btn);
    } else {
        let page = Page::Album(id.clone());
        let own_playing = s.queue_from(&page) && s.player.playing;
        let play_ic = if own_playing { &icons::PAUSE } else { &icons::PLAY };
        let play_tip = if own_playing { S::Pause } else { S::Play }.get(lang);
        let play_id = id.clone();
        let play_title = album.title.clone();
        let play_page = page;
        let play_btn = row()
            .key("d-spot-play")
            .role("button")
            .label(play_tip)
            .help(play_tip)
            .pin(Some(10.0), None, None, Some(10.0))
            .w(btn_sz)
            .h(btn_sz)
            .radius(btn_r)
            .continuous_corners()
            .center()
            .cursor(Cursor::Pointer)
            .shadow(6.0, 16.0, th::rgba(0x000000, 0.40))
            .fill(th::solid())
            .hov(th::solid().alpha(0.92))
            .glow_press_solid(btn_r)
            .on_press(move |s: &mut State| {
                if s.queue_from(&play_page) {
                    s.toggle_pause();
                } else {
                    s.play_album(&play_id, &play_title);
                }
            })
            .child(icon(play_ic, 18.0).color(th::on_solid()));
        let like_key = format!("album:{id}");
        let liked = s.is_item_liked(&like_key);
        let heart_ic = if liked { &icons::HEART_FILL } else { &icons::HEART };
        let heart_col = if liked { th::like_red() } else { th::rgb(0xffffff) };
        let like_tip = if liked { S::RemoveFromCollection } else { S::AddToCollection }.get(lang);
        let lk = like_key;
        let heart_btn = row()
            .key("d-spot-like")
            .role("button")
            .label(like_tip)
            .help(like_tip)
            .pin(None, None, Some(10.0), Some(10.0))
            .w(btn_sz)
            .h(btn_sz)
            .radius(btn_r)
            .continuous_corners()
            .center()
            .cursor(Cursor::Pointer)
            .fill(pill_bg)
            .hov(pill_hov)
            .glow_press(btn_r)
            .on_press(move |s: &mut State| s.toggle_item_like(&lk))
            .child(icon(heart_ic, 18.0).color(heart_col));
        art = art.child(play_btn).child(heart_btn);
    }

    let artists = album.artists.iter().filter(|a| !a.is_various()).cloned().collect::<Vec<_>>();
    let artist_line = artists.iter().map(|a| a.name.as_str()).filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ");
    let rel_kind = crate::app::album_kind_name(&album).get(lang).to_owned();
    let rel_date = album
        .release_date
        .as_deref()
        .filter(|d| !d.is_empty())
        .map(|d| crate::i18n::release_date(d, lang))
        .or_else(|| album.year.map(|y| y.to_string()))
        .unwrap_or_else(|| if kind == SpotlightKind::Presave { S::Upcoming.get(lang).to_owned() } else { String::new() });
    let meta = facts_line([rel_date, rel_kind]);

    let preview = Preview { title: album.title.clone(), cover: album.cover_template().map(str::to_owned), artists, year: album.year };
    let open_id = id;
    let card = col()
        .key("d-spot-card")
        .role("button")
        .label(album.title.as_str())
        .w(size)
        .gap(9.0)
        .cursor(Cursor::Pointer)
        .glow_press(cover_r)
        .on_press(move |s: &mut State| s.go_preview(Page::Album(open_id.clone()), &preview))
        .child(art)
        .child(
            col()
                .w(size)
                .gap(2.0)
                .child(label(album.title, TextStyle::new(14.5, 650.0).family(th::SANS).tracking(-0.1).lh(18.5), th::text()).truncate())
                .child(label(if artist_line.is_empty() { s.detail.title.clone() } else { artist_line }, th::SMALL, th::text2()).truncate())
                .child(label(meta, TextStyle::new(12.0, 440.0).family(th::SANS).lh(16.0), th::text3()).truncate()),
        );

    Some(col().key("d-spotlight").w(size).gap(10.0).transition(Transition::none()).child(kit::list_heading("d-spot-h", heading, None)).child(card))
}
