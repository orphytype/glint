mod mobile_hero;
mod spotlight;

use rune::{Cursor, El, FileDialogOptions, Transition, Tx, col, el, icon, row, text_input};
use rune_kit::{Button, ButtonVariant, ControlSize};

use self::mobile_hero::{mobile_artist_bio_card, mobile_artist_hero, mobile_artist_hero_bone, mobile_artist_wave_banner, mobile_collection_hero, mobile_collection_hero_bone};
use self::spotlight::{SPOTLIGHT_W, artist_spotlight};
use crate::app::{DiscKind, DiscSort, LightboxItem, Load, Page, Popover, Sheet, State, Station, TrackSort};
use crate::i18n::{Lang, S};
use crate::theme::{self as th, Pal};
use crate::ui::design as ds;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, ListSrc, PAGE_MAX, label};
use crate::ui::pages::shared::{GRID_GAP, album_card_lazy, artist_card_lazy, column, facts_line, fit, heading_side, hscroll, hscroll_range, row_arrows, track_list_with_header};
use crate::ui::shapes::Ill;

pub(in crate::ui::pages) const HEAD_SIDE: f32 = 180.0;
pub(in crate::ui::pages) const HEAD_SIDE_S: f32 = 144.0;
pub(crate) const HEAD_COVER_R: f32 = 22.0;
pub(in crate::ui::pages) const HEAD_STEP_BY: f32 = 6.0;
pub(in crate::ui::pages) const HEAD_GAP: f32 = 24.0;

pub(super) fn head_picture(s: &State, side: f32) -> El {
    let lang = s.lang;
    let d = &s.detail;
    let radius = if d.is_artist { side * 0.5 } else { HEAD_COVER_R };
    if d.page.is_none() || (d.state.is_loading() && d.cover.is_none()) {
        return kit::bone_box(side, side, radius).key("detail-cover-bone").transition(kit::skeleton_transition());
    }
    if d.cover.is_none() {
        let base = kit::cover(s, None, side, radius);
        if let Some((uid, kind)) = s.open_own_playlist() {
            let pick_label = S::ChooseCover.get(lang);
            let pill = row()
                .pin(Some(10.0), None, Some(10.0), Some(10.0))
                .h(30.0)
                .px(12.0)
                .radius(15.0)
                .center()
                .fill(th::rgba(0x14151a, 0.84))
                .child(label(pick_label, th::SMALL, th::rgb(0xffffff)).truncate());
            return el()
                .key("detail-cover-pick")
                .role("button")
                .label(pick_label)
                .help(pick_label)
                .w(side)
                .h(side)
                .radius(radius)
                .continuous_corners()
                .cursor(Cursor::Pointer)
                .glow_press(radius)
                .on_press(move |_s: &mut State, tx: &mut Tx| {
                    let opts = FileDialogOptions { title: pick_label.to_owned(), ..Default::default() }.filter(S::ImageFiles.get(lang), &["png", "jpg", "jpeg", "webp"]);
                    tx.pick_file(opts, move |s: &mut State, res, _tx: &mut Tx| {
                        if let Ok(Some(handle)) = res {
                            s.set_playlist_cover_handle(uid, kind, handle);
                        }
                    });
                })
                .child(base)
                .child(pill);
        }
        return base;
    }
    let subtitle = if d.is_artist {
        d.monthly_listeners.map(|n| format!("{} {}", crate::i18n::group_digits(n, lang), S::ListenersPerMonth.get(lang))).unwrap_or_default()
    } else if !d.artists.is_empty() {
        d.artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ")
    } else {
        d.subtitle.clone()
    };
    let title = d.title.clone();
    let cover_tpl = d.cover.clone().unwrap_or_default();
    let artist_photos = if d.is_artist { d.photos.clone() } else { Vec::new() };
    el().key("detail-cover")
        .role("button")
        .label(title.as_str())
        .w(side)
        .h(side)
        .radius(radius)
        .continuous_corners()
        .shadow(8.0, 24.0, th::rgba(0x000000, if th::light() { 0.14 } else { 0.40 }))
        .cursor(Cursor::Pointer)
        .transition(Transition::none())
        .hov_group()
        .on_press(move |s: &mut State| {
            if artist_photos.len() > 1 {
                let items = artist_photos
                    .iter()
                    .map(|tpl| LightboxItem {
                        template: tpl.clone(),
                        title: title.clone(),
                        subtitle: subtitle.clone(),
                        source_key: "detail-cover".to_owned(),
                        source_radius: radius,
                    })
                    .collect();
                s.open_lightbox(items, 0);
            } else if !cover_tpl.is_empty() {
                s.open_lightbox_one(cover_tpl.clone(), title.clone(), subtitle.clone(), "detail-cover", radius);
            }
        })
        .child(kit::cover(s, d.cover.as_deref(), side, radius))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().fill(th::rgba(0xffffff, 0.06)).gop(0.0, 1.0))
}

