use rune::{Align, Cursor, El, TextStyle, Transition, col, el, icon, row};

use super::head_picture;
use crate::app::{LightboxItem, Page, Sheet, State, Station};
use crate::i18n::{Lang, S};
use crate::theme as th;
use crate::ui::icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, label};
use crate::ui::pages::shared::{column, facts_line};

fn mobile_hero_circle_bones(count: usize) -> El {
    let mut actions = row().w_full().justify_center().gap(14.0).items_start();
    for i in 0..count {
        actions =
            actions.child(col().key(format!("d-m-act-bone-{i}")).w(74.0).gap(7.0).items_center().child(kit::bone_box(52.0, 52.0, 26.0)).child(kit::bone_box(54.0, 10.0, 5.0)));
    }
    actions
}

pub(super) fn mobile_artist_hero_bone(w: f32) -> El {
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let hero_h = ((page_w * 1.14).clamp(404.0, 496.0) + kit::safe_top()).round();
    el().key("detail-head-bone").w(page_w).h(hero_h).ml(-side_bleed).transition(kit::skeleton_transition()).child(kit::bone_hero_fade(page_w, hero_h)).child(
        col()
            .absolute(0.0, 0.0)
            .w(page_w)
            .h(hero_h)
            .justify_end()
            .pb(4.0)
            .gap(16.0)
            .items_center()
            .child(col().w_full().items_center().gap(8.0).child(kit::bone_box(200.0, 28.0, 10.0)).child(kit::bone_box(148.0, 13.0, 6.5)))
            .child(mobile_hero_circle_bones(3)),
    )
}

pub(super) fn mobile_collection_hero_bone(w: f32) -> El {
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let top_pad = kit::safe_top() + kit::MOBILE_TOP_H + 22.0;
    let cover_side = (page_w * 0.68).clamp(236.0, 296.0).round();
    let fade_h = top_pad + cover_side + 170.0;
    el().key("detail-head-bone").w(page_w).ml(-side_bleed).transition(kit::skeleton_transition()).child(kit::bone_hero_fade(page_w, fade_h)).child(
        col()
            .w_full()
            .pt(top_pad)
            .pb(18.0)
            .px(16.0)
            .items_center()
            .gap(16.0)
            .child(kit::bone_box(cover_side, cover_side, 22.0))
            .child(col().w_full().items_center().gap(8.0).child(kit::bone_box(210.0, 24.0, 9.0)).child(kit::bone_box(140.0, 13.0, 6.5)))
            .child(mobile_hero_circle_bones(4)),
    )
}

