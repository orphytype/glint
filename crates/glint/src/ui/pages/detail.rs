//! Album, playlist, and artist detail pages: header, track list, colophon/bio card, discography,
//! and similar artists.

use rune::{Align, Cursor, El, FileDialogOptions, TextStyle, Transition, Tx, col, el, icon, row, text_input};
use rune_kit::{Button, ButtonVariant, ControlSize, IconButton, IconButtonVariant};

use super::shared::{GRID_GAP, album_card_lazy, artist_card_lazy, column, facts_line, fit, heading_side, hscroll, hscroll_range, row_arrows, track_list_with_header};
use crate::app::{DiscKind, DiscSort, LightboxItem, Load, Page, Popover, Sheet, State, Station, TrackSort};
use crate::i18n::{Lang, S};
use crate::theme::{self as th, Pal};
use crate::ui::shapes::Ill;
use crate::ui::{
    ds, icons,
    kit::{self, GlowPress as _, Hover as _, ListSrc, PAGE_MAX, label},
};

pub(super) const HEAD_SIDE: f32 = 180.0;
pub(super) const HEAD_SIDE_S: f32 = 144.0;
pub(crate) const HEAD_COVER_R: f32 = 22.0;
pub(super) const HEAD_STEP_BY: f32 = 6.0;
pub(super) const HEAD_GAP: f32 = 24.0;

