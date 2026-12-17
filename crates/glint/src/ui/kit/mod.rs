//! Shared UI primitives: layout constants, hover suppression, compositor slots, controls, media,
//! track rows, and marquee scrolling.

mod controls;
mod marquee;
mod media;
mod rows;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::fx::Slot as _;
use rune::{Align, Color, El, ScrollSpec, TextStyle, Transition, Tx, col, el, icon, row, text};

use super::shapes::{self, Ill};
use crate::app::{Load, State};
use crate::fx::{self, Glass};
use crate::i18n::S;
use crate::theme::{self as th, Pal};

pub use controls::{
    BTN_H, FIELD_R, MENU_ROW, bar_play_btn, bone_fill, btn_h, btn_modal_cancel, btn_modal_danger, btn_modal_primary, btn_select, btn_small, btn_small_disabled, button_bone, button_width,
    ctl_radius, field_icon_btn, field_surface, ibtn, ibtn_gop, menu_row, menu_row_h, menu_row_trailing, more_link, np_play_btn, np_play_btn_quiet, quiet_btn, quiet_off, quiet_toggle, search_clear,
    search_field, skip_btn, sort_button, sort_button_sm, swap_glyph, tab_body, tab_pill_w, tab_pill_with_w, tab_strip, tab_track, text_bone,
};
pub use marquee::{marquee, marquee_hover, marquee_on};
pub use media::{
    artist_line_width, artists_row_in_width, cover, cover_border, cover_placeholder, cover_rect_lg, cover_sm, cover_tile, picture_url, playing_cover, playing_cover_lg, roll,
    plus_avatar_ring, progress_ring, source_glyph, track_title, wave_banner_h, wave_banner_mobile, wave_card_alpha, wave_glyph, wheel_art,
};
pub use rows::{ListSrc, ROW_COVER, ROW_COVER_R, ROW_H, ROW_PAD, ROW_TIME_INSET, bleed, explicit_badge, fade_text, np_like_button, queue_row, row_h, track_bones, track_fields, track_list_header, track_row, track_row_lazy};

pub const TITLE_H: f32 = 52.0;
#[cfg_attr(target_os = "android", allow(dead_code))]
pub const CAPTION_H: f32 = TITLE_H;
pub const STAGE_R: f32 = 18.0;
pub const RAIL_W: f32 = 60.0;
pub const CHROME: f32 = 36.0;
pub const CHROME_INSET: f32 = (TITLE_H - CHROME) * 0.5;
pub const BAR_H: f32 = 72.0;
pub const BAR_GAP: f32 = 14.0;
pub const DOCK_ZONE: f32 = BAR_H + BAR_GAP + 48.0;
pub const PAGE_PAD: f32 = 36.0;
pub const PAGE_MAX: f32 = 1180.0;

/// Width below which the shell switches from the desktop side rail to the mobile bottom bar.
pub const MOBILE_BREAKPOINT: f32 = 720.0;
/// Width below which tablets and compact windows tighten paddings and card columns.
pub const TABLET_BREAKPOINT: f32 = 1040.0;
pub const MOBILE_TOP_H: f32 = 56.0;
pub const MOBILE_NAV_H: f32 = 60.0;
pub const MOBILE_BAR_H: f32 = 66.0;
pub const MOBILE_PAD: f32 = 16.0;
pub const TABLET_PAD: f32 = 24.0;

static BAR_ON: AtomicBool = AtomicBool::new(false);
static UNDER: AtomicBool = AtomicBool::new(false);
static MOBILE: AtomicBool = AtomicBool::new(false);
static TABLET: AtomicBool = AtomicBool::new(false);

struct LayoutEnv {
    safe_area: [f32; 4],
    keyboard_inset: f32,
    chrome_insets: [f32; 2],
    menu_w: f32,
}

static ENV: Mutex<LayoutEnv> = Mutex::new(LayoutEnv {
    safe_area: [0.0; 4],
    keyboard_inset: 0.0,
    chrome_insets: [0.0; 2],
    menu_w: 0.0,
});

/// Resets the adaptive menu width accumulator before building a dropdown/popover's entries.
pub fn begin_menu_measure() {
    if let Ok(mut e) = ENV.lock() {
        e.menu_w = 0.0;
    }
}

