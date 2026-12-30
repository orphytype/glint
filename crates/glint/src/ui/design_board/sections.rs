use rune::{Align, Color, Cursor, El, Icon, TextStyle, col, el, icon, row, text};
use rune_kit::{
    Badge, BadgeVariant, ButtonVariant, Callout, Card, Checkbox, ControlSize, IconButtonVariant, Keybind, Kit, ListRow, Progress, RadioGroup, RadioItem, SegmentedControl, Slider,
    State as KitState, Switch, TextInput,
};

use super::icons as kb;
use super::primitives::{
    GlassTone, circle_glass_btn, filter_pill, glass_layer, kit_btn, kit_icon_btn, quiet_icon_btn, section_head, squircle_glass_btn, sub_label, surface_card, surface_well, tech_tag,
};
use super::tokens::{self as tok, PaletteV2};
use crate::app::State;
use crate::fx::SurfaceGlass;
use crate::theme::{rgb, rgba};
use crate::ui::kit;

fn two_col(wide: bool, left: El, right: El) -> El {
    if wide {
        row().w_full().gap(20.0).items_stretch().child(left.grow(1.0).flex_basis(0.0).min_w(0.0)).child(right.grow(1.0).flex_basis(0.0).min_w(0.0))
    } else {
        col().w_full().gap(16.0).child(left).child(right)
    }
}

/// Editorial mini-artwork tile with concentric corners and subtle inner glass lip.
fn art_tile(size: f32, radius: f32, a: Color, b: Color, glyph: &'static Icon) -> El {
    el().size(size, size)
        .radius(radius)
        .continuous_corners()
        .linear_gradient(2.35, [(0.0, a), (1.0, b)])
        .border(0.5, rgba(0xffffff, 0.16))
        .center()
        .child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(radius)
                .continuous_corners()
                .linear_gradient(std::f32::consts::PI, [(0.0, rgba(0xffffff, 0.18)), (0.45, Color::TRANSPARENT), (1.0, rgba(0x000000, 0.24))]),
        )
        .child(icon(glyph, (size * 0.44).round()).color(Color::WHITE.alpha(0.94)))
}

/// Cool editorial mesh backdrop (Midnight Indigo -> Deep Violet -> Slate Cyan) for testing real
/// backdrop blur and edge refraction without muddy brown bands.
fn studio_mesh(key: &str, radius: f32, accent: Color, dark: bool) -> El {
    el().key(key.to_owned())
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .radius(radius)
        .continuous_corners()
        .linear_gradient(
            2.30,
            if dark {
                [(0.0, rgb(0x131d3d)), (0.38, rgb(0x23163b)), (0.72, rgb(0x122938)), (1.0, rgb(0x0e1018))]
            } else {
                [(0.0, rgb(0xc8d7fb)), (0.40, rgb(0xe4d2f2)), (0.74, rgb(0xc2e5ec)), (1.0, rgb(0xdde2f4))]
            },
        )
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().linear_gradient(
            0.80,
            if dark {
                [(0.0, accent.alpha(0.38)), (0.48, rgb(0x7c3aed).alpha(0.22)), (0.82, rgb(0x0ea5e9).alpha(0.22)), (1.0, Color::TRANSPARENT)]
            } else {
                [(0.0, accent.alpha(0.26)), (0.48, rgb(0x8b5cf6).alpha(0.18)), (0.82, rgb(0x06b6d4).alpha(0.18)), (1.0, Color::TRANSPARENT)]
            },
        ))
        .child(el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().linear_gradient(
            1.57,
            if dark {
                [
                    (0.0, Color::TRANSPARENT),
                    (0.24, rgba(0xffffff, 0.10)),
                    (0.42, Color::TRANSPARENT),
                    (0.68, rgb(0x38bdf8).alpha(0.18)),
                    (0.86, Color::TRANSPARENT),
                    (1.0, Color::TRANSPARENT),
                ]
            } else {
                [
                    (0.0, Color::TRANSPARENT),
                    (0.24, rgba(0xffffff, 0.44)),
                    (0.44, Color::TRANSPARENT),
                    (0.68, rgb(0x38bdf8).alpha(0.18)),
                    (0.88, Color::TRANSPARENT),
                    (1.0, Color::TRANSPARENT),
                ]
            },
        ))
}

