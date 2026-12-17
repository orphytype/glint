//! Covers, rolling titles, My Wave cards/buttons/glyph, and artist link lines.

use std::sync::OnceLock;

use crate::fx::Slot as _;
use rune::{Color, Cursor, El, SurfaceFit, TextStyle, Transition, Tx, col, el, icon, row};
use ym_api::{Artist, Track};

use super::marquee::marquee;
use super::{GlowPress as _, Hover as _, label, under};
use crate::app::{Page, Popover, Source, State, Station, WaveChoice};
use crate::fx;
use crate::i18n::S;
use crate::theme::{self as th, veil};
use crate::ui::{blobs, icons};

pub fn cover_border() -> Color {
    if th::light() { th::rgba(0x000000, 0.085) } else { th::rgba(0xffffff, 0.11) }
}

// An opaque cover hides the entire placeholder. Skip that extra rounded fill on mobile.
fn cover_base(base: El, ready: bool) -> El {
    if cfg!(target_os = "android") && ready { base } else { base.fill(veil(0.06)) }
}

fn cover_px(s: &State, template: Option<&str>, px: u32, pt: f32, radius: f32) -> El {
    let base = el().w(pt).h(pt).radius(radius).continuous_corners().transition(Transition::none());
    let edge = el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().border(1.0, cover_border());
    match State::cover_key_px(template, px) {
        Some(key) => cover_base(base, cfg!(target_os = "android") && s.art.ready(&key)).child(picture(s, &key, "img", [radius; 4])).child(edge),
        None => base.fill(veil(0.06)).center().child(icon(&icons::NOTE, pt * 0.42).color(th::text3())).child(edge),
    }
}

/// Cover art loaded at 200x200 for cards, grids, and detail page headers.
pub fn cover(s: &State, template: Option<&str>, pt: f32, radius: f32) -> El {
    cover_px(s, template, crate::art::COVER_CARD, pt, radius)
}

/// Rectangular 600x600 hero cover cropped cleanly with `SurfaceFit::Fill` (for mobile artist headers).
pub fn cover_rect_lg(s: &State, template: Option<&str>, w: f32, h: f32) -> El {
    let base = el().w(w).h(h).transition(Transition::none());
    let Some(key_lg) = State::cover_key_px(template, crate::art::COVER_LG) else {
        return base;
    };
    let lg_ready = s.art.ready(&key_lg);
    if !lg_ready {
        let _ = s.art.pixels(&key_lg);
        s.art.watch(&key_lg);
    }
    let pic = if lg_ready {
        picture(s, &key_lg, "hero-lg", [0.0; 4])
    } else if let Some(card) = State::cover_key(template) {
        picture(s, &card, "hero-sm", [0.0; 4])
    } else {
        picture(s, &key_lg, "hero-lg", [0.0; 4])
    };
    base.child(pic)
}

/// Cover art placeholder box (same visual geometry as `cover` without requesting a download/decode).
pub fn cover_placeholder(pt: f32, radius: f32) -> El {
    let base = el().w(pt).h(pt).radius(radius).continuous_corners().fill(veil(0.06)).transition(Transition::none());
    let edge = el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().border(1.0, cover_border());
    base.center().child(icon(&icons::NOTE, pt * 0.42).color(th::text3())).child(edge)
}

/// Cover art loaded at 100x100 for track lists, queues, small avatars, and pins.
pub fn cover_sm(s: &State, template: Option<&str>, pt: f32, radius: f32) -> El {
    cover_px(s, template, crate::art::COVER_SM, pt, radius)
}

/// Frameless image loaded at 200x200 with transparent background and no border, used for Yandex
/// Music's wheel artwork (transparent vibe PNGs, circular artist photos, and release covers).
pub fn wheel_art(s: &State, template: Option<&str>, pt: f32, radius: f32) -> El {
    let base = el().w(pt).h(pt).radius(radius).continuous_corners().transition(Transition::none());
    match State::cover_key_px(template, crate::art::COVER_CARD) {
        Some(key) => base.child(picture(s, &key, "wheel", [radius; 4])),
        None => base,
    }
}