fn playlist_summary(s: &State) -> String {
    let lang = s.lang;
    let d = &s.detail;
    let mut parts = Vec::new();
    for (name, value) in &d.facts {
        match name {
            S::Tracks => parts.push(value.parse::<usize>().map_or_else(|_| value.clone(), |n| lang.tracks(n))),
            S::Duration => parts.push(value.clone()),
            _ => {}
        }
    }
    facts_line(parts)
}

fn detail_facts(s: &State) -> Option<El> {
    let lang = s.lang;
    let d = &s.detail;
    if d.is_artist {
        return None;
    }
    let is_playlist = matches!(d.page, Some(Page::Playlist(..)));
    let summary = if is_playlist { playlist_summary(s) } else { String::new() };
    let release_date = d.facts.iter().find(|(n, _)| *n == S::ReleaseDate).map(|(_, v)| v.as_str());
    let version = d.facts.iter().find(|(n, _)| *n == S::Version).map(|(_, v)| v.as_str());
    let has_colophon = !summary.is_empty() || release_date.is_some() || version.is_some() || !d.labels.is_empty();
    if !has_colophon {
        return None;
    }

    let mut lines = col().grow(1.0).min_w(0.0).gap(3.0);
    if !summary.is_empty() {
        lines = lines.child(label(summary, th::SMALL, th::text3()).truncate().min_w(0.0));
    }
    let top = facts_line([release_date.unwrap_or_default().to_owned(), version.unwrap_or_default().to_owned()]);
    if !top.is_empty() {
        lines = lines.child(label(top, th::SMALL, th::text3()).truncate().min_w(0.0));
    }
    if !d.labels.is_empty() {
        lines = lines.child(label(format!("℗ {}", d.labels.join(", ")), th::SMALL, th::text3()).truncate().min_w(0.0));
    }
    let mut foot = row().key("d-about").w_full().pt(14.0).gap(16.0).items_center().transition(Transition::none()).child(lines);
    if !is_playlist || release_date.is_some() || version.is_some() || !d.labels.is_empty() {
        foot = foot.child(kit::more_link("d-details-link", S::Details.get(lang)).on_press(|s: &mut State| s.open_sheet(Sheet::Page)));
    }
    Some(foot)
}

