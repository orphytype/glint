mod icons;
mod primitives;
mod sections;
mod tokens;

use rune::{Color, Cursor, Cx, El, ScrollSpec, TextEdit, Transition, col, el, row, text};
use rune_kit::SegmentedControl;

use crate::app::{Page, State};
use crate::fx::SurfaceGlass;
use crate::theme::{self as th, rgb, rgba};
use crate::ui::kit;

use self::icons as kb;
use self::primitives::{GlassTone, glass_layer, squircle_glass_btn};
use self::tokens::{ACCENTS, PaletteV2};

pub struct BoardState {
    pub dark_override: Option<bool>,
    pub accent_idx: usize,
    pub filter_idx: usize,
    pub frosted_filter_idx: usize,
    pub circle_active: usize,
    pub playing: bool,
    pub liked: bool,
    pub shuffle: bool,
    pub toast_visible: bool,
    pub clicks: u32,
    pub seg_tab: usize,
    pub seg_icon: usize,
    pub sw_lossless: bool,
    pub sw_gapless: bool,
    pub sw_discord: bool,
    pub chk_cache: bool,
    pub chk_explicit: bool,
    pub radio_quality: usize,
    pub volume: f32,
    pub selected_track: usize,
    pub popover_selected: usize,
    pub search_edit: TextEdit,
    pub playlist_edit: TextEdit,
    pub error_edit: TextEdit,
    pub focus_section: u8,
}

impl BoardState {
    pub fn new() -> Self {
        Self {
            dark_override: Some(true),
            accent_idx: 0,
            filter_idx: 0,
            frosted_filter_idx: 0,
            circle_active: 1,
            playing: true,
            liked: true,
            shuffle: false,
            toast_visible: true,
            clicks: 0,
            seg_tab: 1,
            seg_icon: 0,
            sw_lossless: true,
            sw_gapless: true,
            sw_discord: false,
            chk_cache: true,
            chk_explicit: false,
            radio_quality: 0,
            volume: 0.72,
            selected_track: 0,
            popover_selected: 1,
            search_edit: TextEdit::new(""),
            playlist_edit: TextEdit::new("Late Night Drive"),
            error_edit: TextEdit::new("invalid_token_401"),
            focus_section: 0,
        }
    }

    pub fn is_dark(&self, sys_light: bool) -> bool {
        self.dark_override.unwrap_or(!sys_light)
    }
}