/// Borderless cover tile for collages framed by one outer border.
pub fn cover_tile(s: &State, template: Option<&str>, pt: f32, corners: [f32; 4]) -> El {
    let base = el().w(pt).h(pt).corners(corners).continuous_corners().transition(Transition::none());
    match State::cover_key(template) {
        Some(key) => cover_base(base, cfg!(target_os = "android") && s.art.ready(&key)).child(picture(s, &key, "img", corners)),
        None => base.fill(veil(0.06)).center().child(icon(&icons::NOTE, pt * 0.42).color(th::text3())),
    }
}

fn picture(s: &State, key: &str, name: &str, corners: [f32; 4]) -> El {
    let px = s.art.pixels(key);
    el().key(format!("{name}-{key}")).absolute(0.0, 0.0).w_full().h_full().corners(corners).continuous_corners().pixels_fit(&px, SurfaceFit::Fill).transition(Transition::none())
}

pub fn picture_url(s: &State, url: &str, radius: f32) -> El {
    picture(s, url, "pic", [radius; 4])
}

/// Playing track cover at 100x100 for the mini-player dock (`pt <= 64`) or 200x200 on Home.
/// Renders immediately with `Transition::none()` when ready so opening/closing Now Playing never
/// fades the cover in from opacity 0 (no grey blink); falls back to the previous cover while decoding.
pub fn playing_cover(s: &State, t: &Track, pt: f32, radius: f32, track_key: &str) -> El {
    let base = el().w(pt).h(pt).radius(radius).continuous_corners().transition(Transition::none());
    let edge = el().absolute(0.0, 0.0).w_full().h_full().radius(radius).continuous_corners().border(1.0, cover_border());
    let px = if pt <= 64.0 { crate::art::COVER_SM } else { crate::art::COVER_CARD };
    let Some(key) = State::cover_key_px(t.cover_template(), px) else {
        return base.fill(veil(0.06)).center().child(icon(&icons::NOTE, pt * 0.42).color(th::text3())).child(edge);
    };
    let ready = s.art.ready(&key);
    let base = cover_base(base, ready);
    let pic = if ready {
        picture(s, &key, "play", [radius; 4])
    } else {
        let _ = s.art.pixels(&key);
        match s.palette_key.as_deref().filter(|h| s.art.ready(h)) {
            Some(hold) => picture(s, hold, "play-hold", [radius; 4]),
            None => picture(s, &key, "play", [radius; 4]),
        }
    };
    base.child(pic)
        .child(edge)
        .child(el().key(track_key.to_owned()).absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fx(fx::COVER_MARK))
}

/// Playing track hero cover loaded at 600x600 ONLY when Now Playing is open and settled. Uses
/// `SurfaceFit::Fill` (aspect-preserving cover crop in RUNE) so shorter card
/// heights on compact windows crop cleanly without stretching the artwork.
#[expect(clippy::too_many_arguments, reason = "explicit cover dimensions, corner radii, and transition flags")]
pub fn playing_cover_lg(s: &State, t: &Track, w: f32, h: f32, corners: [f32; 4], track_key: &str, settled: bool, edged: bool) -> El {
    // Put the placeholder fill as a child (not on `base`) so `clip_fade` on the cover fades both
    // the artwork and placeholder smoothly to zero alpha with no faint horizontal edge at the seam.
    let base = el().w(w).h(h).corners(corners).continuous_corners().transition(Transition::none());
    let under = el().absolute(0.0, 0.0).w_full().h_full().corners(corners).continuous_corners().fill(veil(0.06)).transition(Transition::none());
    let edge = edged.then(|| el().absolute(0.0, 0.0).w_full().h_full().corners(corners).continuous_corners().border(1.0, cover_border()));
    let Some(key_lg) = State::cover_key_px(t.cover_template(), crate::art::COVER_LG) else {
        return base.child(under).center().child(icon(&icons::NOTE, w.min(h) * 0.42).color(th::text3())).children(edge);
    };
    let lg_ready = s.art.ready(&key_lg);
    if !lg_ready && s.np_open && settled {
        // Schedule the 600px decode only after Now Playing settles so opening never hitches.
        let _ = s.art.pixels(&key_lg);
        s.art.watch(&key_lg);
    }
    let pic = if lg_ready {
        picture(s, &key_lg, "np-lg", corners)
    } else if let Some(card) = State::cover_key(t.cover_template()) {
        if s.art.ready(&card) {
            picture(s, &card, "np-card", corners)
        } else {
            let _ = s.art.pixels(&card);
            match s.palette_key.as_deref().filter(|h| s.art.ready(h)) {
                Some(hold) => picture(s, hold, "np-hold", corners),
                None => picture(s, &card, "np-card", corners),
            }
        }
    } else {
        return base.child(under).center().child(icon(&icons::NOTE, w.min(h) * 0.42).color(th::text3())).children(edge);
    };
    let base = if cfg!(target_os = "android") && lg_ready { base } else { base.child(under) };
    base.child(pic)
        .children(edge)
        .child(el().key(track_key.to_owned()).absolute(0.0, 0.0).w_full().h_full().transition(Transition::none()).fx(fx::COVER_MARK))
}

