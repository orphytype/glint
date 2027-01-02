use crate::fx::Slot as _;
use glint_core::api::Track;
use rune::{Color, Cursor, El, Icon, PopupAnchor, TextStyle, Transition, Tx, col, el, icon, row};

use super::controls::{ctl_radius, ibtn, ibtn_gop, quiet_halo, swap_glyph};
use super::marquee::{marquee, marquee_hover, marquee_on, measure_room, room};
use super::media::{artists_row_in_width, cover_placeholder, cover_sm};
use super::{GlowPress as _, Hover as _, label};
use crate::app::{DownloadState, FromName, Page, PlayingFrom, Source, State, TrackSort};
use crate::fx;
use crate::i18n::S;
use crate::theme::{self as th, veil};
use crate::ui::icons;
use crate::ui::np::icons as np_icons;

pub const ROW_H: f32 = 60.0;
pub const ROW_COVER: f32 = 44.0;
pub const ROW_COVER_R: f32 = 9.0;
pub const QUEUE_ROW_H: f32 = 68.0;
pub const QUEUE_ROW_COVER: f32 = 50.0;
pub const QUEUE_ROW_COVER_R: f32 = 11.0;

pub fn row_h() -> f32 {
    if super::is_mobile() { 58.0 } else { ROW_H }
}

pub fn queue_row_h() -> f32 {
    if super::is_mobile() { 64.0 } else { QUEUE_ROW_H }
}

fn row_cover_sz() -> f32 {
    if super::is_mobile() { 44.0 } else { ROW_COVER }
}

fn row_title_style() -> TextStyle {
    if super::is_mobile() { TextStyle::new(15.0, 540.0).family(th::SANS).lh(20.0) } else { ROW_TITLE }
}

fn row_artist_style() -> TextStyle {
    if super::is_mobile() { TextStyle::new(13.0, 430.0).family(th::SANS).lh(17.5) } else { ROW_ARTIST }
}
const QUEUE_TITLE: TextStyle = TextStyle::new(16.0, 580.0).family(th::SANS).tracking(-0.12).lh(21.5);
const QUEUE_ARTIST: TextStyle = TextStyle::new(14.0, 440.0).family(th::SANS).lh(19.0);
const QUEUE_TIME: TextStyle = TextStyle::new(14.0, 440.0).family(th::SANS).lh(18.5).features("'tnum' 1");
pub const ROW_PAD: f32 = 8.0;
const ROW_PR: f32 = 14.0;
const ROW_GAP: f32 = 15.0;
const ROW_TITLE: TextStyle = TextStyle::new(16.0, 500.0).family(th::SANS).lh(21.5);
const ROW_ARTIST: TextStyle = TextStyle::new(14.0, 400.0).family(th::SANS).lh(19.0);
const ROW_TIME: TextStyle = TextStyle::new(14.0, 400.0).family(th::SANS).lh(18.5).features("'tnum' 1");
const ROW_BTN: f32 = 36.0;
const ROW_GLYPH: f32 = 19.0;
const ROW_DUR_W: f32 = 48.0;
pub const ROW_TIME_INSET: f32 = 2.0;
const ROW_ACTIONS: f32 = ROW_BTN * 2.0 + ROW_DUR_W + 8.0;
const ROW_NUM: f32 = 24.0;
const ROW_NUM_GAP: f32 = 10.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListSrc {
    Liked,
    Downloads,
    Dislikes,
    Detail,
    Search,
    Queue,
    History,
}

pub fn track_bones(key: &str, n: usize, covers: bool) -> El {
    const TITLES: [f32; 8] = [0.56, 0.40, 0.48, 0.62, 0.36, 0.52, 0.44, 0.58];
    const BYS: [f32; 8] = [0.30, 0.24, 0.34, 0.26, 0.22, 0.32, 0.25, 0.28];
    let mobile = super::is_mobile();
    let rh = row_h();
    let cov = row_cover_sz();
    let cov_r = if mobile { 10.0 } else { ROW_COVER_R };
    let mut list = col().key(key.to_owned()).w_full().transition(super::skeleton_transition());
    for i in 0..n {
        let phase = 0.07 * i as f64;
        let fade = if n >= 4 && i + 2 >= n { if i + 1 == n { 0.42 } else { 0.72 } } else { 1.0 };
        let lead = if covers { super::bone_box_phase(cov, cov, cov_r, phase) } else { row().w(ROW_NUM).h(cov).center().child(super::bone_box_phase(14.0, 11.0, 5.5, phase)) };
        let words = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(if mobile { 7.0 } else { 7.5 })
            .child(row().w_full().child(super::bone_surface_phase(el().w_frac(TITLES[i % 8]).h(if mobile { 13.0 } else { 11.0 }).radius(5.5), phase + 0.04)))
            .child(row().w_full().child(super::bone_surface_phase(el().w_frac(BYS[i % 8]).h(if mobile { 10.0 } else { 8.5 }).radius(4.5), phase + 0.08)));
        let tail = if mobile {
            row().gap(14.0).items_center().child(super::bone_box_phase(18.0, 18.0, 9.0, phase + 0.10)).child(super::bone_box_phase(18.0, 6.0, 3.0, phase + 0.12))
        } else {
            row().w(ROW_DUR_W).justify_end().items_center().child(super::bone_box_phase(30.0, 9.0, 4.5, phase + 0.10))
        };
        let mut r = row().key(format!("{key}-{i}")).w_full().h(rh).px(ROW_PAD).gap(if covers { 12.0 } else { ROW_NUM_GAP }).items_center().child(lead).child(words).child(tail);
        if fade < 0.99 {
            r = r.opacity(fade);
        }
        list = list.child(r);
    }
    list
}