/// Records the minimum card width needed to display a menu row without truncating its label.
pub fn note_menu_w(w: f32) {
    if let Ok(mut e) = ENV.lock()
        && w > e.menu_w
    {
        e.menu_w = w;
    }
}

/// Returns the widest recorded menu row width since `begin_menu_measure()`.
pub fn finish_menu_measure() -> f32 {
    ENV.lock().map_or(0.0, |e| e.menu_w)
}

pub fn set_layout_env(mobile: bool, tablet: bool, safe_area: [f32; 4], keyboard_inset: f32, chrome_insets: [f32; 2]) {
    MOBILE.store(mobile, Ordering::Relaxed);
    TABLET.store(tablet, Ordering::Relaxed);
    if let Ok(mut e) = ENV.lock() {
        e.safe_area = safe_area;
        e.keyboard_inset = keyboard_inset.max(0.0);
        e.chrome_insets = chrome_insets;
    }
}

pub fn is_mobile() -> bool {
    MOBILE.load(Ordering::Relaxed)
}

pub fn is_tablet() -> bool {
    TABLET.load(Ordering::Relaxed)
}

pub fn chrome_leading() -> f32 {
    ENV.lock().map_or(0.0, |e| e.chrome_insets[0])
}

pub fn chrome_trailing() -> f32 {
    ENV.lock().map_or(0.0, |e| e.chrome_insets[1])
}

pub fn safe_area() -> [f32; 4] {
    ENV.lock().map_or([0.0; 4], |e| e.safe_area)
}

pub fn safe_top() -> f32 {
    safe_area()[0]
}

pub fn safe_bottom() -> f32 {
    safe_area()[2]
}

pub fn keyboard_inset() -> f32 {
    ENV.lock().map_or(0.0, |e| e.keyboard_inset)
}

pub fn rail_w() -> f32 {
    if is_mobile() { 0.0 } else { RAIL_W }
}

pub fn page_pad() -> f32 {
    if is_mobile() {
        MOBILE_PAD
    } else if is_tablet() {
        TABLET_PAD
    } else {
        PAGE_PAD
    }
}

pub fn top_room() -> f32 {
    if is_mobile() { safe_top() + MOBILE_TOP_H + 2.0 } else { TITLE_H + 16.0 }
}

pub fn set_ripples(_now: f64, _ripples: &[crate::app::ClickRipple]) {}

pub fn set_bar_on(on: bool) {
    BAR_ON.store(on, Ordering::Relaxed);
}

pub fn foot_room() -> f32 {
    let bar = BAR_ON.load(Ordering::Relaxed);
    if is_mobile() {
        let base = safe_bottom().max(keyboard_inset()) + MOBILE_NAV_H;
        if bar { base + MOBILE_BAR_H + 22.0 } else { base + 18.0 }
    } else if bar {
        DOCK_ZONE
    } else {
        56.0
    }
}

pub fn set_under(on: bool) {
    UNDER.store(on, Ordering::Relaxed);
}

pub fn under() -> bool {
    UNDER.load(Ordering::Relaxed)
}

/// Runs `f` with `under` temporarily set to `on` (used by virtualized row builders).
pub fn built_under<T>(on: bool, f: impl FnOnce() -> T) -> T {
    let was = under();
    set_under(on);
    let out = f();
    set_under(was);
    out
}

/// Hover helpers that suppress visual hover styling while the pointer is over a floating bar or menu.
pub trait Hover {
    fn hov(self, c: Color) -> Self;
    fn hov_group(self) -> Self;
    fn gop(self, rest: f32, hovered: f32) -> Self;
    fn gcol(self, c: Color) -> Self;
}

impl Hover for El {
    fn hov(self, c: Color) -> El {
        if is_mobile() {
            self
        } else {
            self.hover(if under() { c.alpha(0.001) } else { c })
        }
    }

    fn hov_group(self) -> El {
        if is_mobile() { self } else { self.hover_group() }
    }

    fn gop(self, rest: f32, hovered: f32) -> El {
        self.group_opacity(rest, if under() || is_mobile() { rest } else { hovered })
    }