pub fn roll(name: &str, id: &str, line: El) -> El {
    let enter = Transition::opacity().combined(Transition::offset(0.0, 6.0));
    let exit = Transition::opacity().combined(Transition::offset(0.0, -6.0));
    el().key(format!("{name}-{id}")).w_full().min_w(0.0).animated_changes().transition(Transition::asymmetric(enter, exit).springs(th::ROLL)).child(line)
}

pub fn track_title(s: &State, t: &Track, key: &'static str, style: TextStyle, width: f32) -> El {
    let name = t.full_title();
    let hover = s.title_hover.filter(|(k, _)| *k == key && !under()).map(|(_, since)| since);
    let album = t.albums.first().map(|a| a.id.clone());
    let name_w = rune::text::measure(&name, &[], style, None).0.ceil();
    let long = name_w > width + 0.5;
    let hover = if long { None } else { hover };
    let base = if hover.is_some() { th::text().alpha(0.62) } else { th::text() };
    let line = if long {
        let n2 = name.clone();
        marquee(format!("{key}-mq"), width, name_w, true, s.settings.reduce_motion, move || label(n2.clone(), style, base))
    } else {
        label(name.clone(), style, base).truncate().max_w(width)
    };
    let mut r = el().key(key).max_w(width).min_w(0.0).child(line);
    let Some(id) = album else { return r };
    r = r
        .role("link")
        .label(name.as_str())
        .cursor(Cursor::Pointer)
        .on_hover_change(move |s: &mut State, on: bool, _tx: &mut Tx| {
            if on {
                if s.title_hover.is_none_or(|(k, _)| k != key) {
                    s.title_hover = Some((key, s.now));
                }
            } else if s.title_hover.is_some_and(|(k, _)| k == key) {
                s.title_hover = None;
            }
        })
        .on_press(move |s: &mut State| {
            s.title_hover = None;
            s.go(Page::Album(id.clone()));
        });
    if let Some(since) = hover.filter(|_| !s.settings.reduce_motion) {
        let band = 64.0;
        let speed = 300.0;
        let travel = width + 2.0 * band + speed * 0.7;
        let p = f64::from(travel / speed);
        let delay = {
            let d = (-(s.now - since) / p).rem_euclid(1.0) * p;
            if d > p - 1e-6 { 0.0 } else { d }
        };
        let spec = |a: f32, b: f32| rune::LoopSpec { delay, ..rune::LoopSpec::slide(p, [a, 0.0], [b, 0.0]).easing(rune::Easing::LINEAR) };
        let (x0, x1) = (-band, travel - band);
        let lit_color = if th::light() { th::rgba(0x000000, 1.0) } else { th::rgba(0xffffff, 1.0) };
        let lit = el().absolute(0.0, 0.0).w(band).h_full().looping(spec(-x0 / band, -x1 / band)).child(label(name, style, lit_color).truncate().w(width).absolute(0.0, 0.0));
        let sheen = el().key(format!("{key}-ray")).absolute(0.0, 0.0).w(band).h_full().clip_fade(band * 0.5, 0.0, band * 0.5, 0.0).looping(spec(x0 / band, x1 / band)).child(lit);
        r = r.child(sheen);
    }
    r
}