pub fn track_fields(t: &Track) -> Vec<String> {
    let mut f = vec![t.full_title(), t.artists_line()];
    f.extend(t.albums.first().map(|a| a.title.clone()));
    f
}

impl State {
    pub fn detail_shown(&self) -> Option<std::cell::Ref<'_, Vec<usize>>> {
        let q = self.detail.filter.text.trim();
        if q.is_empty() || !matches!(self.page, Page::Playlist(..)) {
            return None;
        }
        let v = &self.detail.tracks;
        let key = (q.to_owned(), self.detail.sort, v.as_ptr() as usize, v.len());
        if *self.detail.shown_key.borrow() != key {
            let query = crate::fuzzy_match::Query::new(q);
            *self.detail.shown.borrow_mut() = match query {
                None => (0..v.len()).collect(),
                Some(qr) => crate::fuzzy_match::best(v.iter().map(|t| {
                    let f = track_fields(t);
                    qr.tier(&f.iter().map(String::as_str).collect::<Vec<_>>())
                })),
            };
            *self.detail.shown_key.borrow_mut() = key;
        }
        Some(self.detail.shown.borrow())
    }

    pub fn list(&self, src: ListSrc) -> Vec<Track> {
        match src {
            ListSrc::Liked => {
                let all = self.library.tracks.get().map_or(&[][..], Vec::as_slice);
                if self.library.filter.text.trim().is_empty() && self.library.track_filter.is_empty() && self.library.sort == TrackSort::Original {
                    all.to_vec()
                } else {
                    self.library.shown.borrow().iter().filter_map(|&i| all.get(i).cloned()).collect()
                }
            }
            ListSrc::Downloads => {
                if self.page == Page::Downloads || self.library.tab == crate::app::LibTab::Downloads {
                    self.ensure_downloaded_shown();
                    self.library.downloaded_shown.borrow().clone()
                } else {
                    self.downloaded_list()
                }
            }
            ListSrc::Dislikes => self.library.disliked_tracks.get().cloned().unwrap_or_default(),
            ListSrc::Detail => match self.detail_shown() {
                None => self.detail.tracks.clone(),
                Some(shown) => shown.iter().filter_map(|&i| self.detail.tracks.get(i).cloned()).collect(),
            },
            ListSrc::Search => self.search_view().map(|r| r.tracks.results.clone()).unwrap_or_default(),
            ListSrc::Queue => self.player.queue.clone(),
            ListSrc::History => self.listening_history.clone(),
        }
    }

    pub fn play_from_list(&mut self, src: ListSrc, id: &str) {
        if src == ListSrc::Queue {
            if let Some(i) = self.player.queue.iter().position(|t| t.id == id) {
                if self.player.index == Some(i) {
                    self.toggle_pause();
                } else {
                    self.play_index(i);
                }
            }
            return;
        }
        if self.current().is_some_and(|c| c.id == id) {
            self.toggle_pause();
            return;
        }
        if src == ListSrc::Search {
            self.remember_search();
        }
        let artist_popular = if src == ListSrc::Detail && !self.detail.showing_all {
            match &self.detail.page {
                Some(Page::Artist(aid)) => Some(aid.clone()),
                _ => None,
            }
        } else {
            None
        };
        if let Some(aid) = artist_popular {
            if let crate::app::Load::Ready(all) = &self.detail.all_tracks {
                let mut combined = all.clone();
                if let Some(i) = combined.iter().position(|t| t.id == id) {
                    self.play_queue(combined, i, Source::Manual);
                    self.playing_from = self.list_from(src);
                    return;
                }
                let pop = self.detail.tracks.clone();
                let pop_ids: std::collections::HashSet<String> = pop.iter().map(|t| t.id.clone()).collect();
                combined.retain(|t| !pop_ids.contains(&t.id));
                let mut merged = pop;
                merged.extend(combined);
                if let Some(i) = merged.iter().position(|t| t.id == id) {
                    self.play_queue(merged, i, Source::Manual);
                    self.playing_from = self.list_from(src);
                    return;
                }
            }
            let list = self.list(src);
            if let Some(i) = list.iter().position(|t| t.id == id) {
                self.play_queue(list, i, Source::Manual);
                self.playing_from = self.list_from(src);
                self.extend_artist_queue_with_all(aid);
            }
            return;
        }
        let list = self.list(src);
        if let Some(i) = list.iter().position(|t| t.id == id) {
            self.play_queue(list, i, Source::Manual);
            self.playing_from = self.list_from(src);
        }
    }

    pub fn list_from(&self, src: ListSrc) -> Option<PlayingFrom> {
        let (kind, name, page) = match src {
            ListSrc::Liked => (S::Liked, FromName::Word(S::LikedTracks), Some(Page::Library)),
            ListSrc::Downloads => (S::DownloadedTracks, FromName::Word(S::DownloadedTracks), Some(Page::Library)),
            ListSrc::Dislikes => (S::MyDislikes, FromName::Word(S::MyDislikes), Some(Page::Library)),
            ListSrc::Detail => {
                let page = self.detail.page.clone()?;
                let kind = match page {
                    Page::Album(_) => {
                        let k = crate::app::release_kind_name(self.detail.release_kind.as_deref());
                        if k == S::Album && self.detail.tracks.len() == 1 { S::Single } else { k }
                    }
                    Page::Playlist(..) => S::Playlist,
                    _ => S::Artist,
                };
                (kind, FromName::Text(self.detail.title.clone()), Some(page))
            }
            ListSrc::Search => (S::Search, FromName::Text(self.search.query.clone()), Some(Page::Search)),
            ListSrc::History => (S::Search, FromName::Word(S::ListeningHistory), Some(Page::Search)),
            ListSrc::Queue => return self.playing_from.clone(),
        };
        Some(PlayingFrom { wave: false, kind, name, page })
    }
}