    fn gcol(self, c: Color) -> El {
        if under() || is_mobile() { self } else { self.group_color(c) }
    }
}

/// Replaces button press scaling with a boundless soft blurred glow expanding from the click point,
/// mounted directly inside the button so it tracks position, clip, opacity, and unmount cleanly.
pub trait GlowPress {
    fn glow_press(self, radius: f32) -> Self;
    fn glow_press_solid(self, radius: f32) -> Self;
}

impl GlowPress for El {
    fn glow_press(self, _radius: f32) -> El {
        self
    }

    fn glow_press_solid(self, _radius: f32) -> El {
        self
    }
}

/// Frosted smoked-glass tooltip look with a pointer droplet on the edge facing the hovered element.
pub fn help_look(dark: bool) -> rune::HelpLook {
    rune::HelpLook::system(dark)
        .fill(if dark { th::rgba(0x111216, 0.94) } else { th::rgba(0xfafafc, 0.96) })
        .ink(if dark { th::rgb(0xffffff) } else { th::rgb(0x161618) })
        .ring(1.0, if dark { th::rgba(0xffffff, 0.16) } else { th::rgba(0x000000, 0.11) })
        .radius(12.0)
        .padding(11.0, 6.0)
        .font(TextStyle::new(12.0, 520.0).family(th::SANS).lh(16.0))
        .gap(6.0)
        .arrow(5.5)
        .fade(0.14, 0.10, 0.94)
        .shadows([rune::Shadow::core_animation(0.0, 8.0, 12.0, th::rgba(0x000000, if dark { 0.50 } else { 0.14 }))])
}

pub fn label(s: impl Into<String>, style: TextStyle, color: Color) -> El {
    let s: String = s.into();
    text(s).font(style).color(color)
}

/// Cached single-line text width measurement to avoid repeated shaping during commits.
pub fn measure_w(s: &str, style: TextStyle) -> f32 {
    use std::collections::HashMap;
    use std::hash::{Hash, Hasher};

    static CACHE: OnceLock<Mutex<HashMap<u64, f32>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let mut h = std::collections::hash_map::DefaultHasher::new();
    s.hash(&mut h);
    style.family.hash(&mut h);
    style.size.to_bits().hash(&mut h);
    style.weight.to_bits().hash(&mut h);
    style.tracking.to_bits().hash(&mut h);
    style.line_height.to_bits().hash(&mut h);
    let key = h.finish();
    if let Some(w) = cache.lock().ok().and_then(|c| c.get(&key).copied()) {
        return w;
    }
    let w = text::measure(s, &[], style, None).0;
    if let Ok(mut c) = cache.lock() {
        if c.len() > 512 {
            c.clear();
        }
        c.insert(key, w);
    }
    w
}

/// Animates a loading spinner by rotating it.
pub fn spin(e: El) -> El {
    e.looping(rune::LoopSpec::rotation(0.9))
}

/// A downward chevron that flips upward when `open`.
pub fn chevron(size: f32, open: bool, color: Color) -> El {
    icon(&super::icons::CHEVRON_DOWN, size).color(color).rotate(if open { std::f32::consts::PI } else { 0.0 })
}

/// Small sentence-case label for section headings, metadata kinds, and badges.
pub fn caps(s: impl Into<String>, color: Color) -> El {
    let s: String = s.into();
    let mut c = s.chars();
    let s = match c.next() {
        Some(f) => f.to_uppercase().chain(c.flat_map(char::to_lowercase)).collect(),
        None => s,
    };
    text(s).font(th::LABEL).color(color)
}

// ---- compositor slots --------------------------------------------------------------------------------

pub fn snapshot() -> El {
    fx::snap_slot(el().key("snapshot").absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()))
}

pub fn glass(kind: Glass, radius: f32) -> El {
    glass_alpha(kind, radius, 1.0)
}