/// Compact semantic icon for source badges in Now Playing and on Home.
pub fn source_glyph(from: &crate::app::PlayingFrom, color: Color, size: f32) -> El {
    if from.wave {
        return wave_glyph(size + 2.0, color);
    }
    let ic = if matches!(from.name, crate::app::FromName::Word(S::ListeningHistory)) {
        &icons::CLOCK
    } else {
        match from.kind {
            S::Album | S::Single | S::Compilation => &icons::DISC,
            S::Artist => &icons::USER,
            S::Liked => &icons::HEART_FILL,
            S::Search => &icons::SEARCH,
            _ => &icons::QUEUE,
        }
    };
    icon(ic, size).color(color)
}

/// My Wave glyph at `side` points, reusing cached unit curve points.
pub fn wave_glyph(side: f32, color: Color) -> El {
    static WAVE_CURVE: OnceLock<Vec<[f32; 2]>> = OnceLock::new();
    let unit = WAVE_CURVE.get_or_init(|| {
        use std::f32::consts::{PI, TAU};
        let mut a = Vec::with_capacity(58);
        let (s0, s1, s2) = ([0.08f32, 0.80f32], [0.30f32, 0.80f32], [0.30f32, 0.46f32]);
        for i in 0..=12 {
            let t = i as f32 / 12.0;
            let u = 1.0 - t;
            a.push([u * u * s0[0] + 2.0 * u * t * s1[0] + t * t * s2[0], u * u * s0[1] + 2.0 * u * t * s1[1] + t * t * s2[1]]);
        }
        let (cx, cy) = (0.57f32, 0.46f32);
        for i in 1..=44 {
            let u = i as f32 / 44.0;
            let ang = PI + TAU * 1.12 * u;
            let r = 0.27 * (1.0 - 0.72 * u);
            a.push([cx + r * ang.cos(), cy + r * ang.sin()]);
        }
        a
    });
    let a: Vec<[f32; 2]> = unit.iter().map(|&[x, y]| [x * side, y * side]).collect();
    let water = vec![[0.50 * side, 0.84 * side], [0.92 * side, 0.84 * side]];
    let w = (side * 0.085).max(1.6);
    rune::canvas(rune::Shape::new().stroke_with(a, false, w, rune::LineCap::Round, color).stroke_with(water, false, w, rune::LineCap::Round, color).view_box(side, side))
        .w(side)
        .h(side)
        .transition(Transition::none())
}

/// Standalone squircle wave button matching `btn_soft_icon` height and corner radius.
#[allow(dead_code)]
pub fn seg_wave(s: &State, key: &str, caption: &str, name: &str, station: Station) -> El {
    let h = super::btn_h();
    let r = super::ctl_radius(h);
    let playing = matches!(&s.player.source, Source::Wave { preset, .. } if station.is(preset)) && s.current().is_some();
    let on = playing && s.player.playing;
    let seed = (key.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b))) % 997) as f32 + 0.37;
    let hovered = !under() && s.wave_hover.as_deref() == Some(key);
    let owner = key.to_owned();
    let wave_name = name.to_owned();
    let tip = if on { format!("{caption} · {}", S::Pause.get(s.lang)) } else { format!("{caption}: {name}") };
    row()
        .key(key.to_owned())
        .role("button")
        .label(caption)
        .help(tip)
        .checked(playing)
        .w(h)
        .h(h)
        .radius(r)
        .center()
        .cursor(Cursor::Pointer)
        .glow_press(r)
        .transition(Transition::none())
        .on_hover_change(move |s: &mut State, over: bool, _tx: &mut Tx| {
            if over {
                s.wave_hover = Some(owner.clone());
            } else if s.wave_hover.as_deref() == Some(owner.as_str()) {
                s.wave_hover = None;
            }
        })
        .on_press(move |s: &mut State| {
            if playing {
                s.toggle_pause();
            } else {
                s.start_station(&station, &wave_name);
            }
        })
        .child(blobs::ribbon(format!("{key}-ribbon"), seed, s.palette.wave, hovered, playing, r))
        .child(if on { icon(&icons::PAUSE, 14.0).color(th::rgba(0xffffff, 0.96)) } else { wave_glyph(17.5, th::rgba(0xffffff, 0.96)) })
        .child(
            el().absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .radius(r)
                .border(1.0, if playing { th::rgba(0xffffff, 0.56) } else { th::rgba(0xffffff, 0.18) }),
        )
}