fn open_track_menu(s: &mut State, track: &Track, queue_index: Option<usize>, anchor: impl Into<PopupAnchor>) {
    s.open_track_menu(track.clone(), queue_index, anchor.into());
}

pub fn bleed(list: El) -> El {
    if super::is_mobile() { list.w_full() } else { list.ml(-ROW_PAD).mr(-ROW_PAD) }
}

fn heart_glyph(size: f32) -> f32 {
    (size * 0.56).round().clamp(16.0, 20.0)
}

fn like_button(s: &State, track: &Track, size: f32, on: bool, hover_only: bool) -> El {
    like_button_with(s, track, size, heart_glyph(size), (&icons::HEART, &icons::HEART_FILL), false, on, hover_only)
}

pub fn np_like_button(s: &State, track: &Track, size: f32, glyph: f32) -> El {
    let on = s.is_liked(&track.id);
    like_button_with(s, track, size, glyph, (&np_icons::HEART, &np_icons::HEART_FILL), true, on, false)
}

#[expect(clippy::too_many_arguments, reason = "shared builder for row and player like buttons")]
fn like_button_with(s: &State, track: &Track, size: f32, glyph_px: f32, hearts: (&'static Icon, &'static Icon), quiet: bool, on: bool, hover_only: bool) -> El {
    let t = track.clone();
    let name = if on { S::Unlike.get(s.lang) } else { S::Like.get(s.lang) };
    let rest = if quiet { th::text().alpha(0.85) } else { th::text2() };
    let mut glyph = icon(if on { hearts.1 } else { hearts.0 }, glyph_px).color(if on { th::like_red() } else { rest });
    if quiet && !on {
        glyph = glyph.gcol(th::text());
    }
    if hover_only {
        glyph = glyph.gop(0.0, 1.0);
    }
    let r = if quiet { size * 0.5 } else { ctl_radius(size) };
    let mut b = row().key(format!("like-{}", track.id)).role("button").label(name).help(name).w(size).h(size).radius(r).cursor(Cursor::Pointer);
    b = if quiet { b.hov_group().child(quiet_halo(size)) } else { b.child(el().key("hov").absolute(0.0, 0.0).w_full().h_full().radius(r).hov(th::glass_hover())) };
    let mut b = b
        .glow_press(if quiet { size * 0.5 } else { r })
        .child(swap_glyph(format!("like-{}-{on}", track.id), glyph, size, glyph_px, s.burst_on && s.burst_track == track.id))
        .checked(on)
        .on_press(move |s: &mut State| {
            let liking = !s.is_liked(&t.id);
            s.toggle_like(&t);
            if liking {
                s.like_burst = s.now;
                s.burst_track = t.id.clone();
                s.burst_on = true;
            }
        });
    if s.burst_on && s.burst_track == track.id {
        b = b.child(el().key("burst").fx(fx::SPARKLES).fx_data([s.like_burst as f32, 14.0, 6.0, 0.0]).fx_bleed(40.0).absolute(0.0, 0.0).w_full().h_full().radius(r));
    }
    b
}

pub fn explicit_badge(s: &State) -> El {
    row()
        .key("explicit")
        .role("note")
        .label(S::Explicit.get(s.lang))
        .help(S::ExplicitHint.get(s.lang))
        .w(15.0)
        .h(15.0)
        .radius(3.0)
        .fill(veil(if th::light() { 0.14 } else { 0.18 }))
        .center()
        .child(label("E", TextStyle::new(9.0, 700.0).family(th::SANS).lh(10.0), th::text2()))
}