pub fn glass_alpha(kind: Glass, radius: f32, alpha: f32) -> El {
    let alpha = alpha.clamp(0.0, 1.0);
    let pane = el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().transition(Transition::none());
    if fx::glass_enabled() {
        return pane.effect(fx::glass(kind)).fx_data([1.0 - alpha, 0.0, 0.0, 0.0]);
    }
    let (fill, edge) = match kind {
        Glass::Dock | Glass::Card => (th::sheet_fill(alpha), th::sheet_border(alpha)),
        Glass::Chip => (th::chip_fill(alpha), th::chip_border(alpha)),
        Glass::Menu => (th::menu_fill(alpha), th::menu_border(alpha)),
    };
    pane.fill(fill).border(1.0, edge)
}

/// Frosted continuous-corner backdrop glass for menus, popovers, and floating capsules.
pub fn frost(radius: f32, skin: f32) -> [El; 2] {
    let skin = skin.clamp(0.0, 1.0);
    let blur_layer = if fx::glass_enabled() {
        glass_alpha(Glass::Menu, radius, skin)
    } else {
        el().absolute(0.0, 0.0)
            .w_full()
            .h_full()
            .radius(radius)
            .continuous_corners()
            .fill(th::menu_fill(skin))
            .transition(Transition::none())
    };
    let rim_layer = el()
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .radius(radius)
        .continuous_corners()
        .border(1.0, th::menu_border(skin))
        .transition(Transition::none());
    [blur_layer, rim_layer]
}

pub fn veil_bottom(h: f32) -> El {
    let mobile = is_mobile();
    let blur = if mobile { 44.0 } else { 20.0 };
    let tint = if mobile { 0.62 } else { 0.34 };
    let bg = th::bg();
    let scrim = el()
        .key("veil-bottom-scrim")
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .linear_gradient(
            std::f32::consts::PI,
            if mobile {
                [(0.0, bg.alpha(0.0)), (0.36, bg.alpha(0.20)), (0.72, bg.alpha(0.62)), (1.0, bg.alpha(0.90))]
            } else {
                [(0.0, bg.alpha(0.0)), (0.45, bg.alpha(0.16)), (0.78, bg.alpha(0.46)), (1.0, bg.alpha(0.74))]
            },
        )
        .transition(Transition::none());
    fx::veil_slot(el().key("veil-bottom").pin(Some(rail_w()), None, Some(0.0), Some(0.0)).h(h).transition(Transition::none()), [0.0, h, blur, tint]).child(scrim)
}

// ---- page furniture & dialogs ------------------------------------------------------------------------

pub fn empty(p: &Pal, art: Ill, msg: &str) -> El {
    col().w_full().py(40.0).gap(16.0).items_center().child(shapes::ill(art, 140.0, p.accent, 0.08)).child(label(msg.to_owned(), th::BODY, th::text2()).align(Align::Center))
}

pub fn dialog(key: &str, w: f32, title: &str, body: Vec<El>, buttons: Vec<El>, dismiss: fn(&mut State)) -> El {
    dialog_head(key, w, title, None, body, buttons, dismiss)
}