pub fn view(s: &State, cx: &mut Cx<State>, w: f32, h: f32) -> El {
    let dark = s.design_board.is_dark(s.is_light());
    th::set_light(!dark);
    let accent_idx = s.design_board.accent_idx;
    let p = PaletteV2::resolve(dark, accent_idx);
    let k = tokens::kit(p);
    cx.foreground(p.text);
    cx.caption_color(p.text2);

    let ins = cx.chrome_insets();
    let wide = w >= 980.0;
    let pad = if w < 720.0 { 16.0 } else { 32.0 };
    let header_h = 56.0;

    let active_nav = match s.design_board.focus_section {
        2 => 1,
        1 => 2,
        _ => 0,
    };
    let nav_seg = SegmentedControl::new(&["Overview", "Controls", "Music"], Some(active_nav))
        .width(Some(288.0))
        .on_pick(|s: &mut State, i, _| {
            s.design_board.focus_section = match i {
                1 => 2,
                2 => 1,
                _ => 0,
            };
        })
        .build(&k)
        .continuous_corners();

    let theme_seg = SegmentedControl::new(&["Dark", "Light"], Some(usize::from(!dark)))
        .width(Some(144.0))
        .on_pick(|s: &mut State, i, _| {
            s.design_board.dark_override = Some(i == 0);
        })
        .build(&k)
        .continuous_corners();

    let accents_row = row().gap(5.0).center_y().children(ACCENTS.iter().enumerate().map(|(i, preset)| {
        let on = accent_idx == i;
        let sw = rgb(if dark { preset.dark_hex } else { preset.light_hex });
        row()
            .key(format!("db-acc-{i}"))
            .role("button")
            .label(preset.name)
            .help(preset.name)
            .size(20.0, 20.0)
            .radius(10.0)
            .center()
            .cursor(Cursor::Pointer)
            .border(if on { 1.5 } else { 0.0 }, if on { p.text } else { Color::TRANSPARENT })
            .on_press(move |s: &mut State| {
                s.design_board.accent_idx = i;
                s.settings.accent = match i {
                    0 => 1,
                    1 => 2,
                    2 => 4,
                    3 => 3,
                    _ => 5,
                };
            })
            .child(el().size(12.0, 12.0).radius(6.0).fill(sw).border(0.5, rgba(0xffffff, if dark { 0.16 } else { 0.0 })))
    }));

    let back_btn = (!s.headless).then(|| {
        squircle_glass_btn("db-back", "Back", Some(&kb::CIRCLE_ARROW_LEFT), 30.0, 9.0, GlassTone::Local, p).on_press(|s: &mut State| {
            if !s.step_back(false) {
                s.page = Page::Home;
            }
        })
    });

    let top_bar = el()
        .key("db-header")
        .pin(Some(0.0), Some(0.0), Some(0.0), None)
        .h(header_h)
        .child(glass_layer(SurfaceGlass::FrostedDock, 0.0, 0.0, false, dark))
        .child(el().absolute(0.0, header_h - 0.5).w_full().h(0.5).fill(p.border_subtle))
        .child(
            row()
                .w_full()
                .h_full()
                .pl(ins.leading + pad)
                .pr(ins.trailing + pad)
                .gap(14.0)
                .center_y()
                .child(
                    row()
                        .grow(1.0)
                        .flex_basis(0.0)
                        .min_w(0.0)
                        .gap(10.0)
                        .center_y()
                        .children(back_btn)
                        .child(text("Glint".to_owned()).font(rune::TextStyle::new(15.0, 680.0).family(th::SANS).tracking(-0.25).lh(18.0)).color(p.text))
                        .child(text("/".to_owned()).font(tokens::font_caption()).color(p.text3))
                        .child(text("Design System".to_owned()).font(rune::TextStyle::new(13.5, 480.0).family(th::SANS).lh(18.0)).color(p.text2)),
                )
                .children(wide.then_some(nav_seg))
                .child(
                    row()
                        .grow(1.0)
                        .flex_basis(0.0)
                        .min_w(0.0)
                        .justify_end()
                        .gap(12.0)
                        .center_y()
                        .child(accents_row)
                        .child(el().w(1.0).h(16.0).fill(p.border_subtle))
                        .child(theme_seg),
                ),
        );

    let mut content = col()
        .key(format!("db-tab-{}", s.design_board.focus_section))
        .w_full()
        .max_w(1180.0)
        .px(pad)
        .pt(header_h + 28.0)
        .pb(64.0)
        .gap(38.0)
        .transition(Transition::none())
        .motion(rune::Spring::NONE);
    match s.design_board.focus_section {
        1 => {
            content = content.child(sections::music_composition(s, &k, p, wide)).child(sections::tokens_and_feedback(&k, p, wide)).child(sections::liquid_specimen(s, p, wide));
        }
        2 => {
            content = content.child(sections::controls_section(s, &k, p, wide)).child(sections::buttons_section(s, &k, p, wide));
        }
        #[cfg(feature = "tooling")]
        3 => {
            content = content.child(crate::ui::mini::preview_showcase(s));
        }
        _ => {
            content = content
                .child(sections::liquid_specimen(s, p, wide))
                .child(sections::buttons_section(s, &k, p, wide))
                .child(sections::controls_section(s, &k, p, wide))
                .child(sections::tokens_and_feedback(&k, p, wide))
                .child(sections::music_composition(s, &k, p, wide));
        }
    }

    let scroll = col()
        .key("design-board-scroll")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .scroll(ScrollSpec { stick_bottom: false })
        .transition(Transition::none())
        .child(row().w_full().justify_center().child(content));

    let _ = h;
    el().key("app")
        .w_full()
        .h_full()
        .fill(p.canvas)
        .hover_motion_within(rune::Spring::new(0.14, 0.0), rune::Spring::new(0.22, 0.0))
        .child(scroll)
        .child(kit::snapshot().key("db-snap-header"))
        .child(top_bar)
}

pub fn accent_srgb(s: &State) -> [f32; 3] {
    tokens::accent_srgb_for(s.design_board.is_dark(s.is_light()), s.design_board.accent_idx)
}