fn clean_badge(s: &State) -> El {
    let accent = s.pal().accent;
    row()
        .key("clean")
        .role("note")
        .label(S::CleanLoaded.get(s.lang))
        .help(S::CleanLoaded.get(s.lang))
        .w(18.0)
        .h(14.0)
        .radius(3.5)
        .fill(accent.alpha(0.16))
        .center()
        .child(icon(&icons::VOLUME, 11.0).color(accent))
}

pub fn fade_text(key: String, text: String, style: TextStyle, color: Color, max_w: f32) -> El {
    let max_w = max_w.max(24.0);
    let line_w = super::measure_w(&text, style).ceil();
    if line_w <= max_w + 0.5 {
        return label(text, style, color);
    }
    let strip = row().key(format!("{key}-s")).w(line_w).items_center().transition(Transition::none()).child(label(text, style, color));
    el().key(key).w(max_w).max_w(max_w).min_w(0.0).clip_fade(0.0, 0.0, 24.0, 0.0).transition(Transition::none()).child(strip)
}

fn title_line(s: &State, t: &Track, name: String, ink: Color, width: f32, moving: bool, style: TextStyle) -> El {
    let explicit = t.is_explicit();
    let clean = s.clean_tracks.contains(&t.id);
    let mobile = super::is_mobile();
    let show_exp_here = mobile && explicit;
    let line = if mobile {
        let badges = if show_exp_here { 21.0 } else { 0.0 } + if clean { 24.0 } else { 0.0 };
        let max_w = (width - badges).max(52.0);
        fade_text(format!("tl-m-{}", t.id), name, style, ink, max_w)
    } else {
        let badges = if clean { 26.0 } else { 0.0 };
        let name_w = super::measure_w(&name, style).ceil();
        let room = if width.is_finite() { (width - badges).max(40.0) } else { width };
        marquee(format!("tl-{}", t.id), room, name_w, moving, s.settings.reduce_motion, move || label(name.clone(), style, ink)).shrink()
    };
    let mut r = row().w_full().min_w(0.0).gap(6.0).items_center().child(line);
    if show_exp_here {
        r = r.child(explicit_badge(s));
    }
    if clean {
        r = r.child(clean_badge(s));
    }
    r
}

fn marker(s: &State, on_cover: bool, size: f32) -> Option<El> {
    if !fx::ready() {
        return None;
    }
    Some(el().key("playing-marker").w(size).h(size).transition(Transition::none()).fx(fx::MORPH).fx_data([
        if s.player.playing { 1.0 } else { 0.0 },
        if on_cover { 1.0 } else { 0.0 },
        0.0,
        0.0,
    ]))
}

#[expect(clippy::too_many_arguments, reason = "shared cover thumbnail builder for track and queue rows")]
fn row_cover(s: &State, t: &Track, playing: bool, hovered: bool, dim_past: bool, load_art: bool, cov: f32, cov_r: f32) -> El {
    let dim_a = if playing && fx::ready() {
        0.52
    } else if dim_past {
        0.38
    } else {
        0.0
    };
    let dim = th::rgba(0x000000, dim_a);
    let art = if load_art { cover_sm(s, t.cover_template(), cov, cov_r) } else { cover_placeholder(cov, cov_r) };
    let glyph = if cov >= 52.0 { 24.0 } else { 19.0 };
    let mark_sz = if cov >= 52.0 { 24.0 } else { 20.0 };
    let mut c = el()
        .key("rc")
        .w(cov)
        .h(cov)
        .transition(Transition::none())
        .child(art)
        .child(el().key("rc-dim").absolute(0.0, 0.0).w_full().h_full().radius(cov_r).continuous_corners().transition(Transition::none()).fill(dim));
    if playing {
        if hovered {
            c = c.child(
                row()
                    .key("rc-toggle")
                    .absolute(0.0, 0.0)
                    .w_full()
                    .h_full()
                    .center()
                    .fill(th::rgba(0x000000, 0.36))
                    .radius(cov_r)
                    .continuous_corners()
                    .transition(Transition::none())
                    .child(icon(if s.player.playing { &icons::PAUSE } else { &icons::PLAY }, glyph).color(th::rgb(0xffffff))),
            );
        } else if let Some(m) = marker(s, true, mark_sz) {
            c = c.child(row().key("rc-mark").absolute(0.0, 0.0).w_full().h_full().center().transition(Transition::none()).child(m));
        }
    } else {
        c = c
            .child(el().key("rc-play-bg").absolute(0.0, 0.0).w_full().h_full().fill(th::rgba(0x000000, 0.36)).radius(cov_r).continuous_corners().gop(0.0, 1.0))
            .child(row().key("rc-play").absolute(0.0, 0.0).w_full().h_full().center().child(icon(&icons::PLAY, glyph).color(th::rgb(0xffffff)).gop(0.0, 1.0)));
    }
    c
}