#[expect(clippy::too_many_arguments, reason = "explicit wave card configuration and transition alpha")]
pub fn wave_card_alpha(s: &State, key: &str, caption: &str, name: &str, station: Station, w: Option<f32>, more: Option<Vec<WaveChoice>>, alpha: f32) -> El {
    let a = alpha.clamp(0.0, 1.0);
    let playing = matches!(&s.player.source, Source::Wave { preset, .. } if station.is(preset)) && s.current().is_some();
    let on = playing && s.player.playing;
    let seed = (key.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b))) % 997) as f32 + 0.37;
    let hovered = !under() && s.wave_hover.as_deref() == Some(key);
    let owner = key.to_owned();
    let wave_name = name.to_owned();
    let wave_r = 20.0;
    let go = col()
        .key(format!("{key}-go"))
        .role("button")
        .label(caption)
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .pl(16.0)
        .pr(if more.is_some() { 10.0 } else { 18.0 })
        .gap(1.0)
        .justify_center()
        .corners(if more.is_some() { [wave_r, 0.0, 0.0, wave_r] } else { [wave_r; 4] })
        .cursor(Cursor::Pointer)
        .hov(veil(0.04 * a))
        .press(veil(0.10 * a))
        .transition(Transition::none())
        .on_press(move |s: &mut State| {
            if playing {
                s.toggle_pause();
            } else {
                s.start_station(&station, &wave_name);
            }
        })
        .child(label(caption.to_owned(), th::SMALL, th::fade(th::text2(), a)).truncate())
        .child(
            row()
                .gap(6.0)
                .items_center()
                .min_w(0.0)
                .child(icon(if on { &icons::PAUSE } else { &icons::PLAY }, 16.0).color(th::text().alpha(a)).ml(-3.0))
                .child(label(name.to_owned(), th::H3, th::text().alpha(a)).truncate().min_w(0.0)),
        );
    // Pass `on` (actively playing, not paused) so the ribbon shader freezes at 0 Hz when paused
    // or when another source is playing, keeping idle GPU usage at 0%.
    let mut c = row()
        .key(key.to_owned())
        .h(58.0)
        .items_center()
        .radius(wave_r)
        .clip_rounded(wave_r)
        .border(1.0, th::fade(th::glass_border(), a))
        .transition(Transition::none())
        .on_hover_change(move |s: &mut State, over: bool, _tx: &mut Tx| {
            if over {
                s.wave_hover = Some(owner.clone());
            } else if s.wave_hover.as_deref() == Some(owner.as_str()) {
                s.wave_hover = None;
            }
        })
        .child(blobs::ribbon_alpha(format!("{key}-ribbon"), seed, s.palette.wave, hovered, on, wave_r, a))
        .children(fx::ribbon_ready().then(|| el().absolute(0.0, 0.0).w_full().h_full().radius(wave_r).fill(th::bg().alpha(0.32 * a))))
        .child(go);
    if let Some(choices) = more {
        let anchor = format!("{key}-more");
        let open = s.popover_open && matches!(&s.popover, Some(Popover::Waves { anchor: a, .. }) if *a == anchor);
        let a2 = anchor.clone();
        c = c.child(el().w(1.0).h(24.0).fill(veil(0.14 * a))).child(
            row()
                .key(anchor)
                .role("button")
                .label(S::MoreWaves.get(s.lang))
                .help(S::MoreWaves.get(s.lang))
                .checked(open)
                .w(44.0)
                .h_full()
                .corners([0.0, wave_r, wave_r, 0.0])
                .center()
                .cursor(Cursor::Pointer)
                .hov(veil(0.06 * a))
                .press(veil(0.12 * a))
                .transition(Transition::none())
                .on_press(move |s: &mut State| s.open_popover(Popover::Waves { choices: choices.clone(), anchor: a2.clone() }))
                .child(super::chevron(17.0, open, th::text().alpha(a))),
        );
    }
    match w {
        Some(w) => c.w(w),
        None => c.min_w(200.0).max_w(320.0),
    }
}

/// Full-width centered My Wave shader banner for Collection and Artist pages, using the same
/// GPU ribbon shader as Now Playing's wave card tinted with a custom HSL color.
pub fn wave_banner_mobile(s: &State, key: &str, caption: &str, name: &str, station: Station, wave_hsl: [f32; 3]) -> El {
    wave_banner_h(s, key, caption, name, station, wave_hsl, 64.0, true)
}