fn head_backdrop(s: &State, w: f32, side: f32) -> Option<El> {
    let tpl = s.detail.cover.as_deref()?;
    let px = State::cover_key_px(Some(tpl), crate::art::COVER_LG)
        .and_then(|k| s.art.soft(&k))
        .or_else(|| State::cover_key_px(Some(tpl), crate::art::COVER_CARD).and_then(|k| s.art.soft(&k)))?;
    let page_w = (w - kit::rail_w()).max(0.0);
    let left = ((page_w - page_w.min(PAGE_MAX)) * 0.5).max(0.0);
    let h = kit::top_room() + 28.0 + side + 180.0;
    let strength = if th::light() { 0.38 } else { 0.56 };
    Some(
        el().key(format!("d-backdrop-{tpl}")).absolute(-left, 0.0).w(page_w).h(h).clip_fade(0.0, 0.0, 0.0, h * 0.74).transition(Transition::none()).child(
            el().key(format!("d-backdrop-img-{tpl}"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .opacity(strength)
                .transition(if kit::is_mobile() { Transition::none() } else { Transition::opacity().springs(th::SWAP) })
                .pixels_fit(&px, rune::SurfaceFit::Fill),
        ),
    )
}

pub(super) fn artist_listeners_row(n: u64, lang: Lang) -> El {
    row()
        .key("d-listeners")
        .min_w(0.0)
        .gap(5.0)
        .items_center()
        .child(label(crate::i18n::group_digits(n, lang), th::BODY_M, th::text()))
        .child(label(S::ListenersPerMonth.get(lang), th::BODY, th::text2()).truncate().min_w(0.0))
}

fn header_surface_btn(key: &'static str, ic: &'static rune::Icon, color: Option<rune::Color>, tip: &str, active: bool) -> El {
    let mut b = row()
        .key(key)
        .role("button")
        .label(tip)
        .help(tip)
        .checked(active)
        .w(40.0)
        .h(40.0)
        .radius(20.0)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .fill(if active { th::glass_hover() } else { th::glass_fill() })
        .hov(th::glass_hover())
        .press(th::glass_press())
        .hov_group()
        .glow_press(20.0);
    let glyph = icon(ic, 18.0).color(color.unwrap_or_else(th::text2));
    b = b.child(if color.is_some() { glyph } else { glyph.gcol(th::text()) });
    b
}

fn head_buttons(s: &State) -> El {
    let k = ds::kit(s);
    let lang = s.lang;
    let d = &s.detail;
    let mut bar = row().key("d-buttons").w_full().gap(8.0).items_center().flex_wrap();

    if !d.tracks.is_empty() {
        let own = d.page.as_ref().is_some_and(|p| s.queue_from(p));
        let playing = own && s.player.playing;
        let play_ic = if playing { &icons::PAUSE } else { &icons::PLAY };
        let play_tip = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };
        let play_btn = Button::new(play_tip)
            .variant(ButtonVariant::Contrast)
            .control_size(ControlSize::Large)
            .icon(play_ic)
            .help(play_tip)
            .on_press(|s: &mut State| {
                if s.detail.page.as_ref().is_some_and(|p| s.queue_from(p)) {
                    s.toggle_pause();
                } else {
                    let list = s.detail.tracks.clone();
                    s.play_all(list, false);
                }
            })
            .build(&k)
            .key("d-play");
        bar = bar.child(play_btn);

        bar = bar.child(header_surface_btn("d-shuffle", &icons::SHUFFLE, None, S::Shuffle.get(lang), false).on_press(|s: &mut State| {
            let list = s.detail.tracks.clone();
            s.play_all(list, true);
        }));
    }
    if let Some(key) = &d.like_key {
        let liked = s.is_item_liked(key);
        let tip = if liked { S::RemoveFromCollection } else { S::AddToCollection }.get(lang);
        let ic = if liked { &icons::HEART_FILL } else { &icons::HEART };
        let col = liked.then(th::like_red);
        bar = bar.child(header_surface_btn("d-like", ic, col, tip, false).on_press(|s: &mut State| s.toggle_detail_like()));
    }
    if let Some(Page::Artist(id)) = &d.page {
        let disliked = s.is_artist_disliked(id);
        let tip = if disliked {
            match lang {
                Lang::Ru => "Убрать из «Не нравится»",
                Lang::En => "Remove from dislikes",
            }
        } else {
            S::Dislike.get(lang)
        };
        let col = disliked.then(th::like_red);
        bar = bar.child(header_surface_btn("d-dislike", &icons::DISLIKE, col, tip, disliked).on_press(|s: &mut State| s.toggle_detail_dislike_artist()));
    }
    if d.is_upcoming
        && let Some(aid) = d.album_id.clone()
    {
        let saved = s.is_presaved(&aid);
        let lbl = if saved { S::Presaved } else { S::Presave }.get(lang);
        let ic = if saved { &icons::CHECK } else { &icons::HEART };
        let preview = glint_core::api::Album {
            id: aid.clone(),
            title: d.title.clone(),
            cover_uri: d.cover.clone(),
            artists: d.artists.clone(),
            year: d.year,
            kind: d.release_kind.clone(),
            upcoming: true,
            ..Default::default()
        };
        let presave_btn = Button::new(lbl)
            .variant(if saved { ButtonVariant::Neutral } else { ButtonVariant::Contrast })
            .control_size(ControlSize::Large)
            .icon(ic)
            .on_press(move |s: &mut State| s.toggle_presave(&aid, Some(preview.clone())))
            .build(&k)
            .key("d-presave");
        bar = bar.child(presave_btn);
    }
    if !d.tracks.is_empty() && !d.is_artist {
        let (dl_done, dl_active, dl_total) = s.download_progress_of(&d.tracks);
        let all_done = dl_total > 0 && dl_done >= dl_total && dl_active == 0;
        let dl_btn = if dl_active > 0 {
            row()
                .key("d-dl")
                .role("button")
                .label(S::Cancel.get(lang))
                .help(S::Cancel.get(lang))
                .w(40.0)
                .h(40.0)
                .radius(20.0)
                .continuous_corners()
                .center()
                .cursor(Cursor::Pointer)
                .fill(th::glass_fill())
                .hov(th::glass_hover())
                .press(th::glass_press())
                .on_press(|s: &mut State| s.cancel_active_downloads())
                .child(kit::spin(icon(&icons::SPINNER, 18.0).color(th::rgb(0x3dd27f))))
        } else if all_done {
            header_surface_btn("d-dl", &icons::CHECK, Some(th::rgb(0x3dd27f)), S::DownloadDone.get(lang), false).on_press(|s: &mut State| s.delete_detail_downloads())
        } else {
            header_surface_btn("d-dl", &icons::DOWNLOAD, None, S::Download.get(lang), false).on_press(|s: &mut State| s.download_detail())
        };
        bar = bar.child(dl_btn);
    }
    match &d.page {
        Some(Page::Artist(id)) => {
            let aid = id.clone();
            let title = d.title.clone();
            bar = bar.child(
                header_surface_btn("d-wave", &icons::SPARKLE, None, S::WaveByArtist.get(lang), false)
                    .on_press(move |s: &mut State| s.start_station(&Station::Artist(aid.clone()), &title)),
            );
        }
        Some(Page::Album(id)) => {
            let aid = id.clone();
            let title = d.title.clone();
            bar = bar.child(
                header_surface_btn("d-wave", &icons::SPARKLE, None, S::WaveByRelease.get(lang), false)
                    .on_press(move |s: &mut State| s.start_station(&Station::Album(aid.clone()), &title)),
            );
        }
        _ => {}
    }
    let on = s.popover_open && matches!(s.popover, Some(Popover::Actions { .. }));
    let more =
        header_surface_btn("d-more", &icons::MORE, on.then(th::text), S::More.get(lang), on).on_press(|s: &mut State| s.open_popover(Popover::Actions { anchor: "d-more".into() }));
    bar = bar.child(more);

    let mut right = row().gap(8.0).items_center();
    let mut has_right = false;
    if let Some((uid, kind)) = s.open_own_playlist() {
        let upload = Button::new(S::UploadTrack.get(lang))
            .variant(ButtonVariant::Neutral)
            .icon(&icons::UPLOAD)
            .control_size(ControlSize::Regular)
            .on_press(move |_s: &mut State, tx: &mut Tx| {
                let opts =
                    FileDialogOptions { title: S::UploadTrack.get(lang).to_owned(), ..Default::default() }.filter(S::AudioFiles.get(lang), &["mp3", "flac", "m4a", "wav", "ogg"]);
                tx.pick_file(opts, move |s: &mut State, res, _tx: &mut Tx| {
                    if let Ok(Some(handle)) = res {
                        s.upload_playlist_handles(uid, kind, vec![handle]);
                    }
                });
            })
            .build(&k)
            .key("d-upload");
        right = right.child(upload);
        has_right = true;
    }
    if matches!(d.page, Some(Page::Album(_))) && d.tracks.len() > 2 {
        right = right.child(track_sort_button(s));
        has_right = true;
    }
    if has_right {
        bar = bar.child(el().grow(1.0)).child(right);
    }
    bar
}

fn head_button_bones(s: &State) -> El {
    let d = &s.detail;
    let mut bar = row().key("d-buttons-bone").w_full().gap(8.0).items_center().flex_wrap().child(kit::button_bone("d-play-bone", kit::button_width(S::Play.get(s.lang), true)));
    if matches!(d.page, Some(Page::Artist(_) | Page::Album(_))) {
        bar = bar.child(kit::button_bone("d-like-bone", kit::BTN_H));
    }
    let parts = if matches!(d.page, Some(Page::Artist(_) | Page::Album(_))) { 3.0 } else { 2.0 };
    bar = bar.child(kit::button_bone("d-group-bone", parts * kit::BTN_H + parts - 1.0));
    bar
}

pub(in crate::ui::pages) fn detail(s: &State, w: f32) -> El {
    let p: Pal = s.pal();
    let lang = s.lang;
    let d = &s.detail;
    let all_mode = d.is_artist && d.showing_all;
    let key = if all_mode { format!("{}-all", s.page.key()) } else { s.page.key() };
    let mobile = kit::is_mobile();
    let mut body = col().gap(if mobile { 16.0 } else { 24.0 });

    let failed = matches!(d.state, Load::Failed(_));
    let coming = !failed && !matches!(d.state, Load::Ready(_));
    if !all_mode && !failed && mobile && d.is_artist {
        body = body.child(if coming { mobile_artist_hero_bone(w) } else { mobile_artist_hero(s, w) });
    } else if !all_mode && !failed && mobile && !d.is_artist {
        body = body.child(if coming { mobile_collection_hero_bone(w) } else { mobile_collection_hero(s, w) });
    } else if !all_mode && !failed {
        let cw = column(w);
        let wide = cw >= 700.0;
        let side = if wide {
            HEAD_SIDE
        } else if mobile {
            128.0
        } else {
            HEAD_SIDE_S
        };
        if let Some(b) = head_backdrop(s, w, side) {
            body = body.child(b);
        }
        let is_album = matches!(s.page, Page::Album(_));
        let title_style = if wide { th::RELEASE } else { th::RELEASE_S };
        let name = if coming && d.title.is_empty() {
            kit::text_bone("d-title-bone", title_style.line_height, 26.0, 320.0)
        } else {
            label(d.title.clone(), title_style, th::text()).max_lines(2).w_full()
        };
        let mut meta = col().key("d-meta").min_w(0.0).child(name);
        let by_w = if wide { (cw - side - HEAD_GAP).max(180.0) } else { cw.max(180.0) };
        if is_album {
            let extra = if coming {
                String::new()
            } else {
                let mut parts = Vec::new();
                if let Some(y) = d.year {
                    parts.push(y.to_string());
                }
                let one = d.facts.iter().any(|(n, v)| *n == S::Tracks && v.trim() == "1");
                if !one {
                    for (name, value) in &d.facts {
                        match name {
                            S::Tracks => parts.push(value.parse::<usize>().map_or_else(|_| value.clone(), |n| lang.tracks(n))),
                            S::Duration => parts.push(value.clone()),
                            _ => {}
                        }
                    }
                }
                facts_line(parts)
            };
            if !d.artists.is_empty() {
                let mut by_row = row().key("d-by").w_full().min_w(0.0).mt(HEAD_STEP_BY).gap(8.0).items_center().child(kit::artists_row_in_width(
                    s,
                    &d.artists,
                    th::BYLINE_M,
                    true,
                    "d-art",
                    th::text().alpha(0.88),
                    (by_w * 0.65).max(120.0),
                    true,
                ));
                if !extra.is_empty() {
                    by_row = by_row.child(label("·", th::BYLINE_M, th::text3())).child(label(extra, th::BYLINE_M, th::text3()).truncate().min_w(0.0));
                }
                meta = meta.child(by_row);
            } else if !extra.is_empty() {
                meta = meta.child(label(extra, th::BYLINE_M, th::text3()).truncate().min_w(0.0).mt(HEAD_STEP_BY));
            }
        } else if !d.artists.is_empty() {
            meta = meta.child(el().key("d-by").w_full().min_w(0.0).mt(HEAD_STEP_BY).child(kit::artists_row_in_width(
                s,
                &d.artists,
                th::BYLINE_M,
                true,
                "d-art",
                th::text().alpha(0.84),
                by_w,
                true,
            )));
        } else if !d.subtitle.is_empty() {
            meta = meta.child(label(d.subtitle.clone(), th::BYLINE_M, th::text2()).truncate().min_w(0.0).mt(HEAD_STEP_BY));
        }
        if !coming {
            if d.is_artist
                && let Some(n) = d.monthly_listeners
            {
                meta = meta.child(artist_listeners_row(n, lang).mt(6.0));
            }
            if !d.is_artist
                && let Some(desc) = d.facts.iter().find(|(n, _)| *n == S::Description).map(|(_, v)| v.trim()).filter(|v| !v.is_empty())
            {
                meta = meta.child(
                    el().key("d-desc")
                        .role("button")
                        .label(S::Details.get(lang))
                        .cursor(Cursor::Pointer)
                        .mt(8.0)
                        .max_w(580.0)
                        .on_press(|s: &mut State| s.open_sheet(Sheet::Page))
                        .child(label(desc.to_owned(), th::SMALL, th::text2()).wrap().max_lines(2).min_w(0.0)),
                );
            } else if let Some((uid, kind)) = s.open_own_playlist() {
                meta = meta.child(
                    el().key("d-desc-add")
                        .role("button")
                        .label(S::AddDescription.get(lang))
                        .cursor(Cursor::Pointer)
                        .mt(6.0)
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.ask_edit_playlist(uid, kind);
                            tx.focus_when_shown("desc-field", false);
                        })
                        .child(label(S::AddDescription.get(lang), th::SMALL, th::text3()).truncate()),
                );
            }
        } else {
            meta = meta.child(kit::text_bone("d-by-bone", th::BYLINE_M.line_height, 12.0, 200.0).mt(6.0));
        }
        let action_bar = if coming {
            Some(head_button_bones(s))
        } else if !d.tracks.is_empty() || d.like_key.is_some() || !d.facts.is_empty() || s.open_own_playlist().is_some() {
            Some(head_buttons(s))
        } else {
            None
        };
        if let Some(ab) = action_bar {
            meta = meta.child(ab.mt(14.0));
        }
        let head = if wide {
            row().key("detail-head").w_full().pt(4.0).pb(8.0).gap(28.0).items_center().transition(Transition::none()).child(head_picture(s, side)).child(meta.grow(1.0).min_w(0.0))
        } else {
            col()
                .key("detail-head")
                .w_full()
                .pt(if mobile { 4.0 } else { 10.0 })
                .pb(6.0)
                .gap(if mobile { 14.0 } else { 18.0 })
                .transition(Transition::none())
                .child(head_picture(s, side))
                .child(meta.w_full().min_w(0.0))
        };
        body = body.child(head);
    }

    match &d.state {
        Load::Ready(()) => {
            let (cols, card) = fit(w, 144.0, GRID_GAP, 8);
            let card = card.min(196.0);
            let is_playlist = matches!(d.page, Some(Page::Playlist(..)));
            if !d.tracks.is_empty() {
                let shown_count = s.detail_shown().map_or(d.tracks.len(), |v| v.len());
                let is_album_list = matches!(d.page, Some(Page::Album(_)));
                let list = if shown_count == 0 {
                    kit::empty(&p, Ill::Lens, S::NoResults.get(lang))
                } else {
                    track_list_with_header("detail-rows", shown_count, ListSrc::Detail, (!d.is_artist || all_mode).then_some(lang), is_album_list)
                };
                let section = if all_mode {
                    let count = match &d.all_tracks {
                        Load::Ready(v) => lang.tracks(v.len()),
                        _ => lang.tracks(d.tracks.len()),
                    };
                    let own = d.page.as_ref().is_some_and(|p| s.queue_from(p));
                    let playing = own && s.player.playing;
                    let play_sz = if mobile { 40.0 } else { 42.0 };
                    let ico_sz = if mobile { 38.0 } else { 36.0 };
                    let play_circle = row()
                        .key("d-all-play")
                        .role("button")
                        .label(if playing { S::Pause.get(lang) } else { S::Play.get(lang) })
                        .help(if playing { S::Pause.get(lang) } else { S::Play.get(lang) })
                        .w(play_sz)
                        .h(play_sz)
                        .radius(play_sz * 0.5)
                        .center()
                        .fill(th::solid())
                        .hov(th::solid().alpha(0.90))
                        .press(th::solid().alpha(0.80))
                        .cursor(Cursor::Pointer)
                        .glow_press_solid(play_sz * 0.5)
                        .on_press(|s: &mut State| {
                            if s.detail.page.as_ref().is_some_and(|p| s.queue_from(p)) {
                                s.toggle_pause();
                            } else {
                                let list = s.detail.tracks.clone();
                                s.play_all(list, false);
                            }
                        })
                        .child(icon(if playing { &icons::PAUSE } else { &icons::PLAY }, 16.5).color(th::on_solid()));
                    let shuf_circle = row()
                        .key("d-all-shuffle")
                        .role("button")
                        .label(S::Shuffle.get(lang))
                        .help(S::Shuffle.get(lang))
                        .w(ico_sz)
                        .h(ico_sz)
                        .radius(ico_sz * 0.5)
                        .center()
                        .fill(th::glass_fill())
                        .hov(th::glass_hover())
                        .press(th::glass_press())
                        .cursor(Cursor::Pointer)
                        .glow_press(ico_sz * 0.5)
                        .on_press(|s: &mut State| {
                            let list = s.detail.tracks.clone();
                            s.play_all(list, true);
                        })
                        .child(icon(&icons::SHUFFLE, 18.0).color(th::text2()));
                    let sort_open = s.popover_open && matches!(s.popover, Some(Popover::TrackSort { .. }));
                    let sort_active = d.sort != TrackSort::Original;
                    let sort_circle = row()
                        .key("d-sort")
                        .role("button")
                        .label(S::SortBy.get(lang))
                        .help(S::SortBy.get(lang))
                        .checked(sort_open || sort_active)
                        .w(ico_sz)
                        .h(ico_sz)
                        .radius(ico_sz * 0.5)
                        .center()
                        .fill(if sort_open || sort_active { th::glass_hover() } else { th::glass_fill() })
                        .hov(th::glass_hover())
                        .press(th::glass_press())
                        .cursor(Cursor::Pointer)
                        .glow_press(ico_sz * 0.5)
                        .on_press(|s: &mut State| s.open_popover(Popover::TrackSort { anchor: "d-sort".into() }))
                        .child(icon(&icons::SORT, 18.0).color(if sort_active { s.pal().accent } else { th::text2() }));
                    let heading = if mobile {
                        let compact_actions = row().gap(6.0).items_center().child(sort_circle).child(shuf_circle).child(play_circle);
                        row().key("d-tracks-h").w_full().gap(10.0).items_center().child(label(count, th::SMALL, th::text2()).grow(1.0).min_w(0.0).truncate()).child(compact_actions)
                    } else {
                        let left_actions = row().gap(6.0).items_center().child(play_circle).child(shuf_circle).child(sort_circle);
                        row().key("d-tracks-h").w_full().gap(12.0).items_center().child(left_actions).child(el().grow(1.0)).child(label(count, th::SMALL, th::text2()))
                    };
                    col().key("d-tracks").mt(if mobile { 2.0 } else { 4.0 }).gap(12.0).transition(Transition::none()).child(heading).child(list)
                } else if is_playlist {
                    let input = text_input(&d.filter, th::BODY)
                        .key("pl-search")
                        .single_line()
                        .grow(1.0)
                        .min_w(0.0)
                        .color(th::text())
                        .placeholder(S::SearchTrack.get(lang), th::text3())
                        .caret(s.caret_color(d.filter.focused, p.accent), p.accent.alpha(0.30))
                        .on_edit(|s: &mut State| &mut s.detail.filter);
                    let clear = (!d.filter.text.trim().is_empty()).then(|| kit::search_clear("pl-search-clear", lang).on_press(|s: &mut State| s.detail.filter.clear()));
                    let field = kit::search_field("pl-search-field", ds::input_h(), input, clear).grow(1.0).min_w(0.0);
                    let mut search_row = row().key("pl-search-row").w_full().gap(8.0).items_center().child(field);
                    if d.tracks.len() > 2 {
                        search_row = search_row.child(track_sort_button(s));
                    }
                    col().key("d-tracks").gap(14.0).child(search_row).child(list)
                } else if !d.is_artist {
                    col().key("d-tracks").child(list)
                } else {
                    let all = d.is_artist.then(|| {
                        let mut m = kit::more_link("d-all", S::All.get(lang)).on_press(|s: &mut State, tx: &mut Tx| {
                            s.show_all_artist_tracks(true);
                            tx.scroll_to_y(s.page.key(), 0.0);
                        });
                        if d.all_tracks.is_loading() {
                            m = m.child(kit::spin(icon(&icons::SPINNER, 14.0).color(th::text3())));
                        }
                        m
                    });
                    let more = heading_side(None, all);
                    let spot_side = (!mobile && w >= 920.0).then(|| artist_spotlight(s, SPOTLIGHT_W)).flatten();
                    if let Some(spot) = spot_side {
                        let top_n = shown_count.min(5);
                        let top_list = track_list_with_header("detail-rows", top_n, ListSrc::Detail, None, false);
                        let left_col =
                            col().key("d-tracks").grow(1.0).min_w(0.0).gap(10.0).child(kit::list_heading("d-tracks-h", S::PopularTracks.get(lang), more)).child(top_list);
                        row().key("d-artist-top").w_full().gap(28.0).items_start().child(left_col).child(spot)
                    } else {
                        let tracks_col = col().key("d-tracks").gap(10.0).child(kit::list_heading("d-tracks-h", S::PopularTracks.get(lang), more)).child(list);
                        if let Some(spot) = artist_spotlight(s, SPOTLIGHT_W.min(card)) {
                            col().key("d-artist-top").w_full().gap(22.0).child(tracks_col).child(spot)
                        } else {
                            tracks_col
                        }
                    }
                };
                body = body.child(if all_mode { section } else { kit::rise(section, 2) });
            }
            if !all_mode
                && mobile
                && d.is_artist
                && let Some(banner) = mobile_artist_wave_banner(s)
            {
                body = body.child(kit::rise(banner, 2));
            }
            if !all_mode && let Some(f) = detail_facts(s) {
                body = body.child(kit::rise(f, 3));
            }
            if !all_mode && !d.albums.is_empty() {
                let shown = s.shown_albums();
                let open = s.popover_open && matches!(s.popover, Some(Popover::DiscSort { .. }));
                let changed = d.disc_sort != DiscSort::default() || d.disc_kind != DiscKind::default();
                let now = changed.then(|| if d.disc_kind != DiscKind::default() { d.disc_kind.name() } else { d.disc_sort.name() }.get(lang));
                let sort = kit::sort_button_sm("d-disc-sort", s, now, open).on_press(|s: &mut State| s.open_popover(Popover::DiscSort { anchor: "d-disc-sort".into() }));
                let expanded = d.disc_expanded;
                let can_expand = shown.len() > 6 || expanded;
                let expand_btn = can_expand.then(|| {
                    kit::more_link("d-disc-expand", if expanded { S::ShowLess } else { S::ShowAll }.get(lang))
                        .on_press(|s: &mut State| s.detail.disc_expanded = !s.detail.disc_expanded)
                });
                let row_key = format!("detail-albums-{:?}-{:?}", d.disc_sort, d.disc_kind);
                let arrows = (!expanded).then(|| row_arrows(s, &row_key, shown.len(), card, w)).flatten();
                let mut kind_pills = None;
                if d.is_artist && d.albums.len() > 6 {
                    let available: Vec<DiscKind> = DiscKind::ALL.into_iter().filter(|k| *k == DiscKind::All || d.albums.iter().any(|a| k.holds(a.kind.as_deref()))).collect();
                    if available.len() > 2 {
                        let pills = row().key("d-disc-kinds").gap(6.0).flex_wrap().children(available.into_iter().map(|kind| {
                            let active = d.disc_kind == kind;
                            let count = if kind == DiscKind::All { d.albums.len() } else { d.albums.iter().filter(|a| kind.holds(a.kind.as_deref())).count() };
                            let txt = format!("{} · {count}", kind.name().get(lang));
                            row()
                                .key(format!("d-dk-{kind:?}"))
                                .role("tab")
                                .label(kind.name().get(lang))
                                .checked(active)
                                .h(28.0)
                                .px(11.0)
                                .radius(14.0)
                                .center()
                                .cursor(Cursor::Pointer)
                                .fill(if active { th::solid() } else { th::glass_fill() })
                                .hov(if active { th::solid() } else { th::glass_hover() })
                                .glow_press(14.0)
                                .on_press(move |s: &mut State| {
                                    s.detail.disc_kind = kind;
                                })
                                .child(label(txt, th::SMALL, if active { th::on_solid() } else { th::text2() }))
                        }));
                        kind_pills = Some(pills);
                    }
                }
                let releases = if shown.is_empty() {
                    row().key("d-albums-none").h(card * 0.5).items_center().child(label(S::NoneOfKind.get(lang), th::BODY, th::text3()))
                } else if expanded {
                    let list = shown.into_iter().cloned().collect::<Vec<_>>();
                    let grid_cols = cols.max(1);
                    let row_h = crate::ui::pages::shared::card_row_h(card, false);
                    crate::ui::pages::shared::virtual_grid(format!("{row_key}-grid"), list.len(), grid_cols, row_h, move |s, i, load| album_card_lazy(s, &list[i], card, load))
                } else {
                    let vis = hscroll_range(&row_key, shown.len(), card, w);
                    hscroll(s, row_key, card, shown.iter().enumerate().map(|(idx, a)| album_card_lazy(s, a, card, vis.contains(&idx))).collect())
                };
                let head_controls = match expand_btn {
                    Some(eb) => row().gap(6.0).items_center().child(eb).child(sort),
                    None => row().items_center().child(sort),
                };
                let mut disc_col = col().key("d-albums").gap(12.0).transition(Transition::none()).child(kit::heading(
                    "d-albums-h",
                    S::Discography.get(lang),
                    heading_side(arrows, Some(head_controls)),
                ));
                if let Some(pills) = kind_pills {
                    disc_col = disc_col.child(pills);
                }
                body = body.child(disc_col.child(releases));
            }
            if !all_mode && !d.also_albums.is_empty() {
                let row_key = "detail-also-albums".to_owned();
                let vis = hscroll_range(&row_key, d.also_albums.len(), card, w);
                let arrows = row_arrows(s, &row_key, d.also_albums.len(), card, w);
                body = body.child(
                    col().key("d-also-albums").gap(14.0).transition(Transition::none()).child(kit::heading("d-also-albums-h", S::AlsoOn.get(lang), arrows)).child(hscroll(
                        s,
                        row_key,
                        card,
                        d.also_albums.iter().enumerate().map(|(idx, a)| album_card_lazy(s, a, card, vis.contains(&idx))).collect(),
                    )),
                );
            }
            if !all_mode
                && mobile
                && d.is_artist
                && let Some(bio_card) = mobile_artist_bio_card(s)
            {
                body = body.child(kit::rise(bio_card, 3));
            }
            if !all_mode && !d.similar.is_empty() {
                let ar_size = (card * 0.86).floor();
                let vis = hscroll_range("detail-similar", d.similar.len(), ar_size, w);
                body = body.child(
                    col()
                        .key("d-similar")
                        .gap(14.0)
                        .transition(Transition::none())
                        .child(kit::heading("d-similar-h", S::SimilarArtists.get(lang), row_arrows(s, "detail-similar", d.similar.len(), ar_size, w)))
                        .child(hscroll(
                            s,
                            "detail-similar".into(),
                            ar_size,
                            d.similar.iter().enumerate().map(|(idx, a)| artist_card_lazy(s, a, ar_size, vis.contains(&idx))).collect(),
                        )),
                );
            }
            if d.tracks.is_empty() && d.albums.is_empty() {
                if let Some((uid, kind)) = s.open_own_playlist() {
                    let hint = if mobile { S::EmptyPlaylistMobile } else { S::EmptyPlaylistDesktop }.get(lang);
                    let k = ds::kit(s);
                    let upload_btn = Button::new(S::UploadTrack.get(lang))
                        .variant(ButtonVariant::Contrast)
                        .icon(&icons::UPLOAD)
                        .control_size(ControlSize::Regular)
                        .on_press(move |_s: &mut State, tx: &mut Tx| {
                            let opts = FileDialogOptions { title: S::UploadTrack.get(lang).to_owned(), ..Default::default() }
                                .filter(S::AudioFiles.get(lang), &["mp3", "flac", "m4a", "wav", "ogg"]);
                            tx.pick_file(opts, move |s: &mut State, res, _tx: &mut Tx| {
                                if let Ok(Some(handle)) = res {
                                    s.upload_playlist_handles(uid, kind, vec![handle]);
                                }
                            });
                        })
                        .build(&k)
                        .key("d-empty-upload");
                    let edit_btn = Button::new(S::EditPlaylist.get(lang))
                        .variant(ButtonVariant::Neutral)
                        .icon(&icons::EDIT)
                        .control_size(ControlSize::Regular)
                        .on_press(move |s: &mut State, tx: &mut Tx| {
                            s.ask_edit_playlist(uid, kind);
                            tx.focus_when_shown("name-field", false);
                        })
                        .build(&k)
                        .key("d-empty-edit");
                    body = body.child(
                        col()
                            .key("d-pl-empty")
                            .w_full()
                            .py(36.0)
                            .px(20.0)
                            .gap(12.0)
                            .items_center()
                            .radius(20.0)
                            .continuous_corners()
                            .fill(th::glass_fill())
                            .child(icon(&icons::NOTE, 32.0).color(th::text3()))
                            .child(label(S::EmptyPlaylistTitle.get(lang), th::BODY_M, th::text()))
                            .child(label(hint, th::SMALL, th::text3()).wrap().max_w(380.0).align(rune::Align::Center))
                            .child(row().mt(4.0).gap(8.0).items_center().flex_wrap().justify_center().child(upload_btn).child(edit_btn)),
                    );
                } else {
                    body = body.child(kit::empty(&p, Ill::Shelf, S::Nothing.get(lang)));
                }
            }
        }
        Load::Failed(_) => {
            if let Some(e) = kit::list_state(&d.state, s) {
                body = body.child(e);
            }
        }
        Load::Loading => body = body.child(kit::track_bones("d-track-bones", 8, !matches!(d.page, Some(Page::Album(_))))),
        Load::Idle => {}
    }
    let page_el = if mobile && !all_mode && !failed { kit::scroll_page_bleed_top(key, body) } else { kit::scroll_page_live(key, body) };
    if let Some((uid, kind)) = s.open_own_playlist() {
        page_el.on_drop_files(move |s: &mut State, paths: &[std::path::PathBuf], _tx: &mut Tx| {
            s.upload_playlist_files(uid, kind, paths.to_vec());
        })
    } else {
        page_el
    }
}

fn track_sort_button(s: &State) -> El {
    let d = &s.detail;
    let open = s.popover_open && matches!(s.popover, Some(Popover::TrackSort { .. }));
    let now = (d.sort != TrackSort::Original).then(|| d.sort.name().get(s.lang));
    kit::sort_button("d-sort", s, now, open).on_press(|s: &mut State| s.open_popover(Popover::TrackSort { anchor: "d-sort".into() }))
}