fn download_status_sized(s: &State, t: &Track, btn_sz: f32, glyph: f32) -> Option<El> {
    let state = s.downloads.get(&t.id).copied();
    let (mut ic, color, help) = match state {
        Some(DownloadState::Downloading) => (&icons::SPINNER, th::text2(), S::DownloadInProgress),
        Some(DownloadState::Done) => (&icons::DOWNLOAD, th::rgb(0x4bd27e).alpha(0.85), S::DownloadDone),
        Some(DownloadState::Failed) => (&icons::DOWNLOAD, th::rgb(0xf18a8a), S::DownloadFailed),
        None => (&icons::DOWNLOAD, th::text2(), S::Download),
    };
    let mut help_buf = None;
    if matches!(state, Some(DownloadState::Failed))
        && let Some(fail) = s.download_errors.get(&t.id)
    {
        if fail.lasting() {
            ic = &icons::ALERT;
        }
        help_buf = Some(format!("{}: {}", help.get(s.lang), crate::app::download_fail_reason(*fail).get(s.lang)));
    }
    let help_text = help_buf.as_deref().unwrap_or_else(|| help.get(s.lang));
    Some(match state {
        Some(DownloadState::Downloading) => {
            row().key(format!("download-{}", t.id)).role("status").label(help_text).help(help_text).w(btn_sz).h(btn_sz).center().child(super::spin(icon(ic, glyph).color(color)))
        }
        Some(DownloadState::Done) => {
            row().key(format!("download-done-{}", t.id)).role("status").label(help_text).help(help_text).w(btn_sz).h(btn_sz).center().child(icon(ic, glyph).color(color))
        }
        Some(DownloadState::Failed) => {
            let track = t.clone();
            ibtn(format!("download-{}", t.id), ic, glyph, btn_sz, color, help_text).on_press(move |s: &mut State| s.ask_download(vec![track.clone()]))
        }
        None => return None,
    })
}

pub fn track_row(s: &State, t: &Track, n: usize, src: ListSrc) -> El {
    track_row_lazy(s, t, n, src, true)
}

pub fn track_row_lazy(s: &State, t: &Track, n: usize, src: ListSrc, load_art: bool) -> El {
    let qi = (src == ListSrc::Queue).then(|| s.player.queue.iter().position(|queued| queued.id == t.id).unwrap_or_else(|| n.saturating_sub(1)));
    let num = (src == ListSrc::Detail && matches!(s.detail.page, Some(Page::Album(_)))).then_some(n);
    track_row_at(s, t, src, qi, num, false, n.saturating_sub(1), load_art)
}

pub fn queue_row(s: &State, t: &Track, qi: usize, dim_past: bool) -> El {
    track_row_at(s, t, ListSrc::Queue, Some(qi), None, dim_past, qi, true).on_press(move |s: &mut State| {
        if s.player.index == Some(qi) {
            s.toggle_pause();
        } else {
            s.play_index(qi);
        }
    })
}