#[expect(clippy::too_many_arguments, reason = "explicit caption, title, route and visual inputs for the wave banner")]
pub fn wave_banner_h(s: &State, key: &str, caption: &str, name: &str, station: Station, wave_hsl: [f32; 3], h: f32, bordered: bool) -> El {
    let playing = matches!(&s.player.source, Source::Wave { preset, .. } if station.is(preset)) && s.current().is_some();
    let on = playing && s.player.playing;
    let st_kind = match &station {
        Station::Track(_) => S::WaveByTrack,
        Station::Artist(_) => S::WaveByArtist,
        Station::Album(_) => S::WaveByRelease,
        Station::Collection => S::WaveByCollection,
    };
    let loading = s.player.wave_fetching && s.wave_label.as_ref().is_some_and(|(k, _, _)| *k == st_kind);
    let seed = (key.bytes().fold(13u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b))) % 997) as f32 + 0.41;
    let hovered = !under() && s.wave_hover.as_deref() == Some(key);
    let owner = key.to_owned();
    let wave_name = name.to_owned();
    let animate = on || loading || hovered;
    let glyph = if loading {
        super::spin(icon(&icons::SPINNER, 14.0).color(th::rgb(0xffffff)))
    } else {
        icon(if on { &icons::PAUSE } else { &icons::PLAY }, 14.0).color(th::rgb(0xffffff))
    };
    let banner_r = (h * 0.34).clamp(16.0, 22.0);
    let mut banner = el().key(key.to_owned())
        .role("button")
        .label(caption)
        .w_full()
        .h(h)
        .radius(banner_r)
        .clip_rounded(banner_r);
    if bordered {
        banner = banner.border(1.0, th::glass_border());
    }
    banner.cursor(Cursor::Pointer)
        .transition(Transition::none())
        .on_hover_change(move |s: &mut State, over: bool, _tx: &mut Tx| {
            if over {
                s.wave_hover = Some(owner.clone());
            } else if s.wave_hover.as_deref() == Some(owner.as_str()) {
                s.wave_hover = None;
            }
        })
        .on_press(move |s: &mut State| {
            crate::haptic::heavy();
            if playing {
                s.toggle_pause();
            } else {
                s.start_station(&station, &wave_name);
            }
        })
        .child(blobs::ribbon_alpha(format!("{key}-ribbon"), seed, wave_hsl, hovered, animate, banner_r, 1.0))
        .children(fx::ribbon_ready().then(|| el().absolute(0.0, 0.0).w_full().h_full().radius(banner_r).fill(th::rgba(0x000000, 0.24))))
        .child(
            col()
                .absolute(0.0, 0.0)
                .w_full()
                .h_full()
                .px(16.0)
                .center()
                .gap(2.0)
                .glow_press(banner_r)
                .child(label(caption.to_owned(), TextStyle::new(11.5, 560.0).family(th::SANS).lh(14.0), th::rgba(0xffffff, 0.86)).truncate())
                .child(
                    row()
                        .max_w_full()
                        .min_w(0.0)
                        .gap(6.0)
                        .items_center()
                        .justify_center()
                        .child(glyph)
                        .child(
                            label(name.to_owned(), TextStyle::new(16.5, 740.0).family(th::SANS).tracking(-0.25).lh(20.0), th::rgb(0xffffff))
                                .truncate()
                                .min_w(0.0),
                        ),
                ),
        )
}

fn avatar(s: &State, a: &Artist, size: f32) -> El {
    if a.cover_template().is_some() {
        return cover_sm(s, a.cover_template(), size, size * 0.5);
    }
    let initial = a.name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    row().w(size).h(size).radius(size * 0.5).center().fill(veil(0.10)).child(label(initial, th::LABEL, th::text2()))
}

pub fn artist_line_width(s: &State, t: &Track, style: TextStyle, pictures: bool, key: &str, width: f32) -> El {
    artists_row_in_width(s, &t.artists, style, pictures, key, th::text2(), width, true)
}