pub fn dialog_head(key: &str, w: f32, title: &str, badge: Option<El>, body: Vec<El>, buttons: Vec<El>, dismiss: fn(&mut State)) -> El {
    let light = th::light();
    let mobile = is_mobile();
    let has_body = !body.is_empty();
    let width = if mobile {
        if has_body { (w - 44.0).clamp(284.0, 336.0) } else { (w - 56.0).clamp(272.0, 320.0) }
    } else if has_body {
        328.0_f32.min(w - 32.0)
    } else {
        304.0_f32.min(w - 32.0)
    };
    let title_style = TextStyle::new(if mobile { 17.5 } else { 17.0 }, 620.0).family(th::SANS).tracking(-0.25).lh(22.5);
    let head = match badge {
        Some(b) => col()
            .w_full()
            .px(6.0)
            .gap(6.0)
            .items_center()
            .child(label(title.to_owned(), title_style, th::text()).wrap().w_full().align(Align::Center))
            .child(b),
        None => row()
            .w_full()
            .px(6.0)
            .justify_center()
            .child(label(title.to_owned(), title_style, th::text()).wrap().w_full().align(Align::Center)),
    };
    let card_r = 28.0;
    let card_tr = Transition::asymmetric(
        Transition::opacity().combined(Transition::scale(0.96)).combined(Transition::offset(0.0, 8.0)),
        Transition::opacity().combined(Transition::scale(0.97)).combined(Transition::offset(0.0, 4.0)),
    )
    .springs(th::RISE);
    let kb = if mobile { keyboard_inset() } else { 0.0 };
    let card = crate::ui::ds::sheet_surface(
        col()
            .key(format!("{key}-card"))
            .role("dialog")
            .label(title.to_owned())
            .w(width)
            .px(18.0)
            .pt(24.0)
            .pb(18.0)
            .gap(16.0)
            .offset(0.0, -(kb * 0.45)),
        card_r,
        1.0,
    )
    .shadow(0.0, 28.0, th::rgba(0x000000, if light { 0.16 } else { 0.56 }))
    .transition(card_tr)
    .modal(true, dismiss)
    .on_press(|_s: &mut State| {})
    .child(head.focusable(true).tab_index(-1).autofocus())
    .children(body)
    .child(col().w_full().pt(4.0).gap(8.0).children(buttons));
    let scrim_tr = Transition::opacity().springs(th::RISE);
    el().key(key.to_owned())
        .absolute(0.0, 0.0)
        .w_full()
        .h_full()
        .transition(Transition::none())
        .child(
            el().key(format!("{key}-scrim"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .fill(th::scrim(1.0))
                .transition(scrim_tr),
        )
        .child(
            el().key(format!("{key}-center"))
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .center()
                .transition(Transition::none())
                .on_press(dismiss)
                .child(card),
        )
}

pub fn heading(key: impl Into<String>, title: &str, more: Option<El>) -> El {
    let key: String = key.into();
    let style = if is_mobile() {
        TextStyle::new(17.5, 660.0).family(th::SANS).tracking(-0.2).lh(22.0)
    } else {
        th::SECTION
    };
    let mut r = row().key(key).w_full().h(if is_mobile() { 32.0 } else { 36.0 }).items_center().gap(10.0).child(label(title.to_owned(), style, th::text()).truncate().min_w(0.0)).child(el().grow(1.0));
    if let Some(m) = more {
        r = r.child(m);
    }
    r
}

pub fn list_heading(key: impl Into<String>, title: &str, more: Option<El>) -> El {
    heading(key, title, more)
}

pub fn scroll_page(key: impl Into<String>, body: El) -> El {
    page_shell(key, body.transition(Transition::none()), top_room(), false)
}

pub fn scroll_page_live(key: impl Into<String>, body: El) -> El {
    page_shell(key, body.transition(Transition::none()), top_room(), false)
}

#[allow(dead_code)]
pub fn scroll_page_clamped(key: impl Into<String>, body: El) -> El {
    page_shell(key, body.transition(Transition::none()), top_room(), true)
}

pub fn scroll_page_bleed_top(key: impl Into<String>, body: El) -> El {
    page_shell(key, body.transition(Transition::none()), 0.0, true)
}

fn page_shell(key: impl Into<String>, body: El, top_pad: f32, clamp_overscroll: bool) -> El {
    let key: String = key.into();
    let watch_key = key.clone();
    crate::app::set_page_key(&key);
    let mobile = is_mobile();
    let mut sc = col()
        .key(key)
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .scroll(ScrollSpec { stick_bottom: false });
    if clamp_overscroll {
        sc = sc.overscroll_behavior_y(rune::OverscrollBehavior::None);
    }
    sc
        .on_wheel(move |s: &mut State, _e: rune::WheelEvent, _tx: &mut Tx| {
            // RUNE scrolls this container itself. A wheel takes priority over a pending restore.
            s.scroll_restore = None;
            false
        })
        .on_scroll_offset(move |p: rune::ScrollPos| crate::app::report_scroll(&watch_key, p))
        .transition(Transition::none())
        .child(
            row()
                .w_full()
                .justify_center()
                .transition(Transition::none())
                .child(body.w_full().max_w(PAGE_MAX).px(page_pad()).pt(top_pad).pb(foot_room()).gap(if mobile { 24.0 } else { 32.0 })),
        )
}

const SCROLLBAR_HIT_W: f32 = 14.0;
const SCROLLBAR_THUMB_W: f32 = 5.0;
const SCROLLBAR_RIGHT: f32 = 3.0;

/// Slim interactive vertical scrollbar bound to a scroll container's `on_scroll_offset` key.
/// Moves its thumb via `Live<[f32; 4]>` so scrolling never triggers a view rebuild.
fn scrollbar(scroll_key: &str, vp_h: f32, top_pad: f32, bottom_pad: f32) -> El {
    let track_h = (vp_h - top_pad - bottom_pad).max(40.0);
    let thumb_x = SCROLLBAR_HIT_W - SCROLLBAR_THUMB_W - SCROLLBAR_RIGHT;
    let live = crate::app::scroll_thumb(scroll_key, vp_h, track_h, thumb_x, SCROLLBAR_THUMB_W);
    let drag_key = scroll_key.to_owned();
    let thumb =
        el().key(format!("sb-thumb-{scroll_key}")).radius(SCROLLBAR_THUMB_W * 0.5).fill(th::veil(0.24)).gcol(th::veil(0.46)).live_rect(&live).transition(Transition::none());
    el().key(format!("sb-{scroll_key}"))
        .pin(None, Some(top_pad), Some(0.0), Some(bottom_pad))
        .w(SCROLLBAR_HIT_W)
        .hov_group()
        .transition(Transition::none())
        .on_drag(move |s: &mut State, d: &mut rune::Drag, tx: &mut Tx| {
            let Some([offset, max]) = crate::app::page_scroll(&drag_key) else { return };
            if max <= 2.0 || d.cancelled() {
                return;
            }
            let th = (d.h * (vp_h / (vp_h + max))).clamp(28.0, d.h);
            let span = (d.h - th).max(1.0);
            match d.phase {
                rune::Phase::Down => {
                    let thumb_y = (offset / max).clamp(0.0, 1.0) * span;
                    if d.y >= thumb_y - 4.0 && d.y <= thumb_y + th + 4.0 {
                        d.data = d.y - thumb_y;
                        s.scroll_restore = None;
                    } else {
                        d.data = -1.0;
                    }
                }
                rune::Phase::Move => {
                    if d.data < 0.0 {
                        return;
                    }
                    s.scroll_restore = None;
                    let frac = ((d.y - d.data) / span).clamp(0.0, 1.0);
                    tx.scroll_to_instant(&drag_key, 0.0, frac * max);
                }
                rune::Phase::Up => {}
            }
        })
        .child(thumb)
}

/// Interactive scrollbar for the active main page, mounted above the edge blur veils.
pub fn page_scrollbar(h: f32) -> El {
    let key = crate::app::page_key();
    if key.is_empty() {
        return el().key("page-sb-none");
    }
    scrollbar(&key, (h - TITLE_H).max(120.0), TITLE_H + 10.0, 12.0)
}

pub fn wheel_to_page(e: El) -> El {
    e.on_wheel(|_s: &mut State, ev: rune::WheelEvent, tx: &mut Tx| {
        if ev.precise || ev.mods.ctrl || ev.mods.cmd || ev.mods.shift || ev.dy == 0.0 || ev.dx.abs() > ev.dy.abs() {
            return false;
        }
        let key = crate::app::page_key();
        if key.is_empty() {
            return false;
        }
        tx.forward_wheel_to(key);
        true
    })
}

pub fn rise(e: El, _i: usize) -> El {
    e
}

/// Scale/offset enter transition without opacity fade so modals and pills avoid offscreen layers.
pub fn pop_in(scale: f32, dy: f32, springs: rune::SpringPair) -> Transition {
    Transition {
        insertion: rune_motion::Effect { scale, offset: rune_motion::Vec2::new(0.0, dy), ..rune_motion::Effect::IDENTITY },
        removal: rune_motion::Effect::IDENTITY,
        pop_layout: true,
        springs,
    }
}

pub fn list_state<T>(l: &Load<T>, s: &State) -> Option<El> {
    match l {
        Load::Failed(_) => {
            let lang = s.lang;
            let mobile = is_mobile();
            let offline = !s.network.online;
            let dl_count = s.downloaded_tracks.len();
            let show_dl = dl_count > 0 && !(s.page == crate::app::Page::Library && s.library.tab == crate::app::LibTab::Downloads);
            let k = crate::ui::ds::kit(s);

            let status_txt = if offline {
                match lang {
                    crate::i18n::Lang::Ru => "Офлайн",
                    crate::i18n::Lang::En => "Offline",
                }
            } else {
                match lang {
                    crate::i18n::Lang::Ru => "Ошибка соединения",
                    crate::i18n::Lang::En => "Connection error",
                }
            };
            let title = if offline {
                match lang {
                    crate::i18n::Lang::Ru => "Нет подключения к сети",
                    crate::i18n::Lang::En => "You're offline",
                }
            } else {
                match lang {
                    crate::i18n::Lang::Ru => "Не удалось загрузить страницу",
                    crate::i18n::Lang::En => "Couldn't load this page",
                }
            };
            let subtitle = if offline && show_dl {
                match lang {
                    crate::i18n::Lang::Ru => "Проверьте сеть или откройте скачанные треки.",
                    crate::i18n::Lang::En => "Check your connection or open your downloaded tracks.",
                }
            } else if offline {
                match lang {
                    crate::i18n::Lang::Ru => "Проверьте подключение к интернету и попробуйте снова.",
                    crate::i18n::Lang::En => "Check your internet connection and try again.",
                }
            } else {
                match lang {
                    crate::i18n::Lang::Ru => "Сервер не ответил вовремя. Попробуйте обновить страницу.",
                    crate::i18n::Lang::En => "The server didn't respond in time. Try refreshing the page.",
                }
            };
            let dl_btn_txt = match lang {
                crate::i18n::Lang::Ru => format!("Скачанные · {dl_count}"),
                crate::i18n::Lang::En => format!("Downloads · {dl_count}"),
            };

            let status = row()
                .h(30.0)
                .px(12.0)
                .gap(7.0)
                .radius(15.0)
                .items_center()
                .fill(th::glass_fill())
                .border(1.0, th::glass_border())
                .child(shapes::ill_unplugged_inline(20.0, th::rgb(0xff6b5e)))
                .child(label(status_txt, TextStyle::new(12.5, 560.0).family(th::SANS).lh(16.0), th::text2()));

            let btn_sz = if mobile { rune_kit::ControlSize::ExtraLarge } else { rune_kit::ControlSize::Large };
            let retry_btn = rune_kit::Button::new(S::Retry.get(lang))
                .variant(rune_kit::ButtonVariant::Contrast)
                .control_size(btn_sz)
                .on_press(|s: &mut State| s.retry_current_page())
                .build(&k)
                .key("retry");

            let dl_btn = show_dl.then(|| {
                rune_kit::Button::new(dl_btn_txt)
                    .variant(rune_kit::ButtonVariant::Neutral)
                    .icon(&super::icons::DOWNLOAD)
                    .control_size(btn_sz)
                    .on_press(|s: &mut State| s.open_downloads_manager())
                    .build(&k)
                    .key("go-offline-dl")
            });

            let actions = if mobile {
                col().w_full().max_w(300.0).pt(8.0).gap(10.0).child(retry_btn.w_full()).children(dl_btn.map(El::w_full))
            } else {
                row().pt(8.0).gap(10.0).items_center().justify_center().child(retry_btn).children(dl_btn)
            };

            let title_style = TextStyle::new(if mobile { 21.0 } else { 22.0 }, 720.0).family(th::SANS).tracking(-0.35).lh(28.0);
            let sub_style = TextStyle::new(14.0, 440.0).family(th::SANS).lh(20.5);

            Some(
                row()
                    .w_full()
                    .pt(if mobile { 84.0 } else { 128.0 })
                    .pb(64.0)
                    .px(if mobile { 20.0 } else { 32.0 })
                    .justify_center()
                    .child(
                        col()
                            .w_full()
                            .max_w(420.0)
                            .gap(12.0)
                            .items_center()
                            .child(status)
                            .child(label(title, title_style, th::text()).wrap().w_full().align(Align::Center))
                            .child(label(subtitle, sub_style, th::text2()).wrap().w_full().max_w(340.0).align(Align::Center))
                            .child(actions),
                    ),
            )
        }
        Load::Idle | Load::Loading | Load::Ready(_) => None,
    }
}