/// Section 1: Liquid Glass interactive controls (Local specular + Frosted backdrop) & Kubai Two-Tone icons.
pub fn liquid_specimen(s: &State, p: PaletteV2, wide: bool) -> El {
    let b = &s.design_board;
    let filters: [(&str, Option<Color>, Option<u32>); 5] = [
        ("All", None, None),
        ("Wave", Some(rgb(0xe5484d)), Some(12)),
        ("Liked", Some(rgb(0xf0a024)), Some(48)),
        ("Albums", Some(rgb(0x4b78ff)), Some(9)),
        ("Lossless", Some(rgb(0x2cc78f)), Some(6)),
    ];

    let local_stage_bg = if p.dark { rgb(0x050507) } else { rgb(0xe7e7ef) };
    let local_circles = row()
        .gap(10.0)
        .center_y()
        .child(circle_glass_btn("db-lc-set", &kb::SLIDERS, 40.0, GlassTone::Local, p, "Equalizer").on_press(|s: &mut State| {
            s.design_board.circle_active = 0;
        }))
        .child(circle_glass_btn("db-lc-plus", &kb::PLUS_GLYPH, 40.0, if b.circle_active == 1 { GlassTone::Active } else { GlassTone::Local }, p, "Create").on_press(
            |s: &mut State| {
                s.design_board.circle_active = if s.design_board.circle_active == 1 { 0 } else { 1 };
            },
        ))
        .child(
            circle_glass_btn(
                "db-lc-play",
                if b.playing { &kb::PAUSE_GLYPH } else { &kb::PLAY_GLYPH },
                40.0,
                if b.playing { GlassTone::Active } else { GlassTone::Local },
                p,
                "Play",
            )
            .on_press(|s: &mut State| {
                s.design_board.playing = !s.design_board.playing;
            }),
        )
        .child(
            circle_glass_btn("db-lc-heart", if b.liked { &kb::HEART_LIKED } else { &kb::HEART }, 40.0, if b.liked { GlassTone::Active } else { GlassTone::Local }, p, "Like")
                .on_press(|s: &mut State| {
                    s.design_board.liked = !s.design_board.liked;
                }),
        )
        .child(circle_glass_btn("db-lc-dl", &kb::DOWNLOAD, 40.0, GlassTone::Local, p, "Download").on_press(|s: &mut State| {
            s.design_board.toast_visible = true;
        }))
        .child(circle_glass_btn("db-lc-more", &kb::MORE_HORIZONTAL, 40.0, GlassTone::Local, p, "More").on_press(|s: &mut State| {
            s.design_board.popover_selected = (s.design_board.popover_selected + 1) % 4;
        }));

    let local_pills = row().gap(8.0).wrap().children(filters.iter().enumerate().map(|(i, &(name, dot, count))| {
        filter_pill(format!("db-lp-{i}"), name, dot, count, b.filter_idx == i, false, p).on_press(move |s: &mut State| {
            s.design_board.filter_idx = i;
        })
    }));

    let local_squircles = row()
        .gap(8.0)
        .wrap()
        .child(squircle_glass_btn("db-sq-play", "Play mix", Some(&kb::PLAY_GLYPH), 36.0, 11.0, GlassTone::Accent, p).on_press(|s: &mut State| {
            s.design_board.playing = !s.design_board.playing;
        }))
        .child(squircle_glass_btn("db-sq-wave", "My Wave", Some(&kb::SPARKLES), 36.0, 11.0, GlassTone::Local, p).on_press(|s: &mut State| {
            s.design_board.filter_idx = 1;
        }))
        .child(squircle_glass_btn("db-sq-dl", "Download", Some(&kb::DOWNLOAD), 36.0, 11.0, GlassTone::Local, p).on_press(|s: &mut State| {
            s.design_board.toast_visible = true;
        }))
        .child(squircle_glass_btn("db-sq-shuf", "Shuffle", Some(&kb::SHUFFLE), 36.0, 11.0, GlassTone::Local, p).on_press(|s: &mut State| {
            s.design_board.shuffle = !s.design_board.shuffle;
        }));

    let left_card = surface_card(
        "db-sec1-local",
        p,
        col().gap(14.0).child(text("On surface".to_owned()).font(tok::font_body_m()).color(p.text)).child(
            col()
                .w_full()
                .padding(18.0)
                .gap(18.0)
                .radius(13.0)
                .continuous_corners()
                .fill(local_stage_bg)
                .border(0.5, p.border_subtle)
                .child(col().gap(8.0).child(sub_label("Circular controls", p)).child(local_circles))
                .child(col().gap(8.0).child(sub_label("Filter pills", p)).child(local_pills))
                .child(col().gap(8.0).child(sub_label("Squircle actions", p)).child(local_squircles)),
        ),
    );

    let frost_label = |s: &str| text(s.to_owned()).font(tok::font_label()).color(if p.dark { rgba(0xffffff, 0.72) } else { rgba(0x14141c, 0.68) });

    let frosted_circles = row()
        .gap(10.0)
        .center_y()
        .child(circle_glass_btn("db-fc-eq", &kb::SLIDERS, 40.0, GlassTone::Frosted, p, "Equalizer"))
        .child(
            circle_glass_btn(
                "db-fc-play",
                if b.playing { &kb::PAUSE_GLYPH } else { &kb::PLAY_GLYPH },
                40.0,
                if b.playing { GlassTone::FrostedActive } else { GlassTone::Frosted },
                p,
                "Play",
            )
            .on_press(|s: &mut State| {
                s.design_board.playing = !s.design_board.playing;
            }),
        )
        .child(circle_glass_btn("db-fc-heart", &kb::HEART_LIKED, 40.0, GlassTone::FrostedActive, p, "Liked"))
        .child(circle_glass_btn("db-fc-share", &kb::SHARE, 40.0, GlassTone::Frosted, p, "Share"))
        .child(el().grow(1.0))
        .child(squircle_glass_btn("db-fc-action", "Open Wave", Some(&kb::SPARKLES), 36.0, 11.0, GlassTone::Frosted, p));

    let frosted_pills = row().gap(8.0).wrap().children(filters.iter().take(4).enumerate().map(|(i, &(name, dot, count))| {
        filter_pill(format!("db-fp-{i}"), name, dot, count, b.frosted_filter_idx == i, true, p).on_press(move |s: &mut State| {
            s.design_board.frosted_filter_idx = i;
        })
    }));

    let island_toast =
        row().key("db-frost-toast").h(44.0).w_full().radius(15.0).continuous_corners().child(glass_layer(SurfaceGlass::FrostedDock, 15.0, 0.10, false, p.dark)).child(
            row()
                .w_full()
                .h_full()
                .pl(12.0)
                .pr(8.0)
                .gap(10.0)
                .center_y()
                .child(icon(&kb::CIRCLE_CHECK, 18.0).color(p.success))
                .child(text("Added to listening queue".to_owned()).font(tok::font_body_m()).color(if p.dark { Color::WHITE } else { p.text }).grow(1.0))
                .child(
                    row()
                        .key("db-toast-undo")
                        .role("button")
                        .label("Undo")
                        .h(28.0)
                        .px(11.0)
                        .radius(7.5)
                        .continuous_corners()
                        .center()
                        .cursor(Cursor::Pointer)
                        .fill(if p.dark { rgba(0xffffff, 0.11) } else { rgba(0x111118, 0.08) })
                        .hover(if p.dark { rgba(0xffffff, 0.18) } else { rgba(0x111118, 0.13) })
                        .on_press(|s: &mut State| {
                            s.design_board.toast_visible = !s.design_board.toast_visible;
                        })
                        .child(text("Undo".to_owned()).font(tok::font_label()).color(if p.dark { Color::WHITE } else { p.text })),
                ),
        );

    let frosted_stage = el()
        .key("db-frost-stage")
        .w_full()
        .radius(13.0)
        .continuous_corners()
        .child(studio_mesh("db-frost-bg", 13.0, p.accent, p.dark))
        .child(kit::snapshot().key("db-snap-hero"))
        .child(
            col()
                .w_full()
                .padding(18.0)
                .gap(18.0)
                .child(col().gap(8.0).child(frost_label("Floating controls")).child(frosted_circles))
                .child(col().gap(8.0).child(frost_label("Frosted pills")).child(frosted_pills))
                .child(col().gap(8.0).child(frost_label("Toast banner")).child(island_toast)),
        );

    let right_card = surface_card("db-sec1-frosted", p, col().gap(14.0).child(text("Over artwork".to_owned()).font(tok::font_body_m()).color(p.text)).child(frosted_stage));

    let duo_samples: [(&str, &'static Icon); 14] = [
        ("play", &kb::PLAY),
        ("pause", &kb::PAUSE),
        ("skip-back", &kb::SKIP_BACK),
        ("skip-fwd", &kb::SKIP_FORWARD),
        ("shuffle", &kb::SHUFFLE),
        ("repeat", &kb::REPEAT),
        ("heart", &kb::HEART),
        ("volume", &kb::VOLUME),
        ("playlist", &kb::PLAYLIST),
        ("wave", &kb::AUDIO_WAVEFORM),
        ("sparkles", &kb::SPARKLES),
        ("sliders", &kb::SLIDERS),
        ("download", &kb::DOWNLOAD),
        ("search", &kb::SEARCH),
    ];
    let icon_row = if wide {
        row().w_full().gap(6.0).children(duo_samples.into_iter().map(|(name, ic)| {
            col()
                .grow(1.0)
                .flex_basis(0.0)
                .min_w(0.0)
                .py(10.0)
                .gap(6.0)
                .radius(10.0)
                .continuous_corners()
                .fill(p.well)
                .border(0.5, p.border_subtle)
                .items_center()
                .child(icon(ic, 19.0).color(p.text))
                .child(text(name.to_owned()).font(TextStyle::new(10.0, 480.0).family(tok::MONO).lh(13.0)).color(p.text3))
        }))
    } else {
        row().w_full().gap(6.0).wrap().children(duo_samples.into_iter().map(|(name, ic)| {
            col()
                .w(68.0)
                .py(10.0)
                .gap(6.0)
                .radius(10.0)
                .continuous_corners()
                .fill(p.well)
                .border(0.5, p.border_subtle)
                .items_center()
                .child(icon(ic, 19.0).color(p.text))
                .child(text(name.to_owned()).font(TextStyle::new(10.0, 480.0).family(tok::MONO).lh(13.0)).color(p.text3))
        }))
    };
    let icon_strip = surface_card(
        "db-sec1-icons",
        p,
        col()
            .gap(12.0)
            .child(
                row()
                    .w_full()
                    .center_y()
                    .child(text("Kubai Two-Tone Icons".to_owned()).font(tok::font_body_m()).color(p.text))
                    .child(el().grow(1.0))
                    .child(text("v0.39.0 · Static".to_owned()).font(tok::font_mono()).color(p.text3)),
            )
            .child(icon_row),
    );

    col()
        .w_full()
        .gap(16.0)
        .child(section_head("Liquid Glass", Some("Tactile interactive controls sit above matte architectural surfaces."), p))
        .child(two_col(wide, left_card, right_card))
        .child(icon_strip)
}

/// Section 2: Buttons & Icon Buttons built directly on `rune_kit::Button` / `IconButton`.
pub fn buttons_section(s: &State, k: &Kit, p: PaletteV2, wide: bool) -> El {
    let states = [("Default", KitState::Rest), ("Hover", KitState::Hover), ("Pressed", KitState::Pressed), ("Focus", KitState::Focus), ("Disabled", KitState::Disabled)];
    let variants = [
        ("Neutral", ButtonVariant::Neutral, Some(&kb::SPARKLES)),
        ("Contrast", ButtonVariant::Contrast, Some(&kb::PLAY_GLYPH)),
        ("Accent", ButtonVariant::Submit, Some(&kb::DOWNLOAD)),
        ("Outline", ButtonVariant::Outline, None),
        ("Ghost", ButtonVariant::Ghost, None),
        ("Danger", ButtonVariant::Danger, Some(&kb::TRASH)),
    ];

    let mut matrix = col().w_full().gap(10.0);
    matrix = matrix.child(
        row().w_full().gap(8.0).center_y().child(el().w(72.0)).children(states.iter().map(|(name, _)| text((*name).to_owned()).font(tok::font_mono()).color(p.text3).w(96.0))),
    );
    for (vi, (vname, variant, ic)) in variants.into_iter().enumerate() {
        let mut r = row().key(format!("db-m-row-{vi}")).w_full().gap(8.0).center_y().child(text(vname.to_owned()).font(tok::font_caption()).color(p.text2).w(72.0));
        for (si, (_, st)) in states.into_iter().enumerate() {
            r = r.child(
                row().key(format!("db-m-cell-{vi}-{si}")).w(96.0).center_y().child(kit_btn("Action", variant, ControlSize::Small, st, ic, k, p).key(format!("db-m-btn-{vi}-{si}"))),
            );
        }
        matrix = matrix.child(r);
    }

    let matrix_card = surface_card("db-sec2-matrix", p, col().gap(14.0).child(text("Variants & states".to_owned()).font(tok::font_body_m()).color(p.text)).child(matrix));

    let sizes_row = row()
        .w_full()
        .gap(8.0)
        .center_y()
        .wrap()
        .child(kit_btn("Small", ButtonVariant::Neutral, ControlSize::Small, KitState::Rest, Some(&kb::PLAY_GLYPH), k, p).key("db-sz-sm"))
        .child(kit_btn("Regular", ButtonVariant::Neutral, ControlSize::Regular, KitState::Rest, Some(&kb::PLAY_GLYPH), k, p).key("db-sz-reg"))
        .child(kit_btn("Large", ButtonVariant::Contrast, ControlSize::Large, KitState::Rest, Some(&kb::PLAY_GLYPH), k, p).key("db-sz-lg"))
        .child(kit_btn("Accent", ButtonVariant::Submit, ControlSize::Regular, KitState::Rest, Some(&kb::SPARKLES), k, p).key("db-sz-acc"));

    let icon_btns = row()
        .gap(10.0)
        .center_y()
        .wrap()
        .child(kit_icon_btn(&kb::PLAY_GLYPH, IconButtonVariant::Contrast, ControlSize::Large, KitState::Rest, "Play", k).key("db-ib-play"))
        .child(kit_icon_btn(&kb::HEART, IconButtonVariant::Neutral, ControlSize::Large, KitState::Rest, "Like", k).key("db-ib-like"))
        .child(kit_icon_btn(&kb::SHUFFLE, IconButtonVariant::Neutral, ControlSize::Regular, KitState::Rest, "Shuffle", k).key("db-ib-shuf"))
        .child(kit_icon_btn(&kb::DOWNLOAD, IconButtonVariant::Neutral, ControlSize::Regular, KitState::Rest, "Download", k).key("db-ib-dl"))
        .child(kit_icon_btn(&kb::PLAYLIST, IconButtonVariant::Ghost, ControlSize::Regular, KitState::Rest, "Queue", k).key("db-ib-q"))
        .child(kit_icon_btn(&kb::MORE_HORIZONTAL, IconButtonVariant::Ghost, ControlSize::Small, KitState::Rest, "More", k).key("db-ib-more"));

    let interactive_count = s.design_board.clicks;
    let live_row = row()
        .gap(10.0)
        .center_y()
        .wrap()
        .child(kit_btn("Increment", ButtonVariant::Neutral, ControlSize::Regular, KitState::Rest, Some(&kb::PLUS_GLYPH), k, p).key("db-live-inc").on_press(|s: &mut State| {
            s.design_board.clicks += 1;
        }))
        .child(
            kit_btn(
                if s.design_board.playing { "Pause" } else { "Play" },
                ButtonVariant::Contrast,
                ControlSize::Regular,
                KitState::Rest,
                Some(if s.design_board.playing { &kb::PAUSE_GLYPH } else { &kb::PLAY_GLYPH }),
                k,
                p,
            )
            .key("db-live-play")
            .on_press(|s: &mut State| {
                s.design_board.playing = !s.design_board.playing;
            }),
        )
        .child(text(format!("{interactive_count} clicks")).font(tok::font_mono()).color(p.text2));

    let right_card = surface_card(
        "db-sec2-sizes",
        p,
        col()
            .gap(18.0)
            .child(text("Scale & icon buttons".to_owned()).font(tok::font_body_m()).color(p.text))
            .child(col().gap(8.0).child(sub_label("Button scale", p)).child(sizes_row))
            .child(col().gap(8.0).child(sub_label("Circular icon buttons", p)).child(icon_btns))
            .child(col().gap(8.0).child(sub_label("Interactive check", p)).child(live_row)),
    );

    let body = if wide {
        row().w_full().gap(20.0).items_stretch().child(matrix_card.grow(1.35).flex_basis(0.0).min_w(0.0)).child(right_card.grow(0.95).flex_basis(0.0).min_w(0.0))
    } else {
        col().w_full().gap(16.0).child(matrix_card).child(right_card)
    };

    col().w_full().gap(14.0).child(section_head("Buttons", None, p)).child(body)
}

/// Section 3: Forms, Navigation, Toggles, Sliders & Keybinds (all `rune_kit`).
pub fn controls_section(s: &State, k: &Kit, p: PaletteV2, wide: bool) -> El {
    let b = &s.design_board;

    let search_input = TextInput::new(&b.search_edit)
        .placeholder("Search tracks, artists, albums")
        .leading_icon(&kb::SEARCH)
        .clear_button()
        .width(None)
        .on_edit(|s: &mut State| &mut s.design_board.search_edit)
        .on_action(|s: &mut State, _tx| {
            s.design_board.search_edit = rune::TextEdit::new("");
        })
        .build(k)
        .continuous_corners();

    let name_input =
        TextInput::new(&b.playlist_edit).placeholder("Playlist title").width(None).on_edit(|s: &mut State| &mut s.design_board.playlist_edit).build(k).continuous_corners();

    let invalid_input =
        TextInput::new(&b.error_edit).placeholder("OAuth token").invalid(true).width(None).on_edit(|s: &mut State| &mut s.design_board.error_edit).build(k).continuous_corners();

    let seg_tabs = SegmentedControl::new(&["Overview", "Tracks", "Albums", "Artists"], Some(b.seg_tab))
        .as_tabs()
        .width(None)
        .on_pick(|s: &mut State, idx, _| {
            s.design_board.seg_tab = idx;
        })
        .build(k)
        .continuous_corners();

    let seg_icons = SegmentedControl::icons_only(&[("Home", &kb::HOME), ("Explore", &kb::COMPASS), ("Search", &kb::SEARCH), ("Library", &kb::LIBRARY)], Some(b.seg_icon))
        .segment_size(38.0, 30.0)
        .icon_size(16.0)
        .on_pick(|s: &mut State, idx, _| {
            s.design_board.seg_icon = idx;
        })
        .build(k)
        .continuous_corners();

    let keybinds = row()
        .gap(14.0)
        .center_y()
        .wrap()
        .child(row().gap(6.0).center_y().child(Keybind::new(&["Space"]).build(k)).child(text("Play".to_owned()).font(tok::font_caption()).color(p.text2)))
        .child(row().gap(6.0).center_y().child(Keybind::new(&["Ctrl", "K"]).build(k)).child(text("Search".to_owned()).font(tok::font_caption()).color(p.text2)))
        .child(row().gap(6.0).center_y().child(Keybind::new(&["Alt", "L"]).build(k)).child(text("Lyrics".to_owned()).font(tok::font_caption()).color(p.text2)));

    let left_card = surface_card(
        "db-sec3-inputs",
        p,
        col()
            .gap(16.0)
            .child(text("Inputs & navigation".to_owned()).font(tok::font_body_m()).color(p.text))
            .child(col().gap(6.0).child(sub_label("Search", p)).child(search_input))
            .child(
                row().w_full().gap(12.0).child(col().grow(1.0).min_w(0.0).gap(6.0).child(sub_label("Playlist name", p)).child(name_input)).child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(6.0)
                        .child(sub_label("Session token", p))
                        .child(invalid_input)
                        .child(text("Token rejected. Sign in again.".to_owned()).font(TextStyle::new(11.5, 480.0).family(crate::theme::SANS).lh(15.0)).color(p.danger)),
                ),
            )
            .child(col().gap(8.0).child(sub_label("Segmented controls", p)).child(seg_tabs).child(row().pt(2.0).child(seg_icons)))
            .child(col().gap(8.0).child(sub_label("Shortcuts", p)).child(keybinds)),
    );

    let sw_row = |title: &str, desc: &str, on: bool, f: fn(&mut State)| -> El {
        row()
            .w_full()
            .center_y()
            .gap(12.0)
            .child(
                col()
                    .grow(1.0)
                    .min_w(0.0)
                    .gap(2.0)
                    .child(text(title.to_owned()).font(tok::font_body_m()).color(p.text))
                    .child(text(desc.to_owned()).font(tok::font_caption()).color(p.text2)),
            )
            .child(Switch::new(on).label(title).hide_label().control_size(ControlSize::Small).on_toggle(f).build(k))
    };

    let switches = col()
        .w_full()
        .gap(14.0)
        .child(sw_row("Lossless audio", "Stream FLAC when available instead of AAC", b.sw_lossless, |s| {
            s.design_board.sw_lossless = !s.design_board.sw_lossless;
        }))
        .child(sw_row("Gapless playback", "Pre-buffer the next track before the current one ends", b.sw_gapless, |s| {
            s.design_board.sw_gapless = !s.design_board.sw_gapless;
        }))
        .child(sw_row("Discord status", "Share the current track and cover on your profile", b.sw_discord, |s| {
            s.design_board.sw_discord = !s.design_board.sw_discord;
        }));

    let checkboxes = row()
        .w_full()
        .gap(18.0)
        .wrap()
        .child(Checkbox::new(b.chk_cache).label("Cache played tracks").on_toggle(|s: &mut State| s.design_board.chk_cache = !s.design_board.chk_cache).build(k))
        .child(Checkbox::new(b.chk_explicit).label("Hide explicit releases").on_toggle(|s: &mut State| s.design_board.chk_explicit = !s.design_board.chk_explicit).build(k));

    let radios = RadioGroup::new()
        .label("Download quality")
        .hide_label()
        .horizontal()
        .gap(16.0)
        .item(RadioItem::new("FLAC Lossless", b.radio_quality == 0).on_select(|s: &mut State| s.design_board.radio_quality = 0))
        .item(RadioItem::new("AAC 320", b.radio_quality == 1).on_select(|s: &mut State| s.design_board.radio_quality = 1))
        .item(RadioItem::new("AAC 192", b.radio_quality == 2).on_select(|s: &mut State| s.design_board.radio_quality = 2))
        .build(k);

    let vol_pct = (b.volume * 100.0).round() as u32;
    let sliders = col()
        .w_full()
        .gap(14.0)
        .child(
            col()
                .w_full()
                .gap(4.0)
                .child(
                    row().w_full().center_y().child(sub_label("Output volume", p)).child(el().grow(1.0)).child(text(format!("{vol_pct}%")).font(tok::font_mono()).color(p.text2)),
                )
                .child(
                    Slider::new("db-slider-vol", b.volume)
                        .range(0.0..=1.0)
                        .control_size(ControlSize::Small)
                        .fill()
                        .on_change(|s: &mut State, v, _| {
                            s.design_board.volume = v.clamp(0.0, 1.0);
                        })
                        .build(k),
                ),
        )
        .child(
            col()
                .w_full()
                .gap(6.0)
                .child(
                    row()
                        .w_full()
                        .center_y()
                        .child(sub_label("Downloading album", p))
                        .child(el().grow(1.0))
                        .child(text("8 of 12 tracks".to_owned()).font(tok::font_mono()).color(p.text2)),
                )
                .child(Progress::new(Some(0.68)).height(4.0).color(p.accent).track_color(p.well).build(k)),
        );

    let right_card = surface_card(
        "db-sec3-toggles",
        p,
        col()
            .gap(16.0)
            .child(text("Selection & range".to_owned()).font(tok::font_body_m()).color(p.text))
            .child(switches)
            .child(el().w_full().h(0.5).fill(p.border_subtle))
            .child(col().gap(10.0).child(checkboxes).child(radios))
            .child(el().w_full().h(0.5).fill(p.border_subtle))
            .child(sliders),
    );

    col().w_full().gap(14.0).child(section_head("Controls", None, p)).child(two_col(wide, left_card, right_card))
}