pub(super) fn mobile_artist_hero(s: &State, w: f32) -> El {
    let lang = s.lang;
    let light = th::light();
    let d = &s.detail;
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let hero_h = ((page_w * 1.14).clamp(404.0, 496.0) + kit::safe_top()).round();
    let photo_h = (hero_h - 20.0).max(372.0);
    let bg = th::bg();

    let mut photo_layer = el().key("d-m-hero-photo").absolute(0.0, 0.0).w(page_w).h(photo_h).clip_fade(0.0, 0.0, 0.0, 210.0);
    if let Some(tpl) = d.cover.as_deref() {
        photo_layer = photo_layer.child(kit::cover_rect_lg(s, Some(tpl), page_w, photo_h));
    }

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

    let cap_style = TextStyle::new(12.0, 500.0).family(th::SANS).lh(15.0);
    let action_circle = |key: &'static str, ic: &'static rune::Icon, ic_col: rune::Color, primary: bool, cap: &str| {
        let kind = if primary { crate::fx::SurfaceGlass::FrostedActive } else { crate::fx::SurfaceGlass::FrostedPill };
        let mut circle = row().w(52.0).h(52.0).radius(26.0).continuous_corners().center().glow_press(26.0);
        if light {
            circle = circle.shadow(2.0, 10.0, th::rgba(0x111118, if primary { 0.11 } else { 0.07 }));
        }
        let circle = circle
            .child(crate::ui::design::surface_glass_layer(kind, 26.0, if primary { 0.28 } else { 0.0 }, false))
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(26.0).continuous_corners().fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
            .child(icon(ic, if primary { 23.0 } else { 21.0 }).color(ic_col));
        col()
            .key(key)
            .role("button")
            .label(cap)
            .w(76.0)
            .gap(6.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .child(circle)
            .child(label(cap.to_owned(), cap_style, th::text2()).align(Align::Center).truncate().max_w(76.0))
    };

    let mut actions = row().key("d-m-actions").w_full().justify_center().gap(10.0).items_start();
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
        actions = actions.child(action_circle("d-m-like", like_ic, like_col, false, like_cap).on_press(|s: &mut State| s.toggle_detail_like()));
    }
    if let Some(Page::Artist(id)) = &d.page {
        let aid = id.clone();
        let title = d.title.clone();
        let wave_cap = match lang {
            Lang::Ru => "Волна",
            Lang::En => "Wave",
        };
        actions = actions
            .child(action_circle("d-m-wave", &icons::SPARKLE, th::text(), false, wave_cap).on_press(move |s: &mut State| s.start_station(&Station::Artist(aid.clone()), &title)));
    }
    if !d.tracks.is_empty() {
        let own = d.page.as_ref().is_some_and(|p| s.queue_from(p));
        let playing = own && s.player.playing;
        let play_ic = if playing { &icons::PAUSE } else { &icons::PLAY };
        let play_cap = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };
        actions = actions.child(action_circle("d-m-play", play_ic, th::text(), true, play_cap).on_press(|s: &mut State| {
            if s.detail.page.as_ref().is_some_and(|p| s.queue_from(p)) {
                s.toggle_pause();
            } else {
                let list = s.detail.tracks.clone();
                s.play_all(list, false);
            }
        }));
    }
    if let Some(Page::Artist(id)) = &d.page {
        let disliked = s.is_artist_disliked(id);
        let dis_col = if disliked { th::like_red() } else { th::text() };
        let dis_cap = if disliked {
            match lang {
                Lang::Ru => "Скрыт",
                Lang::En => "Hidden",
            }
        } else {
            S::Dislike.get(lang)
        };
        actions = actions.child(action_circle("d-m-dislike", &icons::DISLIKE, dis_col, false, dis_cap).on_press(|s: &mut State| s.toggle_detail_dislike_artist()));
    }

    // Place the full-height tap target above the gradient scrim and below the action buttons
    // so tapping anywhere on the photo or its bottom fade opens the photo viewer.
    let hero_tap = d.cover.clone().map(|cover_tpl| {
        let title = d.title.clone();
        let subtitle = d.monthly_listeners.map(|n| format!("{} {}", crate::i18n::group_digits(n, lang), S::ListenersPerMonth.get(lang))).unwrap_or_default();
        let photos = d.photos.clone();
        el().key("d-m-hero-tap").absolute(0.0, 0.0).w(page_w).h(hero_h).cursor(Cursor::Pointer).on_press(move |s: &mut State| {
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
        .children(hero_tap)
        .child(col().absolute(0.0, 0.0).w(page_w).h(hero_h).justify_end().pb(0.0).gap(14.0).items_center().child(name_block).child(actions))
}

fn detail_wave_hsl(s: &State) -> [f32; 3] {
    if let Some(tpl) = s.detail.cover.as_deref()
        && let Some(pal) = State::cover_key_px(Some(tpl), crate::art::COVER_LG)
            .and_then(|k| s.art.palette(&k))
            .or_else(|| State::cover_key_px(Some(tpl), crate::art::COVER_CARD).and_then(|k| s.art.palette(&k)))
        && pal.wave[1] > 0.10
    {
        return [pal.wave[0], pal.wave[1].clamp(0.45, 0.88), pal.wave[2].clamp(0.44, 0.62)];
    }
    if s.palette.wave[1] > 0.10 { [s.palette.wave[0], s.palette.wave[1].clamp(0.45, 0.88), s.palette.wave[2].clamp(0.44, 0.62)] } else { [218.0, 0.56, 0.52] }
}

pub(super) fn mobile_artist_wave_banner(s: &State) -> Option<El> {
    let Page::Artist(id) = &s.page else { return None };
    let lang = s.lang;
    Some(kit::wave_banner_mobile(s, "d-m-wave-banner", S::WaveByArtist.get(lang), &s.detail.title, Station::Artist(id.clone()), detail_wave_hsl(s)))
}

pub(super) fn mobile_collection_hero(s: &State, w: f32) -> El {
    let lang = s.lang;
    let light = th::light();
    let d = &s.detail;
    let page_w = (w - kit::rail_w()).max(320.0);
    let side_bleed = ((page_w - column(w)) * 0.5).max(0.0);
    let top_pad = kit::safe_top() + kit::MOBILE_TOP_H + 22.0;

    let tint_rgb = d
        .cover
        .as_deref()
        .and_then(|tpl| {
            State::cover_key_px(Some(tpl), crate::art::COVER_LG)
                .and_then(|k| s.art.palette(&k))
                .or_else(|| State::cover_key_px(Some(tpl), crate::art::COVER_CARD).and_then(|k| s.art.palette(&k)))
        })
        .map(|pal| {
            let c = pal.colors[2];
            if light {
                th::srgb([(c[0] * 0.35 + 0.62).clamp(0.0, 1.0), (c[1] * 0.35 + 0.62).clamp(0.0, 1.0), (c[2] * 0.35 + 0.62).clamp(0.0, 1.0)])
            } else {
                th::srgb([(c[0] * 0.56 + 0.06).clamp(0.0, 1.0), (c[1] * 0.56 + 0.06).clamp(0.0, 1.0), (c[2] * 0.56 + 0.06).clamp(0.0, 1.0)])
            }
        })
        .unwrap_or_else(|| th::rgb(if light { 0xd8dce3 } else { 0x20242c }));

    let cover_side = (page_w * 0.68).clamp(236.0, 296.0).round();
    let cover_el = head_picture(s, cover_side);

    let title_style = TextStyle::new(24.0, 800.0).family(th::SANS).tracking(-0.5).lh(28.0);
    let sub_style = TextStyle::new(13.5, 520.0).family(th::SANS).lh(18.0);

    let sub_max_w = (page_w - 48.0).max(120.0);
    let sub_el = if !d.artists.is_empty() {
        let year_str = d.year.map(|y| y.to_string());
        let year_extra = year_str.as_ref().map_or(0.0, |ys| kit::measure_w(ys, sub_style).ceil() + 20.0);
        let art_max_w = (sub_max_w - year_extra).max(80.0);
        let mut by_row = row().key("d-m-by").max_w(sub_max_w).justify_center().items_center().gap(6.0).child(kit::artists_row_in_width(
            s,
            &d.artists,
            sub_style,
            false,
            "d-m-art",
            th::text().alpha(0.84),
            art_max_w,
            true,
        ));
        if let Some(ys) = year_str {
            by_row = by_row.child(label("·", sub_style, th::text3())).child(label(ys, sub_style, th::text3()));
        }
        Some(by_row)
    } else {
        let mut sub_parts: Vec<String> = Vec::new();
        if !d.subtitle.is_empty() {
            sub_parts.push(d.subtitle.clone());
        }
        if let Some(y) = d.year {
            sub_parts.push(y.to_string());
        }
        let sub_line = facts_line(sub_parts);
        (!sub_line.is_empty()).then(|| label(sub_line, sub_style, th::text2()).align(Align::Center).truncate().max_w(sub_max_w))
    };

    let cap_style = TextStyle::new(11.5, 520.0).family(th::SANS).lh(14.5);
    let glass_circle_50 = |primary: bool| {
        let kind = if primary { crate::fx::SurfaceGlass::FrostedActive } else { crate::fx::SurfaceGlass::FrostedPill };
        let mut c = el().w(50.0).h(50.0).radius(25.0).continuous_corners().glow_press(25.0);
        if light {
            c = c.shadow(2.0, 10.0, th::rgba(0x111118, if primary { 0.11 } else { 0.07 }));
        }
        c.child(crate::ui::design::surface_glass_layer(kind, 25.0, if primary { 0.28 } else { 0.0 }, false))
            .child(el().absolute(0.0, 0.0).w_full().h_full().radius(25.0).continuous_corners().fill(rune::Color::TRANSPARENT).hov(th::glass_hover()).press(th::glass_press()))
    };
    let action_circle = |key: &'static str, ic: &'static rune::Icon, ic_col: rune::Color, primary: bool, cap: &str| {
        col()
            .key(key)
            .role("button")
            .label(cap)
            .w(72.0)
            .gap(6.0)
            .items_center()
            .cursor(Cursor::Pointer)
            .child(glass_circle_50(primary).child(row().absolute(0.0, 0.0).w(50.0).h(50.0).center().child(icon(ic, if primary { 22.0 } else { 21.0 }).color(ic_col))))
            .child(label(cap.to_owned(), cap_style, th::text2()).align(Align::Center).truncate().max_w(72.0))
    };

    let mut actions = row().key("d-m-col-actions").w_full().justify_center().gap(12.0).items_start();
    if d.tracks.is_empty()
        && let Some((uid, kind)) = s.open_own_playlist()
    {
        let edit_cap = match lang {
            Lang::Ru => "Изменить",
            Lang::En => "Edit",
        };
        let del_cap = match lang {
            Lang::Ru => "Удалить",
            Lang::En => "Delete",
        };
        let del_title = d.title.clone();
        actions = actions
            .child(action_circle("d-m-edit", &icons::EDIT, th::text(), false, edit_cap).on_press(move |s: &mut State, tx: &mut rune::Tx| {
                s.ask_edit_playlist(uid, kind);
                tx.focus_when_shown("name-field", false);
            }))
            .child(action_circle("d-m-delete", &icons::TRASH, th::like_red(), false, del_cap).on_press(move |s: &mut State| {
                s.ask_delete_playlist(uid, kind, del_title.clone());
            }));
    }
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
        actions = actions.child(action_circle("d-like", like_ic, like_col, false, like_cap).on_press(|s: &mut State| s.toggle_detail_like()));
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
                .w(72.0)
                .gap(6.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .child(
                    glass_circle_50(false)
                        .child(kit::progress_ring("d-dl-ring", 50.0, frac, true).absolute(0.0, 0.0))
                        .child(row().absolute(0.0, 0.0).w(50.0).h(50.0).center().child(icon(&icons::CLOSE, 20.0).color(th::text()))),
                )
                .child(label(cap.to_owned(), cap_style, th::text2()).align(Align::Center).truncate().max_w(72.0))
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
                .w(72.0)
                .gap(6.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .child(glass_circle_50(false).child(row().absolute(0.0, 0.0).w(50.0).h(50.0).center().child(icon(&icons::CHECK, 21.0).color(th::rgb(0x3dd27f)))))
                .child(label(cap.to_owned(), cap_style, th::text2()).align(Align::Center).truncate().max_w(72.0))
                .on_press(|s: &mut State| s.delete_detail_downloads())
        } else if dl_done > 0 {
            let pct = (frac * 100.0).floor().clamp(1.0, 99.0) as u32;
            let cap = format!("{pct}%");
            col()
                .key("d-dl")
                .role("button")
                .label(cap.as_str())
                .w(72.0)
                .gap(6.0)
                .items_center()
                .cursor(Cursor::Pointer)
                .child(
                    glass_circle_50(false)
                        .child(kit::progress_ring("d-dl-ring", 50.0, frac, false).absolute(0.0, 0.0))
                        .child(row().absolute(0.0, 0.0).w(50.0).h(50.0).center().child(icon(&icons::DOWNLOAD, 21.0).color(th::text()))),
                )
                .child(label(cap, cap_style, th::text2()).align(Align::Center).truncate().max_w(72.0))
                .on_press(|s: &mut State| s.download_detail())
        } else {
            let cap = match lang {
                Lang::Ru => "Скачать",
                Lang::En => "Download",
            };
            action_circle("d-dl", &icons::DOWNLOAD, th::text(), false, cap).on_press(|s: &mut State| s.download_detail())
        };
        actions = actions.child(dl_btn);
    }
    if !d.tracks.is_empty() {
        let own = d.page.as_ref().is_some_and(|p| s.queue_from(p));
        let playing = own && s.player.playing;
        let play_ic = if playing { &icons::PAUSE } else { &icons::PLAY };
        let play_cap = if playing { S::Pause.get(lang) } else { S::Play.get(lang) };
        actions = actions.child(action_circle("d-play", play_ic, th::text(), true, play_cap).on_press(|s: &mut State| {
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
            .child(action_circle("d-wave", &icons::SPARKLE, th::text(), false, wave_cap).on_press(move |s: &mut State| s.start_station(&Station::Album(aid.clone()), &title)));
    } else if !d.tracks.is_empty() {
        let shuf_cap = match lang {
            Lang::Ru => "Вперемешку",
            Lang::En => "Shuffle",
        };
        actions = actions.child(action_circle("d-shuffle", &icons::SHUFFLE, th::text(), false, shuf_cap).on_press(|s: &mut State| {
            let list = s.detail.tracks.clone();
            s.play_all(list, true);
        }));
    }

    let desc_el = if !d.playlist_description.trim().is_empty() {
        Some(
            label(d.playlist_description.trim().to_owned(), TextStyle::new(13.0, 440.0).family(th::SANS).lh(17.5), th::text2())
                .align(Align::Center)
                .wrap()
                .max_lines(2)
                .max_w(sub_max_w),
        )
    } else if let Some((uid, kind)) = s.open_own_playlist() {
        Some(
            el().key("d-m-desc-add")
                .role("button")
                .label(S::AddDescription.get(lang))
                .cursor(Cursor::Pointer)
                .on_press(move |s: &mut State, tx: &mut rune::Tx| {
                    s.ask_edit_playlist(uid, kind);
                    tx.focus_when_shown("desc-field", false);
                })
                .child(label(S::AddDescription.get(lang), TextStyle::new(13.0, 460.0).family(th::SANS).lh(17.5), th::text3()).align(Align::Center)),
        )
    } else {
        None
    };

    let content = col()
        .w_full()
        .pt(top_pad)
        .pb(10.0)
        .px(12.0)
        .items_center()
        .gap(16.0)
        .child(cover_el)
        .child(col().w_full().items_center().gap(4.0).child(label(d.title.clone(), title_style, th::text()).align(Align::Center).max_lines(2)).children(sub_el).children(desc_el))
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

pub(super) fn mobile_artist_bio_card(s: &State) -> Option<El> {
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