#[expect(clippy::too_many_arguments, reason = "shared builder for list and queue track rows")]
fn track_row_at(s: &State, t: &Track, src: ListSrc, qi: Option<usize>, num: Option<usize>, dim_past: bool, row_idx: usize, load_art: bool) -> El {
    let queue = src == ListSrc::Queue;
    let playing = match (queue, qi) {
        (true, Some(i)) => s.player.index == Some(i),
        _ => s.current().is_some_and(|c| c.id == t.id),
    };
    let reorderable = !super::is_mobile()
        && ((queue && !playing)
            || (src == ListSrc::Detail
                && s.open_own_playlist().is_some()
                && s.detail.sort == TrackSort::Original
                && s.detail.filter.text.trim().is_empty()
                && s.detail.tracks.len() > 1));
    let active_drag = s.row_drag.as_ref().filter(|d| d.queue == queue && d.cur == row_idx);
    let is_dragging = active_drag.is_some();
    let ink = if playing && !queue {
        s.pal().accent
    } else if !s.track_playable(t) {
        th::text3()
    } else if dim_past {
        th::text2()
    } else {
        th::text()
    };
    let artist_ink = if dim_past { th::text3() } else { th::text2() };
    let title = t.full_title();
    let liked = s.is_liked(&t.id);
    let hot = format!("row-{}", t.id);
    let moving = marquee_on(s, &hot);
    let room_w = room(&hot);
    let mobile = super::is_mobile();
    let big_q = queue && !mobile;
    let rh = if queue { queue_row_h() } else { row_h() };
    let cov_sz = if big_q { QUEUE_ROW_COVER } else { row_cover_sz() };
    let cov_r = if big_q { QUEUE_ROW_COVER_R } else { ROW_COVER_R };
    let title_st = if big_q { QUEUE_TITLE } else { row_title_style() };
    let artist_st = if big_q { QUEUE_ARTIST } else { row_artist_style() };
    let time_st = if big_q { QUEUE_TIME } else { ROW_TIME };
    let btn_sz = if big_q {
        36.0
    } else if mobile {
        34.0
    } else {
        ROW_BTN
    };
    let glyph_sz = if big_q { 19.0 } else { ROW_GLYPH };
    let dur_w = if big_q { 50.0 } else { ROW_DUR_W };
    let actions_w = if big_q { btn_sz * 2.0 + dur_w + 10.0 } else { ROW_ACTIONS };
    let row_pl = if mobile {
        7.0
    } else if big_q {
        8.0
    } else {
        ROW_PAD
    };
    let row_pr = if mobile {
        4.0
    } else if big_q {
        12.0
    } else {
        ROW_PR
    };
    let row_gap = if mobile {
        10.0
    } else if num.is_some() {
        ROW_NUM_GAP
    } else if big_q {
        13.0
    } else {
        ROW_GAP
    };
    let dl_mobile = if mobile {
        match s.downloads.get(&t.id).copied() {
            Some(DownloadState::Done) => Some(
                row()
                    .key(format!("download-done-{}", t.id))
                    .role("status")
                    .label(S::DownloadDone.get(s.lang))
                    .w(26.0)
                    .h(btn_sz)
                    .center()
                    .child(icon(&icons::DOWNLOAD, 17.5).color(th::rgb(0x3dd27f))),
            ),
            Some(DownloadState::Downloading) => Some(
                row()
                    .key(format!("download-{}", t.id))
                    .role("status")
                    .label(S::DownloadInProgress.get(s.lang))
                    .w(26.0)
                    .h(btn_sz)
                    .center()
                    .child(super::spin(icon(&icons::SPINNER, 16.5).color(th::text2()))),
            ),
            _ => None,
        }
    } else {
        None
    };
    let mobile_q_grip = mobile && queue && qi.is_some_and(|q| Some(q) > s.player.index);
    let mobile_row_w = (s.win_w.get() - 2.0 * super::page_pad()).max(260.0);
    let mobile_actions_w = btn_sz + if dl_mobile.is_some() { 26.0 } else { 0.0 } + if mobile_q_grip { 30.0 } else { 0.0 };
    let mobile_lead_w = if num.is_some() { ROW_NUM + ROW_NUM_GAP } else { row_cover_sz() + row_gap };
    let mobile_text_w = (mobile_row_w - row_pl - row_pr - mobile_lead_w - row_gap - mobile_actions_w).max(108.0);
    let meta = if mobile {
        if !t.artists.is_empty() {
            artists_row_in_width(s, &t.artists, artist_st, false, &format!("{hot}-ar"), artist_ink, mobile_text_w, false)
        } else {
            fade_text(format!("ar-m-{}", t.id), t.artists_line(), artist_st, artist_ink, mobile_text_w)
        }
    } else {
        artists_row_in_width(s, &t.artists, artist_st, false, &format!("{hot}-ar"), artist_ink, room_w, moving)
    };
    let (id, t2, t3) = (t.id.clone(), t.clone(), t.clone());
    let more_key = if let Some(q) = qi { format!("more-q-{q}-{}", t.id) } else { format!("more-{}", t.id) };
    let more_anchor = more_key.clone();

    let actions = if mobile {
        let more =
            ibtn(more_key, &icons::MORE_VERT, 20.0, btn_sz, th::text3(), S::More.get(s.lang)).on_press(move |s: &mut State| open_track_menu(s, &t3, qi, more_anchor.clone()));
        let grip = mobile_q_grip.then(|| {
            row()
                .key(format!("q-grip-{row_idx}"))
                .w(30.0)
                .h(rh)
                .center()
                .cursor(Cursor::Grab)
                .on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut Tx| s.drag_row(true, row_idx, d, tx))
                .touch_drag_axis(false)
                .claims_drag_axis(true)
                .child(icon(&icons::DRAG_GRIP, 17.0).color(th::text3().alpha(0.72)))
        });
        row()
            .key(format!("row-actions-{}", t.id))
            .w(mobile_actions_w)
            .min_w(mobile_actions_w)
            .max_w(mobile_actions_w)
            .h(rh)
            .justify_end()
            .items_center()
            .children(dl_mobile)
            .child(more)
            .children(grip)
    } else {
        let kept_unliked = !liked && s.unliked_kept.contains(&t.id);
        let heart = like_button(s, t, btn_sz, liked, !liked && !kept_unliked);
        let more = ibtn_gop(more_key, &icons::MORE, if big_q { 19.5 } else { 18.0 }, btn_sz, th::text2(), S::More.get(s.lang))
            .on_press(move |s: &mut State| open_track_menu(s, &t3, qi, more_anchor.clone()));
        let tail_slot = el()
            .w(dur_w)
            .h(btn_sz)
            .child(
                row()
                    .absolute(0.0, 0.0)
                    .w(dur_w)
                    .h(btn_sz)
                    .justify_end()
                    .items_center()
                    .child(label(crate::player::fmt_time(t.duration_ms.unwrap_or(0)), time_st, th::text2()).gop(1.0, 0.0)),
            )
            .child(row().absolute(0.0, 0.0).w(dur_w).h(btn_sz).justify_end().items_center().child(more));
        row()
            .key(format!("row-actions-{}", t.id))
            .w(actions_w)
            .h(btn_sz)
            .gap(if big_q { 5.0 } else { 4.0 })
            .justify_end()
            .items_center()
            .children(download_status_sized(s, t, btn_sz, glyph_sz))
            .child(heart)
            .child(tail_slot)
    };

    let swipe_key = if let Some(q) = qi { format!("sw-q-{q}-{}", t.id) } else { format!("sw-{row_idx}-{}", t.id) };
    let can_swipe_mobile = mobile && !reorderable && !(queue && playing);
    let mut r = row()
        .key(hot.clone())
        .role("button")
        .label(title.as_str())
        .h(rh)
        .pl(row_pl)
        .pr(row_pr)
        .gap(row_gap)
        .items_center()
        .radius(if big_q { 15.0 } else { 13.0 })
        .continuous_corners()
        .cursor(Cursor::Pointer)
        .fill(if is_dragging { th::surface_selected() } else { Color::TRANSPARENT })
        .hov(th::glass_hover())
        .press(th::glass_press())
        .on_press(move |s: &mut State| {
            if let Some(q) = qi
                && queue
            {
                s.play_index(q);
            } else {
                s.play_from_list(src, &id);
            }
        })
        .on_secondary_press(move |s: &mut State, press, _tx: &mut Tx| open_track_menu(s, &t2, qi, press))
        .hov_group()
        .on_hover_change(marquee_hover(hot.clone()));
    let swipe_dx = if can_swipe_mobile { s.row_swipe.as_ref().filter(|(k, _)| k == &swipe_key).map_or(0.0, |(_, x)| *x) } else { 0.0 };
    if reorderable {
        r = r.on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut Tx| s.drag_row(queue, row_idx, d, tx));
    } else if can_swipe_mobile {
        let sk = swipe_key.clone();
        let swipe_track = t.clone();
        r = r
            .on_drag(move |s: &mut State, d: &mut rune::Drag, _tx: &mut Tx| match d.phase {
                rune::Phase::Down => {
                    d.data = 0.0;
                }
                rune::Phase::Move => {
                    if d.cancelled() {
                        if s.row_swipe.as_ref().is_some_and(|(k, _)| k == &sk) {
                            s.row_swipe = None;
                        }
                        return;
                    }
                    let raw = d.dx;
                    let clamped = if raw.abs() <= 60.0 {
                        raw
                    } else {
                        let over = raw.abs() - 60.0;
                        raw.signum() * (60.0 + over * 0.24).min(88.0)
                    };
                    if d.data == 0.0 && clamped.abs() >= 54.0 {
                        d.data = 1.0;
                        crate::haptic::tick();
                    } else if d.data == 1.0 && clamped.abs() < 46.0 {
                        d.data = 0.0;
                        crate::haptic::tick();
                    }
                    s.row_swipe = Some((sk.clone(), clamped));
                }
                rune::Phase::Up => {
                    let triggered = s.row_swipe.take().filter(|(k, _)| k == &sk).map_or(0.0, |(_, x)| x);
                    if !d.cancelled() {
                        if triggered >= 54.0 {
                            if let Some(q) = qi
                                && queue
                            {
                                s.move_in_queue_next(q);
                            } else {
                                s.queue_next(swipe_track.clone());
                            }
                        } else if triggered <= -54.0 {
                            if let Some(q) = qi
                                && queue
                            {
                                s.remove_from_queue(q);
                            } else {
                                s.toggle_like(&swipe_track);
                            }
                        }
                    }
                }
            })
            .touch_drag_axis(true)
            .claims_drag_axis(true);
    }
    let any_drag = s.row_drag.as_ref().is_some_and(|d| d.queue == queue);
    if is_dragging {
        r = r.cursor(Cursor::Grabbing).border(0.75, th::border_strong()).shadow(0.0, 12.0, th::rgba(0x000000, if th::light() { 0.16 } else { 0.38 })).scale(1.02);
    } else if any_drag {
        r = r.opacity(0.58);
    }
    if let Some(drag) = active_drag {
        let residual = drag.dy - (drag.cur as f32 - drag.start as f32) * rh;
        r = r.offset(0.0, residual).raise().instant_changes();
    } else if any_drag {
        r = r.animated_changes().motion(rune::Spring::new(0.24, 0.86));
    } else if can_swipe_mobile {
        if swipe_dx.abs() > 0.5 {
            r = r.offset(swipe_dx, 0.0).instant_changes();
        } else {
            r = r.offset(0.0, 0.0).animated_changes().motion(rune::Spring::new(0.26, 0.80));
        }
    }
    r = if mobile { r.w(mobile_row_w).max_w(mobile_row_w) } else { r.w_full() };
    let lead = match num {
        Some(n) => row_number(s, n, playing, moving),
        None => row_cover(s, t, playing, moving, dim_past, load_art, cov_sz, cov_r),
    };
    let mid = if mobile {
        col().w(mobile_text_w).max_w(mobile_text_w).min_w(0.0).h_full().justify_center().gap(2.0).child(title_line(s, t, title, ink, mobile_text_w, false, title_st)).child(meta)
    } else {
        let sub_row = if t.is_explicit() { row().w_full().min_w(0.0).gap(6.0).items_center().child(explicit_badge(s)).child(meta) } else { meta };
        measure_room(
            col().grow(1.0).min_w(0.0).h_full().justify_center().gap(if big_q { 3.5 } else { 2.0 }).child(title_line(s, t, title, ink, room_w, moving, title_st)).child(sub_row),
            hot,
        )
    };
    r = r.child(lead).child(mid).child(actions);
    if can_swipe_mobile {
        let row_r = crate::ui::design::row_r();
        let mut wrap = el().key(format!("{swipe_key}-sw")).w(mobile_row_w).max_w(mobile_row_w).h(rh).radius(row_r).continuous_corners().clip_rounded(row_r);
        if swipe_dx.abs() > 2.0 {
            let is_right = swipe_dx > 0.0;
            let progress = (swipe_dx.abs() / 54.0).clamp(0.0, 1.0);
            let ease = progress * progress * (3.0 - 2.0 * progress);
            let armed = swipe_dx.abs() >= 54.0;
            let (ic, active_col) = if is_right {
                (&icons::QUEUE_NEXT, s.pal().accent)
            } else if queue {
                (&icons::TRASH, th::rgb(0xff5c5c))
            } else if liked {
                (&icons::HEART, th::text2())
            } else {
                (&icons::HEART_FILL, th::like_red())
            };
            let glyph_sz = 22.0;
            let slot_sz = 32.0;
            let cx = if is_right { (swipe_dx * 0.5).max(16.0) } else { mobile_row_w - (swipe_dx.abs() * 0.5).max(16.0) };
            let icon_scale = if armed { 1.22 } else { 0.52 + 0.46 * ease };
            let icon_col = if armed { active_col } else { th::text2().alpha(0.75 + 0.25 * ease) };
            let bounce = rune::Spring::new(0.24, 0.36);
            let glyph_slot = row()
                .key(format!("{swipe_key}-sw-ic"))
                .absolute((cx - slot_sz * 0.5).round(), ((rh - slot_sz) * 0.5).round())
                .w(slot_sz)
                .h(slot_sz)
                .center()
                .animated_changes()
                .origin(0.5, 0.5)
                .scale(icon_scale)
                .scale_motion(bounce)
                .opacity(ease)
                .child(icon(ic, glyph_sz).color(icon_col));
            wrap = wrap.child(glyph_slot);
        }
        wrap.child(r)
    } else {
        r
    }
}