fn head_picture(s: &State, side: f32) -> El {
    let lang = s.lang;
    let d = &s.detail;
    let radius = if d.is_artist { side * 0.5 } else { HEAD_COVER_R };
    if d.page.is_none() || (d.state.is_loading() && d.cover.is_none()) {
        return el().key("detail-cover-bone").w(side).h(side).radius(radius).fill(kit::bone_fill());
    }
    if d.cover.is_none() {
        return kit::cover(s, None, side, radius);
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

fn detail_facts(s: &State) -> Option<El> {
    let lang = s.lang;
    let d = &s.detail;
    if d.is_artist {
        return None;
    }
    let release_date = d.facts.iter().find(|(n, _)| *n == S::ReleaseDate).map(|(_, v)| v.as_str());
    let version = d.facts.iter().find(|(n, _)| *n == S::Version).map(|(_, v)| v.as_str());
    let has_colophon = release_date.is_some() || version.is_some() || !d.labels.is_empty();
    if !has_colophon {
        return None;
    }

    let mut lines = col().grow(1.0).min_w(0.0).gap(3.0);
    let top = facts_line([release_date.unwrap_or_default().to_owned(), version.unwrap_or_default().to_owned()]);
    if !top.is_empty() {
        lines = lines.child(label(top, th::SMALL, th::text3()).truncate().min_w(0.0));
    }
    if !d.labels.is_empty() {
        lines = lines.child(label(format!("℗ {}", d.labels.join(", ")), th::SMALL, th::text3()).truncate().min_w(0.0));
    }
    let more = kit::more_link("d-details-link", S::Details.get(lang)).on_press(|s: &mut State| s.open_sheet(Sheet::Page));
    Some(row().key("d-about").w_full().pt(14.0).gap(16.0).items_center().transition(Transition::none()).child(lines).child(more))
}

fn head_backdrop(s: &State, w: f32, side: f32) -> Option<El> {
    let tpl = s.detail.cover.as_deref()?;
    // `head_picture` loads `COVER_CARD` (200px) for 140-160 pt headers; read that key first so
    // the backdrop reliably appears on every album, playlist, and artist page without waiting on
    // an unrequested `COVER_MD` copy.
    let card_pic = State::cover_key_px(Some(tpl), crate::art::COVER_CARD)?;
    let px = s.art.soft(&card_pic)?;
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

fn head_facts(s: &State, kind: S) -> String {
    let lang = s.lang;
    let d = &s.detail;
    let one = d.facts.iter().any(|(n, v)| *n == S::Tracks && v.trim() == "1");
    let mut parts = vec![kind.get(lang).to_owned()];
    if let Some(y) = d.year {
        parts.push(y.to_string());
    }
    for (name, value) in &d.facts {
        match name {
            S::Tracks if !one => parts.push(value.parse::<usize>().map_or_else(|_| value.clone(), |n| lang.tracks(n))),
            S::Duration if !one => parts.push(value.clone()),
            _ => {}
        }
    }
    facts_line(parts)
}

fn artist_listeners_row(n: u64, lang: Lang) -> El {
    row()
        .key("d-listeners")
        .min_w(0.0)
        .gap(5.0)
        .items_center()
        .child(label(crate::i18n::group_digits(n, lang), th::BODY_M, th::text()))
        .child(label(S::ListenersPerMonth.get(lang), th::BODY, th::text2()).truncate().min_w(0.0))
}

/// Borderless OpenCode `rune-kit` icon button for desktop page hero actions.
fn hero_icon_btn(k: &rune_kit::Kit, key: &'static str, ic: &'static rune::Icon, color: Option<rune::Color>, tip: &str, active: bool) -> IconButton {
    let mut b = IconButton::new(ic).variant(IconButtonVariant::GhostMuted).control_size(ControlSize::Large).side(38.0).label(tip).help(tip).pressed(active);
    if let Some(c) = color {
        b = b.skin_with(move |skin| skin.icon(c));
    }
    let _ = (k, key);
    b
}

fn head_buttons(s: &State) -> El {
    let k = ds::kit(s);
    let lang = s.lang;
    let d = &s.detail;
    let mut bar = row().key("d-buttons").w_full().gap(6.0).items_center().flex_wrap();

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
            .key("d-play")
            .mr(4.0);
        bar = bar.child(play_btn);

        bar = bar.child(
            hero_icon_btn(&k, "d-shuffle", &icons::SHUFFLE, None, S::Shuffle.get(lang), false)
                .on_press(|s: &mut State| {
                    let list = s.detail.tracks.clone();
                    s.play_all(list, true);
                })
                .build(&k)
                .key("d-shuffle"),
        );
    }
    if let Some(key) = &d.like_key {
        let liked = s.is_item_liked(key);
        let tip = if liked { S::RemoveFromCollection } else { S::AddToCollection }.get(lang);
        let ic = if liked { &icons::HEART_FILL } else { &icons::HEART };
        let col = liked.then(th::like_red);
        bar = bar.child(hero_icon_btn(&k, "d-like", ic, col, tip, false).on_press(|s: &mut State| s.toggle_detail_like()).build(&k).key("d-like"));
    }
    if !d.tracks.is_empty() && !d.is_artist {
        let (dl_done, dl_active, dl_total) = s.download_progress_of(&d.tracks);
        let all_done = dl_total > 0 && dl_done >= dl_total && dl_active == 0;
        let dl_btn = if dl_active > 0 {
            IconButton::from_el(kit::spin(icon(&icons::SPINNER, 18.0).color(th::rgb(0x3dd27f))))
                .variant(IconButtonVariant::GhostMuted)
                .control_size(ControlSize::Large)
                .side(38.0)
                .label(S::Cancel.get(lang))
                .help(S::Cancel.get(lang))
                .on_press(|s: &mut State| s.cancel_active_downloads())
                .build(&k)
                .key("d-dl")
        } else if all_done {
            hero_icon_btn(&k, "d-dl", &icons::CHECK, Some(th::rgb(0x3dd27f)), S::DownloadDone.get(lang), false)
                .on_press(|s: &mut State| s.delete_detail_downloads())
                .build(&k)
                .key("d-dl")
        } else {
            hero_icon_btn(&k, "d-dl", &icons::DOWNLOAD, None, S::Download.get(lang), false).on_press(|s: &mut State| s.download_detail()).build(&k).key("d-dl")
        };
        bar = bar.child(dl_btn);
    }
    match &d.page {
        Some(Page::Artist(id)) => {
            let aid = id.clone();
            let title = d.title.clone();
            bar = bar.child(
                hero_icon_btn(&k, "d-wave", &icons::SPARKLE, None, S::WaveByArtist.get(lang), false)
                    .on_press(move |s: &mut State| s.start_station(&Station::Artist(aid.clone()), &title))
                    .build(&k)
                    .key("d-wave"),
            );
        }
        Some(Page::Album(id)) => {
            let aid = id.clone();
            let title = d.title.clone();
            bar = bar.child(
                hero_icon_btn(&k, "d-wave", &icons::SPARKLE, None, S::WaveByRelease.get(lang), false)
                    .on_press(move |s: &mut State| s.start_station(&Station::Album(aid.clone()), &title))
                    .build(&k)
                    .key("d-wave"),
            );
        }
        _ => {}
    }
    let on = s.popover_open && matches!(s.popover, Some(Popover::Actions { .. }));
    let more = IconButton::new(&icons::MORE)
        .variant(IconButtonVariant::GhostMuted)
        .control_size(ControlSize::Large)
        .side(38.0)
        .label(S::More.get(lang))
        .help(S::More.get(lang))
        .expanded(on)
        .on_press(|s: &mut State| s.open_popover(Popover::Actions { anchor: "d-more".into() }))
        .build(&k)
        .key("d-more");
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

/// Yandex Music–inspired edge-to-edge mobile artist hero: starts flush at y = 0 under the status
/// bar with no top gap, tall high-res photo dissolving through a blurred cover layer and
/// cover-tinted gradient into the page background.
fn mobile_hero_circle_bones(count: usize) -> El {
    let mut actions = row().w_full().justify_center().gap(14.0).items_start();
    for i in 0..count {
        actions = actions.child(
            col()
                .key(format!("d-m-act-bone-{i}"))
                .w(74.0)
                .gap(7.0)
                .items_center()
                .child(el().w(52.0).h(52.0).radius(26.0).fill(kit::bone_fill()))
                .child(el().w(54.0).h(10.0).radius(5.0).fill(kit::bone_fill())),
        );
    }
    actions
}

fn mobile_artist_hero_bone(w: f32) -> El {
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let hero_h = (432.0 + kit::safe_top()).round();
    el().key("detail-head-bone")
        .w(page_w)
        .h(hero_h)
        .ml(-side_bleed)
        .clip_rounded(0.0)
        .transition(Transition::none())
        .child(el().absolute(0.0, 0.0).w(page_w).h((hero_h - 42.0).max(320.0)).clip_fade(0.0, 0.0, 0.0, 220.0).fill(kit::bone_fill()))
        .child(
            col()
                .absolute(0.0, 0.0)
                .w(page_w)
                .h(hero_h)
                .justify_end()
                .pb(4.0)
                .gap(16.0)
                .items_center()
                .child(
                    col()
                        .w_full()
                        .items_center()
                        .gap(8.0)
                        .child(el().w(200.0).h(28.0).radius(10.0).fill(kit::bone_fill()))
                        .child(el().w(148.0).h(13.0).radius(6.5).fill(kit::bone_fill())),
                )
                .child(mobile_hero_circle_bones(3)),
        )
}

fn mobile_collection_hero_bone(w: f32) -> El {
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let top_pad = kit::safe_top() + kit::MOBILE_TOP_H + 8.0;
    el().key("detail-head-bone").w(page_w).ml(-side_bleed).child(
        col()
            .w_full()
            .pt(top_pad)
            .pb(18.0)
            .px(16.0)
            .items_center()
            .gap(14.0)
            .child(el().w(196.0).h(196.0).radius(16.0).fill(kit::bone_fill()))
            .child(
                col()
                    .w_full()
                    .items_center()
                    .gap(8.0)
                    .child(el().w(210.0).h(24.0).radius(9.0).fill(kit::bone_fill()))
                    .child(el().w(140.0).h(13.0).radius(6.5).fill(kit::bone_fill())),
            )
            .child(mobile_hero_circle_bones(4)),
    )
}

fn mobile_artist_hero(s: &State, w: f32) -> El {
    let lang = s.lang;
    let light = th::light();
    let d = &s.detail;
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let hero_h = (432.0 + kit::safe_top()).round();
    let photo_h = (hero_h - 42.0).max(320.0);
    let bg = th::bg();

    let mut photo_layer = el().key("d-m-hero-photo").absolute(0.0, 0.0).w(page_w).h(photo_h).clip_fade(0.0, 0.0, 0.0, 220.0);
    if let Some(tpl) = d.cover.as_deref() {
        photo_layer = photo_layer.child(kit::cover_rect_lg(s, Some(tpl), page_w, photo_h));
    }

    // Pure top status-bar scrim that fades to 0 alpha: never paints opaque `bg` over `fx::FIELD`,
    // so the bottom of the hero merges pixel-for-pixel into the ambient page canvas on OLED screens.
    let fade = el()
        .key("d-m-hero-fade")
        .absolute(0.0, 0.0)
        .w(page_w)
        .h(hero_h)
        .linear_gradient(std::f32::consts::PI, [(0.0, bg.alpha(if light { 0.14 } else { 0.34 })), (0.28, bg.alpha(0.0)), (1.0, bg.alpha(0.0))]);

    let title_style = TextStyle::new(30.0, 820.0).family(th::SANS).tracking(-0.6).lh(34.0);
    let mut name_block = col()
        .key("d-m-hero-name")
        .w_full()
        .px(16.0)
        .items_center()
        .gap(5.0)
        .child(label(d.title.clone(), title_style, th::text()).w(page_w - 32.0).max_w(page_w - 32.0).wrap().max_lines(2).align(Align::Center));
    if let Some(n) = d.monthly_listeners {
        let listeners_txt = format!("{} {}", crate::i18n::group_digits(n, lang), S::ListenersPerMonth.get(lang));
        name_block = name_block.child(label(listeners_txt, TextStyle::new(13.5, 500.0).family(th::SANS).lh(17.0), th::text2()).align(Align::Center));
    }

    let circle_bg = if light { th::rgba(0x000000, 0.07) } else { th::rgba(0xffffff, 0.14) };
    let cap_style = TextStyle::new(12.0, 500.0).family(th::SANS).lh(15.0);
    let action_circle = |key: &'static str, ic: &'static rune::Icon, ic_col: rune::Color, bg_col: rune::Color, cap: &str| {
        col()
            .key(key)
            .role("button")
            .label(cap)
            .w(84.0)
            .gap(7.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .child(row().w(58.0).h(58.0).radius(29.0).center().fill(bg_col).glow_press(29.0).child(icon(ic, 23.0).color(ic_col)))
            .child(label(cap.to_owned(), cap_style, th::text2()).align(Align::Center).truncate().max_w(84.0))
    };

    let mut actions = row().key("d-m-actions").w_full().justify_center().gap(16.0).items_start();
    if let Some(key) = &d.like_key {
        let liked = s.is_item_liked(key);
        let like_ic = if liked { &icons::HEART_FILL } else { &icons::HEART };
        let like_col = if liked { th::like_red() } else { th::text() };
        let like_cap = match lang {
            Lang::Ru => {
                if liked {
                    "В коллекции"
                } else {
                    "Нравится"
                }
            }
            Lang::En => {
                if liked {
                    "Saved"
                } else {
                    "Like"
                }
            }
        };
        actions = actions.child(action_circle("d-m-like", like_ic, like_col, circle_bg, like_cap).on_press(|s: &mut State| s.toggle_detail_like()));
    }
    if let Some(Page::Artist(id)) = &d.page {
        let aid = id.clone();
        let title = d.title.clone();
        let wave_cap = match lang {
            Lang::Ru => "Волна",
            Lang::En => "Wave",
        };
        actions = actions.child(
            action_circle("d-m-wave", &icons::SPARKLE, th::text(), circle_bg, wave_cap).on_press(move |s: &mut State| s.start_station(&Station::Artist(aid.clone()), &title)),
        );
    }
    if !d.tracks.is_empty() {
        let own = d.page.as_ref().is_some_and(|p| s.queue_from(p));
        let playing = own && s.player.playing;
        let play_ic = if playing { &icons::PAUSE } else { &icons::PLAY };
        let play_cap = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };
        actions = actions.child(action_circle("d-m-play", play_ic, th::on_solid(), th::solid(), play_cap).on_press(|s: &mut State| {
            if s.detail.page.as_ref().is_some_and(|p| s.queue_from(p)) {
                s.toggle_pause();
            } else {
                let list = s.detail.tracks.clone();
                s.play_all(list, false);
            }
        }));
    }

    let hero_tap = d.cover.clone().map(|cover_tpl| {
        let title = d.title.clone();
        let subtitle = d.monthly_listeners.map(|n| format!("{} {}", crate::i18n::group_digits(n, lang), S::ListenersPerMonth.get(lang))).unwrap_or_default();
        let photos = d.photos.clone();
        el().key("d-m-hero-tap").absolute(0.0, 0.0).w(page_w).h((hero_h - 170.0).max(160.0)).cursor(Cursor::Pointer).on_press(move |s: &mut State| {
            if photos.len() > 1 {
                let items = photos
                    .iter()
                    .map(|tpl| LightboxItem {
                        template: tpl.clone(),
                        title: title.clone(),
                        subtitle: subtitle.clone(),
                        source_key: "d-m-hero-photo".to_owned(),
                        source_radius: 0.0,
                    })
                    .collect();
                s.open_lightbox(items, 0);
            } else {
                s.open_lightbox_one(cover_tpl.clone(), title.clone(), subtitle.clone(), "d-m-hero-photo", 0.0);
            }
        })
    });

    el().key("detail-head")
        .w(page_w)
        .h(hero_h)
        .ml(-side_bleed)
        .clip_rounded(0.0)
        .transition(Transition::none())
        .child(photo_layer)
        .child(fade)
        .child(col().absolute(0.0, 0.0).w(page_w).h(hero_h).justify_end().pb(0.0).gap(14.0).items_center().child(name_block).child(actions))
        .children(hero_tap)
}

fn detail_wave_hsl(s: &State) -> [f32; 3] {
    if let Some(tpl) = s.detail.cover.as_deref()
        && let Some(k) = State::cover_key_px(Some(tpl), crate::art::COVER_CARD)
        && let Some(pal) = s.art.palette(&k)
        && pal.wave[1] > 0.10
    {
        return [pal.wave[0], pal.wave[1].clamp(0.45, 0.88), pal.wave[2].clamp(0.44, 0.62)];
    }
    if s.palette.wave[1] > 0.10 { [s.palette.wave[0], s.palette.wave[1].clamp(0.45, 0.88), s.palette.wave[2].clamp(0.44, 0.62)] } else { [218.0, 0.56, 0.52] }
}

fn mobile_artist_wave_banner(s: &State) -> Option<El> {
    let Page::Artist(id) = &s.page else { return None };
    let lang = s.lang;
    Some(kit::wave_banner_mobile(s, "d-m-wave-banner", S::WaveByArtist.get(lang), &s.detail.title, Station::Artist(id.clone()), detail_wave_hsl(s)))
}

/// Yandex Music-inspired centered mobile header for Albums and Playlists: cover-tinted gradient
/// backdrop, centered 196px artwork, centered title/subtitle, and 3-4 clean circular action buttons.
fn mobile_collection_hero(s: &State, w: f32) -> El {
    let lang = s.lang;
    let light = th::light();
    let d = &s.detail;
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let top_pad = kit::safe_top() + kit::MOBILE_TOP_H + 8.0;

    let tint_rgb = d
        .cover
        .as_deref()
        .and_then(|tpl| State::cover_key_px(Some(tpl), crate::art::COVER_CARD))
        .and_then(|k| s.art.palette(&k))
        .map(|pal| {
            let c = pal.colors[2];
            if light {
                th::srgb([(c[0] * 0.35 + 0.62).clamp(0.0, 1.0), (c[1] * 0.35 + 0.62).clamp(0.0, 1.0), (c[2] * 0.35 + 0.62).clamp(0.0, 1.0)])
            } else {
                th::srgb([(c[0] * 0.56 + 0.06).clamp(0.0, 1.0), (c[1] * 0.56 + 0.06).clamp(0.0, 1.0), (c[2] * 0.56 + 0.06).clamp(0.0, 1.0)])
            }
        })
        .unwrap_or_else(|| th::rgb(if light { 0xd8dce3 } else { 0x20242c }));

    let cover_side = 196.0;
    let cover_el = head_picture(s, cover_side);

    let title_style = TextStyle::new(24.0, 800.0).family(th::SANS).tracking(-0.5).lh(28.0);
    let sub_style = TextStyle::new(13.5, 520.0).family(th::SANS).lh(18.0);

    let mut sub_parts: Vec<String> = Vec::new();
    if !d.artists.is_empty() {
        sub_parts.push(d.artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "));
    } else if !d.subtitle.is_empty() {
        sub_parts.push(d.subtitle.clone());
    }
    if let Some(y) = d.year {
        sub_parts.push(y.to_string());
    }
    let sub_line = facts_line(sub_parts);

    let circle_bg = if light { th::rgba(0x000000, 0.08) } else { th::rgba(0xffffff, 0.14) };
    let cap_style = TextStyle::new(11.5, 520.0).family(th::SANS).lh(14.5);
    let action_circle = |key: &'static str, ic: &'static rune::Icon, ic_col: rune::Color, bg_col: rune::Color, cap: &str| {
        col()
            .key(key)
            .role("button")
            .label(cap)
            .w(76.0)
            .gap(7.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .child(row().w(58.0).h(58.0).radius(29.0).center().fill(bg_col).glow_press(29.0).child(icon(ic, 23.0).color(ic_col)))
            .child(label(cap.to_owned(), cap_style, th::text2()).align(Align::Center).truncate().max_w(76.0))
    };

    let mut actions = row().key("d-m-col-actions").w_full().justify_center().gap(12.0).items_start();
    if let Some(key) = &d.like_key {
        let liked = s.is_item_liked(key);
        let like_ic = if liked { &icons::HEART_FILL } else { &icons::HEART };
        let like_col = if liked { th::like_red() } else { th::text() };
        let like_cap = match lang {
            Lang::Ru => {
                if liked {
                    "В коллекции"
                } else {
                    "Нравится"
                }
            }
            Lang::En => {
                if liked {
                    "Saved"
                } else {
                    "Like"
                }
            }
        };
        actions = actions.child(action_circle("d-like", like_ic, like_col, circle_bg, like_cap).on_press(|s: &mut State| s.toggle_detail_like()));
    }
    if !d.tracks.is_empty() {
        let (dl_done, dl_active, dl_total) = s.download_progress_of(&d.tracks);
        let all_done = dl_total > 0 && dl_done >= dl_total && dl_active == 0;
        let frac = if dl_total > 0 { dl_done as f32 / dl_total as f32 } else { 0.0 };
        let dl_btn = if dl_active > 0 {
            let cap = S::Cancel.get(lang);
            col()
                .key("d-dl")
                .role("button")
                .label(cap)
                .w(76.0)
                .gap(7.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .child(
                    el().w(58.0)
                        .h(58.0)
                        .radius(29.0)
                        .fill(circle_bg)
                        .glow_press(29.0)
                        .child(kit::progress_ring("d-dl-ring", 58.0, frac, true).absolute(0.0, 0.0))
                        .child(row().absolute(0.0, 0.0).w(58.0).h(58.0).center().child(icon(&icons::CLOSE, 21.0).color(th::text()))),
                )
                .child(label(cap.to_owned(), cap_style, th::text2()).align(Align::Center).truncate().max_w(76.0))
                .on_press(|s: &mut State| s.cancel_active_downloads())
        } else if all_done {
            let cap = match lang {
                Lang::Ru => "Скачано",
                Lang::En => "Downloaded",
            };
            col()
                .key("d-dl")
                .role("button")
                .label(cap)
                .w(76.0)
                .gap(7.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .child(
                    el().w(58.0)
                        .h(58.0)
                        .radius(29.0)
                        .fill(circle_bg)
                        .glow_press(29.0)
                        .child(row().absolute(0.0, 0.0).w(58.0).h(58.0).center().child(icon(&icons::CHECK, 23.0).color(th::rgb(0x3dd27f)))),
                )
                .child(label(cap.to_owned(), cap_style, th::text2()).align(Align::Center).truncate().max_w(76.0))
                .on_press(|s: &mut State| s.delete_detail_downloads())
        } else if dl_done > 0 {
            let pct = (frac * 100.0).floor().clamp(1.0, 99.0) as u32;
            let cap = format!("{pct}%");
            col()
                .key("d-dl")
                .role("button")
                .label(cap.as_str())
                .w(76.0)
                .gap(7.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .child(
                    el().w(58.0)
                        .h(58.0)
                        .radius(29.0)
                        .fill(circle_bg)
                        .glow_press(29.0)
                        .child(kit::progress_ring("d-dl-ring", 58.0, frac, false).absolute(0.0, 0.0))
                        .child(row().absolute(0.0, 0.0).w(58.0).h(58.0).center().child(icon(&icons::DOWNLOAD, 22.0).color(th::text()))),
                )
                .child(label(cap, cap_style, th::text2()).align(Align::Center).truncate().max_w(76.0))
                .on_press(|s: &mut State| s.download_detail())
        } else {
            let cap = match lang {
                Lang::Ru => "Скачать",
                Lang::En => "Download",
            };
            action_circle("d-dl", &icons::DOWNLOAD, th::text(), circle_bg, cap).on_press(|s: &mut State| s.download_detail())
        };
        actions = actions.child(dl_btn);
    }
    if !d.tracks.is_empty() {
        let own = d.page.as_ref().is_some_and(|p| s.queue_from(p));
        let playing = own && s.player.playing;
        let play_ic = if playing { &icons::PAUSE } else { &icons::PLAY };
        let play_cap = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };
        actions = actions.child(action_circle("d-play", play_ic, th::on_solid(), th::solid(), play_cap).on_press(|s: &mut State| {
            if s.detail.page.as_ref().is_some_and(|p| s.queue_from(p)) {
                s.toggle_pause();
            } else {
                let list = s.detail.tracks.clone();
                s.play_all(list, false);
            }
        }));
    }
    if let Some(Page::Album(id)) = &d.page {
        let aid = id.clone();
        let title = d.title.clone();
        let wave_cap = match lang {
            Lang::Ru => "Волна",
            Lang::En => "Wave",
        };
        actions = actions
            .child(action_circle("d-wave", &icons::SPARKLE, th::text(), circle_bg, wave_cap).on_press(move |s: &mut State| s.start_station(&Station::Album(aid.clone()), &title)));
    } else if !d.tracks.is_empty() {
        let shuf_cap = match lang {
            Lang::Ru => "Вперемешку",
            Lang::En => "Shuffle",
        };
        actions = actions.child(action_circle("d-shuffle", &icons::SHUFFLE, th::text(), circle_bg, shuf_cap).on_press(|s: &mut State| {
            let list = s.detail.tracks.clone();
            s.play_all(list, true);
        }));
    }

    let content = col()
        .w_full()
        .pt(top_pad)
        .pb(8.0)
        .px(12.0)
        .items_center()
        .gap(14.0)
        .child(cover_el)
        .child(
            col()
                .w_full()
                .items_center()
                .gap(4.0)
                .child(label(d.title.clone(), title_style, th::text()).align(Align::Center).max_lines(2))
                .children((!sub_line.is_empty()).then(|| label(sub_line, sub_style, th::text2()).align(Align::Center).truncate().max_w(page_w - 48.0))),
        )
        .child(actions);

    el().key("detail-head")
        .w(page_w)
        .ml(-side_bleed)
        .linear_gradient(
            std::f32::consts::PI,
            [
                (0.0, tint_rgb.alpha(if light { 0.85 } else { 0.72 })),
                (0.46, tint_rgb.alpha(if light { 0.42 } else { 0.36 })),
                (0.80, tint_rgb.alpha(0.07)),
                (1.0, tint_rgb.alpha(0.0)),
            ],
        )
        .child(content)
}

fn mobile_artist_bio_card(s: &State) -> Option<El> {
    let lang = s.lang;
    let light = th::light();
    let bio = s.detail.facts.iter().find(|(n, _)| *n == S::Description).map(|(_, v)| v.trim()).filter(|v| !v.is_empty())?;
    let card_bg = if light { th::rgb(0xf2f2f5) } else { th::rgb(0x0a0a0d) };
    Some(
        col()
            .key("d-m-bio-card")
            .role("button")
            .label(S::AboutArtist.get(lang))
            .w_full()
            .padding(16.0)
            .gap(8.0)
            .radius(18.0)
            .fill(card_bg)
            .cursor(Cursor::Pointer)
            .glow_press(18.0)
            .on_press(|s: &mut State| s.open_sheet(Sheet::Page))
            .child(label(S::AboutArtist.get(lang).to_owned(), TextStyle::new(17.0, 740.0).family(th::SANS).lh(22.0), th::text()))
            .child(label(bio.to_owned(), TextStyle::new(13.5, 450.0).family(th::SANS).lh(19.0), th::text2()).wrap().max_lines(3))
            .child(label(S::More.get(lang).to_owned(), TextStyle::new(13.0, 600.0).family(th::SANS).lh(16.0), th::text3()).mt(2.0)),
    )
}

pub(super) fn detail(s: &State, w: f32) -> El {
    let p: Pal = s.pal();
    let lang = s.lang;
    let d = &s.detail;
    let kind = match s.page {
        Page::Album(_) => crate::app::release_kind_name(d.release_kind.as_deref()),
        Page::Playlist(..) => S::Playlist,
        _ => S::Artist,
    };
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
        let has_by = !d.artists.is_empty() || !d.subtitle.is_empty();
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
            if d.is_artist {
                if let Some(n) = d.monthly_listeners {
                    meta = meta.child(artist_listeners_row(n, lang).mt(6.0));
                }
            } else if !is_album && !d.yandex_playlist {
                let facts = head_facts(s, kind);
                if !facts.is_empty() {
                    meta = meta.child(label(facts, th::SMALL, th::text3()).truncate().min_w(0.0).mt(if has_by { 4.0 } else { 6.0 }));
                }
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
            }
        } else {
            meta = meta.child(kit::text_bone("d-by-bone", th::BYLINE_M.line_height, 12.0, 200.0).mt(6.0));
        }
        let action_bar = if coming {
            Some(head_button_bones(s))
        } else if !d.tracks.is_empty() || d.like_key.is_some() || !d.facts.is_empty() {
            Some(head_buttons(s))
        } else {
            None
        };
        if let Some(ab) = action_bar {
            meta = meta.child(ab.mt(14.0));
        }
        // Hero row sits directly on the page backdrop wash without a boxed frame.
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
            let (_, card) = fit(w, 144.0, GRID_GAP, 8);
            let card = card.min(196.0);
            let is_playlist = matches!(d.page, Some(Page::Playlist(..)));
            if !d.tracks.is_empty() {
                let shown_count = s.detail_shown().map_or(d.tracks.len(), |v| v.len());
                let list = if shown_count == 0 {
                    kit::empty(&p, Ill::Lens, S::NoResults.get(lang))
                } else {
                    track_list_with_header("detail-rows", shown_count, ListSrc::Detail, (!d.is_artist || all_mode).then_some(lang))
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
                        .fill(if mobile { th::glass_fill() } else { rune::Color::TRANSPARENT })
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
                        .fill(if sort_open || sort_active {
                            th::veil(0.14)
                        } else if mobile {
                            th::glass_fill()
                        } else {
                            rune::Color::TRANSPARENT
                        })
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
                    // An album's list goes without a heading: the page is the album. Its sort
                    // is with the buttons at the top.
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
                    col().key("d-tracks").gap(10.0).child(kit::list_heading("d-tracks-h", S::PopularTracks.get(lang), more)).child(list)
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
                let row_key = format!("detail-albums-{:?}-{:?}", d.disc_sort, d.disc_kind);
                let arrows = row_arrows(s, &row_key, shown.len(), card, w);
                let releases = if shown.is_empty() {
                    row().key("d-albums-none").h(card * 0.5).items_center().child(label(S::NoneOfKind.get(lang), th::BODY, th::text3()))
                } else {
                    let vis = hscroll_range(&row_key, shown.len(), card, w);
                    hscroll(s, row_key, card, shown.iter().enumerate().map(|(idx, a)| album_card_lazy(s, a, card, vis.contains(&idx))).collect())
                };
                body = body.child(
                    col()
                        .key("d-albums")
                        .gap(14.0)
                        .transition(Transition::none())
                        .child(kit::heading("d-albums-h", S::Discography.get(lang), heading_side(arrows, Some(sort))))
                        .child(releases),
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
                body = body.child(kit::empty(&p, Ill::Shelf, S::Nothing.get(lang)));
            }
        }
        Load::Failed(_) => {
            if let Some(e) = kit::list_state(&d.state, s) {
                body = body.child(e);
            }
        }
        // Rows in the shape of tracks while the list loads; an album's start with a number.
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