/// Section 4: Color surface hierarchy, badges, callouts, and OpenCode-style cards.
pub fn tokens_and_feedback(k: &Kit, p: PaletteV2, wide: bool) -> El {
    let steps: [(&str, &str, Color); 6] = if p.dark {
        [
            ("Canvas", "#08080A", p.canvas),
            ("Well", "#0B0B0E", p.well),
            ("Card", "#111114", p.card),
            ("Control", "#1B1B20", p.control),
            ("Hover", "#25252B", p.control_hover),
            ("Active", "#3A3A43", p.control_active),
        ]
    } else {
        [
            ("Canvas", "#F3F3F6", p.canvas),
            ("Well", "#E9E9EF", p.well),
            ("Card", "#FFFFFF", p.card),
            ("Control", "#F7F7FA", p.control),
            ("Hover", "#EDEDF3", p.control_hover),
            ("Solid", "#16161B", p.solid),
        ]
    };

    let ladder = row().w_full().gap(8.0).children(steps.into_iter().map(|(name, hex, col_val)| {
        col()
            .grow(1.0)
            .flex_basis(0.0)
            .min_w(0.0)
            .gap(6.0)
            .child(el().w_full().h(46.0).radius(10.0).continuous_corners().fill(col_val).border(0.5, p.border_strong))
            .child(text(name.to_owned()).font(tok::font_label()).color(p.text))
            .child(text(hex.to_owned()).font(tok::font_mono()).color(p.text3))
    }));

    let ink_row = row()
        .w_full()
        .gap(16.0)
        .wrap()
        .child(row().gap(7.0).center_y().child(el().size(9.0, 9.0).radius(4.5).fill(p.text)).child(text("Primary · 95%".to_owned()).font(tok::font_caption()).color(p.text)))
        .child(row().gap(7.0).center_y().child(el().size(9.0, 9.0).radius(4.5).fill(p.text2)).child(text("Secondary · 76%".to_owned()).font(tok::font_caption()).color(p.text2)))
        .child(row().gap(7.0).center_y().child(el().size(9.0, 9.0).radius(4.5).fill(p.text3)).child(text("Muted · 56%".to_owned()).font(tok::font_caption()).color(p.text3)))
        .child(row().gap(7.0).center_y().child(el().size(9.0, 9.0).radius(4.5).fill(p.accent)).child(text("Accent".to_owned()).font(tok::font_caption()).color(p.accent)));

    let badges = row()
        .gap(8.0)
        .wrap()
        .center_y()
        .child(tech_tag("FLAC 24-bit", p))
        .child(Badge::new("Lossless").variant(BadgeVariant::Success).build(k))
        .child(Badge::new("Offline").variant(BadgeVariant::Neutral).build(k))
        .child(Badge::new("Rate limited").variant(BadgeVariant::Warning).build(k))
        .child(Badge::new("Unavailable").variant(BadgeVariant::Danger).build(k))
        .child(Badge::new("E").variant(BadgeVariant::Subtle).build(k));

    let left_card = surface_card(
        "db-sec4-palette",
        p,
        col()
            .gap(16.0)
            .child(text("Surface elevation & tags".to_owned()).font(tok::font_body_m()).color(p.text))
            .child(ladder)
            .child(el().w_full().h(0.5).fill(p.border_subtle))
            .child(col().gap(8.0).child(sub_label("Ink hierarchy", p)).child(ink_row))
            .child(col().gap(8.0).child(sub_label("Tags & badges", p)).child(badges)),
    );

    let callout_info =
        Callout::info().icon(&kb::INFO).title("Ynison sync connected").description("Queue and playback position follow your active device.").build(k).continuous_corners();

    let callout_warn = Callout::warning()
        .icon(&kb::TRIANGLE_ALERT)
        .title("Audio cache at 1.8 GB of 2.0 GB")
        .description("Oldest cached tracks are cleared automatically once the limit is reached.")
        .build(k)
        .continuous_corners();

    let opencode_card = surface_well(
        "db-sec4-oc-card",
        12.0,
        p,
        Card::new()
            .accent(p.accent)
            .title("Update ready · v0.21.0", Some(&kb::SPARKLES))
            .description("Restart Glint to apply the new release and keep your current playback queue.")
            .build(k),
    );

    let right_card = surface_card(
        "db-sec4-feedback",
        p,
        col().gap(12.0).child(text("Banners & notices".to_owned()).font(tok::font_body_m()).color(p.text)).child(callout_info).child(callout_warn).child(opencode_card),
    );

    col().w_full().gap(14.0).child(section_head("Palette & Feedback", None, p)).child(two_col(wide, left_card, right_card))
}