fn row_number(s: &State, n: usize, playing: bool, hovered: bool) -> El {
    let mut c = el().key("rn").w(ROW_NUM).h(ROW_COVER).transition(Transition::none());
    if playing {
        let inner = if hovered {
            icon(if s.player.playing { &icons::PAUSE } else { &icons::PLAY }, 20.0).color(th::text())
        } else if let Some(m) = marker(s, false, 20.0) {
            m
        } else {
            label(n.to_string(), th::TIME, s.pal().accent)
        };
        c = c.child(row().absolute(0.0, 0.0).w_full().h_full().center().transition(Transition::none()).child(inner));
    } else {
        c = c
            .child(row().absolute(0.0, 0.0).w_full().h_full().center().child(label(n.to_string(), th::TIME, th::text3()).gop(1.0, 0.0)))
            .child(row().absolute(0.0, 0.0).w_full().h_full().center().child(icon(&icons::PLAY, 20.0).color(th::text()).gop(0.0, 1.0)));
    }
    c
}

pub fn track_list_header(lang: crate::i18n::Lang, numbered: bool) -> El {
    let title_lbl = match lang {
        crate::i18n::Lang::Ru => "Название",
        crate::i18n::Lang::En => "Title",
    };
    let hdr_style = TextStyle::new(12.5, 500.0).family(th::SANS).lh(16.0);
    let mut r = row().w_full().h(34.0).pl(ROW_PAD).pr(ROW_PR).gap(if numbered { ROW_NUM_GAP } else { ROW_GAP }).items_center();
    if numbered {
        r = r.child(label("#", hdr_style, th::text3()).w(ROW_NUM).align(rune::Align::Center));
    }
    r = r.child(label(title_lbl, hdr_style, th::text3()).grow(1.0).min_w(0.0)).child(
        row().w(ROW_ACTIONS).gap(4.0).justify_end().items_center().child(row().w(ROW_DUR_W).justify_end().items_center().child(icon(&icons::CLOCK, 15.0).color(th::text3()))),
    );
    col().key("track-list-hdr").w_full().mb(6.0).child(r).child(row().w_full().px(ROW_PAD).child(el().w_full().h(1.0).fill(veil(0.08))))
}