fn artists_all(s: &State, artists: &[Artist], style: TextStyle, pictures: bool, key: &str, color: Color) -> El {
    let mut r = row().items_center().gap(if pictures { 14.0 } else { 0.0 });
    let n = artists.len();
    for (i, a) in artists.iter().enumerate() {
        let id = a.id.clone();
        let text = if !pictures && i + 1 < n { format!("{}, ", a.name) } else { a.name.clone() };
        let mut item = row()
            .key(format!("{key}-a{i}"))
            .role("link")
            .label(a.name.as_str())
            .items_center()
            .gap(7.0)
            .cursor(Cursor::Pointer)
            .hov_group()
            .on_press(move |s: &mut State| s.go(Page::Artist(id.clone())));
        if pictures {
            item = item.child(avatar(s, a, 22.0));
        }
        r = r.child(item.child(label(text, style, color).gcol(th::text())));
    }
    r
}

fn artists_width(artists: &[Artist], style: TextStyle, pictures: bool) -> f32 {
    let n = artists.len();
    if n == 0 {
        return 0.0;
    }
    let sep_w = if !pictures && n > 1 { rune::text::measure(", ", &[], style, None).0 } else { 0.0 };
    let base: f32 = artists
        .iter()
        .enumerate()
        .map(|(i, a)| {
            let extra = if pictures {
                29.0
            } else if i + 1 < n {
                sep_w
            } else {
                0.0
            };
            (rune::text::measure(&a.name, &[], style, None).0 + extra).ceil()
        })
        .sum();
    base + if pictures { 14.0 * (n - 1) as f32 } else { 0.0 }
}

#[expect(clippy::too_many_arguments, reason = "explicit typography and marquee layout inputs")]
pub fn artists_row_in_width(s: &State, artists: &[Artist], style: TextStyle, pictures: bool, key: &str, color: Color, width: f32, moving: bool) -> El {
    let line_w = artists_width(artists, style, pictures);
    let reduce = s.settings.reduce_motion;
    marquee(format!("{key}-mq"), width, line_w, moving, reduce, || artists_all(s, artists, style, pictures, key, color))
}