/// Section 5: Music composition — Track List, Frosted Context Menu, and Floating Frosted Player Dock.
pub fn music_composition(s: &State, k: &Kit, p: PaletteV2, wide: bool) -> El {
    let b = &s.design_board;
    let tracks: [(&str, &str, &str, Color, Color, bool); 4] = [
        ("Midnight Telemetry", "Kitsune Radio", "3:42", rgb(0x3654a3), rgb(0x182140), true),
        ("Glass Harbour", "Mireille & North", "4:18", rgb(0x9e3f60), rgb(0x361626), false),
        ("Static Over Water", "Solstice Tape", "3:11", rgb(0x1f7a64), rgb(0x102d2c), true),
        ("Quiet Frequency", "Dusk Ensemble", "5:04", rgb(0x966322), rgb(0x301f10), false),
    ];

    let mut list_col = col().w_full().gap(4.0);
    for (i, (title, artist, dur, col_a, col_b, lossless)) in tracks.into_iter().enumerate() {
        let active = b.selected_track == i;
        let liked_row = active && b.liked;
        let thumb = art_tile(38.0, 9.0, col_a, col_b, if active && b.playing { &kb::AUDIO_WAVEFORM } else { &kb::MUSIC_2 });
        let mut lr =
            ListRow::new(title).key(format!("db-tr-{i}")).description(artist).leading(thumb).selected(active).control_size(ControlSize::Large).on_press(move |s: &mut State| {
                s.design_board.selected_track = i;
            });
        if lossless {
            lr = lr.trailing_accessory(tech_tag("FLAC", p));
        }
        lr = lr.trailing_accessory(text(dur.to_owned()).font(tok::font_mono()).color(p.text3).w(36.0).align(Align::End)).trailing(
            quiet_icon_btn(format!("db-tr-like-{i}"), if liked_row { &kb::HEART_LIKED } else { &kb::HEART }, 30.0, 15.5, if liked_row { p.danger } else { p.text3 }, p, "Like")
                .on_press(|s: &mut State| s.design_board.liked = !s.design_board.liked),
        );
        list_col = list_col.child(lr.build(k).continuous_corners());
    }

    let track_card = surface_card(
        "db-sec5-tracks",
        p,
        col()
            .gap(12.0)
            .child(row().w_full().center_y().child(text("Up next".to_owned()).font(tok::font_body_m()).color(p.text)).child(el().grow(1.0)).child(tech_tag("4 TRACKS", p)))
            .child(list_col),
    );

    // Concentric Frosted Context Popover: outer r = 16 pt, padding = 6 pt -> row r = 10 pt.
    let menu_items: [(&'static Icon, &str, bool); 5] = [
        (&kb::PLAYLIST, "Play next", false),
        (&kb::CIRCLE_PLUS, "Add to playlist", false),
        (&kb::USER_ROUND, "Go to artist", false),
        (&kb::DOWNLOAD, "Download FLAC", false),
        (&kb::BAN, "Not for me", true),
    ];

    let mut menu_rows = col().w_full().padding(6.0).gap(2.0);
    for (i, (ic, label, danger)) in menu_items.into_iter().enumerate() {
        if i == 4 {
            menu_rows = menu_rows.child(row().w_full().px(10.0).py(4.0).child(el().w_full().h(0.5).fill(p.border_subtle)));
        }
        let sel = b.popover_selected == i;
        let fg = if danger { p.danger } else { p.text };
        let ic_col = if danger {
            p.danger
        } else if sel {
            p.text
        } else {
            p.text2
        };
        let hover_bg = if p.dark { rgba(0xffffff, 0.075) } else { rgba(0x111118, 0.055) };
        let sel_bg = if p.dark { rgba(0xffffff, 0.105) } else { rgba(0x111118, 0.075) };
        menu_rows = menu_rows.child(
            row()
                .key(format!("db-pop-{i}"))
                .role("menuitem")
                .label(label)
                .w_full()
                .h(36.0)
                .pl(10.0)
                .pr(12.0)
                .gap(10.0)
                .radius(10.0)
                .continuous_corners()
                .center_y()
                .cursor(Cursor::Pointer)
                .fill(if sel { sel_bg } else { Color::TRANSPARENT })
                .hover(hover_bg)
                .on_press(move |s: &mut State| s.design_board.popover_selected = i)
                .child(icon(ic, 16.0).color(ic_col))
                .child(text(label.to_owned()).font(TextStyle::new(13.5, 480.0).family(crate::theme::SANS).lh(17.0)).color(fg)),
        );
    }

    let popover_stage = el()
        .key("db-pop-stage")
        .w_full()
        .h(254.0)
        .radius(13.0)
        .continuous_corners()
        .child(studio_mesh("db-pop-bg", 13.0, p.accent, p.dark))
        .child(kit::snapshot().key("db-snap-pop"))
        .child(
            row().w_full().h_full().center().child(
                el().key("db-popover-card")
                    .w(236.0)
                    .radius(16.0)
                    .continuous_corners()
                    .shadow(14.0, 34.0, rgba(0x000000, if p.dark { 0.48 } else { 0.14 }))
                    .child(glass_layer(SurfaceGlass::FrostedCard, 16.0, 0.0, false, p.dark))
                    .child(menu_rows),
            ),
        );

    let popover_card = surface_card("db-sec5-pop", p, col().gap(12.0).child(text("Track menu".to_owned()).font(tok::font_body_m()).color(p.text)).child(popover_stage));

    let top_row = if wide {
        row().w_full().gap(20.0).items_stretch().child(track_card.grow(1.35).flex_basis(0.0).min_w(0.0)).child(popover_card.grow(0.95).flex_basis(0.0).min_w(0.0))
    } else {
        col().w_full().gap(16.0).child(track_card).child(popover_card)
    };

    // Floating Frosted Player Dock:
    // - Height: 72 pt, outer r = 24 pt continuous squircle
    // - Uniform 12 pt top/bottom/left inset -> 48 × 48 pt cover with exact concentric r = 12 pt
    // - Center stack: 34 pt Play circle + 6 pt gap + 14 pt seek row = 54 pt -> 9 pt top & bottom air
    // - Bare two-tone SKIP_BACK_GLYPH / SKIP_FORWARD_GLYPH so circular Play/Pause stands alone
    // - Gestalt right grouping: FLAC tag (14 pt) Volume (12 pt) Divider (10 pt) Lyrics/Queue (16 pt right edge)
    let (cur_title, cur_artist, cur_dur, cur_a, cur_b, _) = tracks[b.selected_track.min(tracks.len() - 1)];
    let dock_cover = art_tile(48.0, 12.0, cur_a, cur_b, &kb::DISC).shadow(4.0, 12.0, rgba(0x000000, if p.dark { 0.34 } else { 0.12 }));

    let dock_left = row()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .gap(12.0)
        .center_y()
        .child(dock_cover)
        .child(
            col()
                .shrink()
                .min_w(0.0)
                .gap(2.0)
                .child(text(cur_title.to_owned()).font(TextStyle::new(13.5, 600.0).family(crate::theme::SANS).lh(17.5)).color(p.text).truncate())
                .child(text(cur_artist.to_owned()).font(TextStyle::new(12.0, 460.0).family(crate::theme::SANS).lh(15.5)).color(p.text2).truncate()),
        )
        .child(
            quiet_icon_btn("db-dock-like", if b.liked { &kb::HEART_LIKED } else { &kb::HEART }, 30.0, 16.0, if b.liked { p.danger } else { p.text3 }, p, "Like")
                .on_press(|s: &mut State| s.design_board.liked = !s.design_board.liked),
        );

    let dock_play = row()
        .key("db-dock-play")
        .role("button")
        .label("Play or pause")
        .size(34.0, 34.0)
        .radius(17.0)
        .center()
        .cursor(Cursor::Pointer)
        .fill(p.solid)
        .hover(p.solid.alpha(0.88))
        .shadow(2.0, 8.0, rgba(0x000000, if p.dark { 0.28 } else { 0.10 }))
        .on_press(|s: &mut State| s.design_board.playing = !s.design_board.playing)
        .child(icon(if b.playing { &kb::PAUSE_GLYPH } else { &kb::PLAY_GLYPH }, 14.5).color(p.on_solid));

    let track_bg = if p.dark { rgba(0xffffff, 0.14) } else { rgba(0x111118, 0.11) };
    let track_fg = if p.dark { rgba(0xffffff, 0.90) } else { p.solid };

    let seek_row = row()
        .w_full()
        .h(14.0)
        .gap(8.0)
        .center_y()
        .child(text("1:24".to_owned()).font(TextStyle::new(10.5, 500.0).family(tok::MONO).lh(13.0).features("'tnum' 1")).color(p.text3).w(30.0).align(Align::End))
        .child(
            el().grow(1.0)
                .h(10.0)
                .center_y()
                .child(el().w_full().h(3.5).radius(1.75).fill(track_bg).child(el().w(112.0).h(3.5).radius(1.75).fill(track_fg)))
                .child(el().absolute(108.5, 1.5).size(7.0, 7.0).radius(3.5).fill(track_fg).shadow(0.0, 3.0, rgba(0x000000, if p.dark { 0.45 } else { 0.20 }))),
        )
        .child(text(cur_dur.to_owned()).font(TextStyle::new(10.5, 500.0).family(tok::MONO).lh(13.0).features("'tnum' 1")).color(p.text3).w(30.0).align(Align::Start));

    let dock_center = col()
        .w(376.0)
        .gap(6.0)
        .items_center()
        .child(
            row()
                .h(34.0)
                .gap(14.0)
                .center_y()
                .child(
                    quiet_icon_btn("db-dock-shuf", &kb::SHUFFLE, 28.0, 15.0, if b.shuffle { p.text } else { p.text3 }, p, "Shuffle")
                        .on_press(|s: &mut State| s.design_board.shuffle = !s.design_board.shuffle),
                )
                .child(quiet_icon_btn("db-dock-prev", &kb::SKIP_BACK_GLYPH, 30.0, 16.0, p.text2, p, "Previous"))
                .child(dock_play)
                .child(quiet_icon_btn("db-dock-next", &kb::SKIP_FORWARD_GLYPH, 30.0, 16.0, p.text2, p, "Next"))
                .child(quiet_icon_btn("db-dock-rep", &kb::REPEAT, 28.0, 15.0, p.text3, p, "Repeat")),
        )
        .child(seek_row);

    let vol_fill_w = (68.0 * b.volume.clamp(0.0, 1.0)).max(6.0);
    let vol_bar = row()
        .key("db-dock-vol-pill")
        .role("slider")
        .label("Volume")
        .w(68.0)
        .h(18.0)
        .center_y()
        .cursor(Cursor::Pointer)
        .on_press(|s: &mut State| {
            s.design_board.volume = if s.design_board.volume > 0.5 { 0.35 } else { 0.78 };
        })
        .child(el().w_full().h(4.0).radius(2.0).fill(track_bg).child(el().w(vol_fill_w).h(4.0).radius(2.0).fill(track_fg)));

    let dock_right = row()
        .grow(1.0)
        .flex_basis(0.0)
        .min_w(0.0)
        .justify_end()
        .center_y()
        .child(tech_tag("FLAC", p))
        .child(el().w(14.0))
        .child(row().gap(7.0).center_y().child(icon(&kb::VOLUME, 15.5).color(p.text2)).child(vol_bar))
        .child(el().w(12.0))
        .child(el().w(1.0).h(16.0).fill(p.border_subtle))
        .child(el().w(8.0))
        .child(row().gap(2.0).center_y().child(quiet_icon_btn("db-dock-lyrics", &kb::AUDIO_LINES, 30.0, 15.5, p.text2, p, "Lyrics")).child(quiet_icon_btn(
            "db-dock-queue",
            &kb::PLAYLIST,
            30.0,
            15.5,
            p.text2,
            p,
            "Queue",
        )));

    let dock_pill = el()
        .key("db-dock-bar")
        .w_full()
        .max_w(940.0)
        .h(72.0)
        .radius(24.0)
        .continuous_corners()
        .shadow(16.0, 42.0, rgba(0x000000, if p.dark { 0.52 } else { 0.16 }))
        .child(glass_layer(SurfaceGlass::FrostedDock, 24.0, 0.08, false, p.dark))
        .child(row().w_full().h_full().pl(12.0).pr(16.0).gap(20.0).center_y().child(dock_left).child(dock_center).child(dock_right));

    let dock_showcase = el()
        .key("db-dock-showcase")
        .w_full()
        .h(152.0)
        .radius(18.0)
        .continuous_corners()
        .child(studio_mesh("db-dock-bg", 18.0, cur_a, p.dark))
        .child(kit::snapshot().key("db-snap-dock"))
        .child(row().w_full().h_full().px(24.0).center().child(dock_pill));

    col().w_full().gap(16.0).child(section_head("Music Player", Some("Floating glass navigation and playback controls over content."), p)).child(top_row).child(dock_showcase)
}