/// Anti-aliased SDF circular progress ring (sweeps clockwise from 12 o'clock with rounded caps).
pub fn progress_ring(key: impl Into<String>, size: f32, frac: f32, active: bool) -> El {
    use std::collections::HashMap;
    use std::sync::Mutex;
    type RingCache = Mutex<HashMap<(u16, bool, bool), rune::Pixels>>;
    static RING_CACHE: OnceLock<RingCache> = OnceLock::new();
    let cache = RING_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let light = th::light();
    let clamped = frac.clamp(0.0, 1.0);
    let bucket = (clamped * 100.0).round() as u16;
    let cache_key = (bucket, active, light);
    let px = cache.lock().ok().and_then(|c| c.get(&cache_key).cloned()).unwrap_or_else(|| {
        let side: u32 = 128;
        let fside = side as f32;
        let half = fside * 0.5;
        let radius = fside * 0.465;
        let half_stroke = fside * 0.017;
        let sweep = (bucket as f32 / 100.0) * std::f32::consts::TAU;
        let fill_rgb: [f32; 3] = if active { [0.24, 0.86, 0.54] } else { [0.22, 0.78, 0.48] };
        let track_rgb: [f32; 3] = if light { [0.0, 0.0, 0.0] } else { [1.0, 1.0, 1.0] };
        let track_max_a: f32 = if light { 0.14 } else { 0.18 };
        let mut rgba = vec![0u8; (side * side * 4) as usize];
        let start_cap = (0.0_f32, -radius);
        let end_cap = (sweep.sin() * radius, -sweep.cos() * radius);
        for y in 0..side {
            let py = y as f32 + 0.5 - half;
            for x in 0..side {
                let px_f = x as f32 + 0.5 - half;
                let r = (px_f * px_f + py * py).sqrt();
                let ring_d = (r - radius).abs() - half_stroke;
                let ring_cov = (0.5 - ring_d).clamp(0.0, 1.0);
                let mut arc_cov = 0.0_f32;
                if bucket >= 100 {
                    arc_cov = ring_cov;
                } else if bucket > 0 {
                    // Angle clockwise from 12 o'clock (0..TAU)
                    let ang = (px_f.atan2(-py)).rem_euclid(std::f32::consts::TAU);
                    if ang <= sweep {
                        arc_cov = ring_cov;
                    }
                    // Rounded start & end caps
                    let ds = ((px_f - start_cap.0).powi(2) + (py - start_cap.1).powi(2)).sqrt() - half_stroke;
                    let de = ((px_f - end_cap.0).powi(2) + (py - end_cap.1).powi(2)).sqrt() - half_stroke;
                    arc_cov = arc_cov.max((0.5 - ds).clamp(0.0, 1.0)).max((0.5 - de).clamp(0.0, 1.0));
                }
                let tr_a = ring_cov * track_max_a;
                let out_a = arc_cov + tr_a * (1.0 - arc_cov);
                if out_a > 0.001 {
                    let inv = 1.0 / out_a;
                    let cr = (fill_rgb[0] * arc_cov + track_rgb[0] * tr_a * (1.0 - arc_cov)) * inv;
                    let cg = (fill_rgb[1] * arc_cov + track_rgb[1] * tr_a * (1.0 - arc_cov)) * inv;
                    let cb = (fill_rgb[2] * arc_cov + track_rgb[2] * tr_a * (1.0 - arc_cov)) * inv;
                    let o = ((y * side + x) * 4) as usize;
                    rgba[o] = (cr.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    rgba[o + 1] = (cg.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    rgba[o + 2] = (cb.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    rgba[o + 3] = (out_a.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                }
            }
        }
        let pixels = rune::Pixels::new();
        pixels.set(side, side, rgba);
        if let Ok(mut c) = cache.lock() {
            if c.len() > 240 {
                c.clear();
            }
            c.insert(cache_key, pixels.clone());
        }
        pixels
    });
    el().key(key.into())
        .absolute(0.0, 0.0)
        .w(size)
        .h(size)
        .pixels_fit(&px, SurfaceFit::Fill)
        .transition(Transition::none())
}

/// Anti-aliased Yandex Plus gradient ring drawn around an account avatar with a clean gap.
pub fn plus_avatar_ring(key: impl Into<String>, size: f32) -> El {
    static PLUS_RING: OnceLock<rune::Pixels> = OnceLock::new();
    let px = PLUS_RING.get_or_init(|| {
        let side: u32 = 128;
        let fside = side as f32;
        let half = fside * 0.5;
        let radius = fside * 0.464;
        let half_stroke = fside * 0.030;
        let mut rgba = vec![0u8; (side * side * 4) as usize];
        // Coral-pink (#ff4664) on the left -> vibrant magenta (#c644f0) at center -> violet-blue (#4b5eff) on the right.
        let c0 = [1.00_f32, 0.275, 0.392];
        let c1 = [0.776_f32, 0.267, 0.941];
        let c2 = [0.294_f32, 0.369, 1.00];
        for y in 0..side {
            let py = y as f32 + 0.5 - half;
            for x in 0..side {
                let px_f = x as f32 + 0.5 - half;
                let r = (px_f * px_f + py * py).sqrt();
                let d = (r - radius).abs() - half_stroke;
                let cov = (0.5 - d).clamp(0.0, 1.0);
                if cov > 0.001 {
                    let u = ((px_f * 0.88 - py * 0.22) / (radius * 1.9) + 0.5).clamp(0.0, 1.0);
                    let rgb = if u < 0.5 {
                        let t = u * 2.0;
                        [c0[0] + (c1[0] - c0[0]) * t, c0[1] + (c1[1] - c0[1]) * t, c0[2] + (c1[2] - c0[2]) * t]
                    } else {
                        let t = (u - 0.5) * 2.0;
                        [c1[0] + (c2[0] - c1[0]) * t, c1[1] + (c2[1] - c1[1]) * t, c1[2] + (c2[2] - c1[2]) * t]
                    };
                    let o = ((y * side + x) * 4) as usize;
                    rgba[o] = (rgb[0] * 255.0 + 0.5) as u8;
                    rgba[o + 1] = (rgb[1] * 255.0 + 0.5) as u8;
                    rgba[o + 2] = (rgb[2] * 255.0 + 0.5) as u8;
                    rgba[o + 3] = (cov * 255.0 + 0.5) as u8;
                }
            }
        }
        let pixels = rune::Pixels::new();
        pixels.set(side, side, rgba);
        pixels
    });
    el().key(key.into())
        .absolute(0.0, 0.0)
        .w(size)
        .h(size)
        .pixels_fit(px, SurfaceFit::Fill)
        .transition(Transition::none())
}
