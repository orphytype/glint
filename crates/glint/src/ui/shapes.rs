//! Minimalist geometric vector illustrations for empty and offline states, rendered with `rune::Shape`.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use rune::{Color, El, LineCap, LoopSpec, Shape, Spring, SpringPair, Transition, canvas, el};

use crate::theme as th;

fn arc(c: [f32; 2], r: f32, a0: f32, a1: f32) -> Vec<[f32; 2]> {
    let n = (((a1 - a0).abs() * r) / 2.0).ceil().max(8.0) as usize;
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

fn circle(c: [f32; 2], r: f32) -> Vec<[f32; 2]> {
    let n = ((TAU * r) / 2.0).ceil().max(24.0) as usize;
    (0..n)
        .map(|i| {
            let a = TAU * i as f32 / n as f32;
            [c[0] + r * a.cos(), c[1] + r * a.sin()]
        })
        .collect()
}

fn polar(c: [f32; 2], r: f32, a: f32) -> [f32; 2] {
    [c[0] + r * a.cos(), c[1] + r * a.sin()]
}

fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32) -> Vec<[f32; 2]> {
    let r = r.min(w * 0.5).min(h * 0.5);
    let mut p = Vec::new();
    p.extend(arc([x + w - r, y + r], r, -FRAC_PI_2, 0.0));
    p.extend(arc([x + w - r, y + h - r], r, 0.0, FRAC_PI_2));
    p.extend(arc([x + r, y + h - r], r, FRAC_PI_2, PI));
    p.extend(arc([x + r, y + r], r, PI, PI + FRAC_PI_2));
    p
}

const W: f32 = 2.2;
const THIN: f32 = 1.6;

/// Minimalist illustrations for empty and offline states.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ill {
    /// Clean magnifying glass: searching, or nothing found.
    Lens,
    /// Minimal vinyl sleeve and disc: empty collection or downloads.
    Shelf,
    /// Minimal studio microphone: no lyrics available.
    Mic,
    /// Minimal music bars / note: empty queue or instrumental track.
    Tape,
}

/// Viewbox for every illustration.
const BOX: (f32, f32) = (120.0, 96.0);

impl Ill {
    fn shape(self, ink: Color, faint: Color, accent: Color, hole: Color) -> Shape {
        let s = Shape::new();
        match self {
            Ill::Lens => {
                // Clean circular lens + subtle inner reflection arc + crisp 45-degree handle.
                let c = [54.0, 44.0];
                let r = 24.0;
                s.stroke_with(arc(c, r - 6.0, -2.55, -1.65), false, THIN, LineCap::Round, faint)
                    .line([c[0] - 7.0, c[1]], [c[0] + 7.0, c[1]], W, LineCap::Round, accent)
                    .stroke_with(circle(c, r), true, W, LineCap::Round, ink)
                    .line(polar(c, r + 1.5, 0.785), polar(c, r + 21.0, 0.785), 3.6, LineCap::Round, ink)
            }
            Ill::Shelf => {
                // Minimal square sleeve on the left with a clean vinyl disc peeking out the right.
                let rc = [68.0, 48.0];
                s.stroke_with(arc(rc, 22.0, -FRAC_PI_2, FRAC_PI_2), false, W, LineCap::Round, ink)
                    .stroke_with(arc(rc, 14.5, -1.05, 1.05), false, THIN, LineCap::Round, faint)
                    .fill(circle(rc, 6.0), accent)
                    .fill(circle(rc, 2.0), hole)
                    .stroke_with(rrect(24.0, 24.0, 44.0, 48.0, 8.0), true, W, LineCap::Round, ink)
                    .line([33.0, 38.0], [53.0, 38.0], THIN, LineCap::Round, faint)
                    .line([33.0, 45.0], [46.0, 45.0], THIN, LineCap::Round, faint)
            }
            Ill::Mic => {
                // Minimal studio capsule mic in a U-cradle with a quiet accent capsule highlight.
                let cx = 60.0;
                s.stroke_with(rrect(cx - 10.0, 16.0, 20.0, 34.0, 10.0), true, W, LineCap::Round, ink)
                    .line([cx, 25.0], [cx, 35.0], W, LineCap::Round, accent)
                    .stroke_with(arc([cx, 40.0], 17.0, 0.0, PI), false, W, LineCap::Round, ink)
                    .line([cx, 57.0], [cx, 74.0], W, LineCap::Round, ink)
                    .line([cx - 12.0, 74.0], [cx + 12.0, 74.0], W, LineCap::Round, ink)
            }
            Ill::Tape => {
                // Clean beamed eighth notes: lightweight and unmistakably musical.
                let mut s = s;
                let n1 = [43.0, 64.0];
                let n2 = [73.0, 58.0];
                s = s
                    .line([n1[0] + 7.5, n1[1]], [n1[0] + 7.5, 28.0], W, LineCap::Round, ink)
                    .line([n2[0] + 7.5, n2[1]], [n2[0] + 7.5, 22.0], W, LineCap::Round, ink)
                    .line([n1[0] + 7.5, 28.0], [n2[0] + 7.5, 22.0], 2.8, LineCap::Round, ink)
                    .line([n1[0] + 7.5, 36.0], [n2[0] + 7.5, 30.0], THIN, LineCap::Round, faint)
                    .stroke_with(circle(n1, 7.5), true, W, LineCap::Round, ink)
                    .fill(circle(n2, 7.5), accent)
                    .fill(circle(n2, 2.5), hole);
                s
            }
        }
    }
}

/// Renders an illustration `size` points wide with a subtle reveal transition.
pub fn ill(m: Ill, size: f32, accent: Color, delay: f32) -> El {
    let k = size / BOX.0;
    let (w, h) = (BOX.0 * k, BOX.1 * k);
    let none = Color::TRANSPARENT;
    let draw = || Transition::draw().combined(Transition::opacity()).springs(SpringPair::new(Spring::new(0.65, 0.0), Spring::new(0.18, 0.0)));
    let place = |c: El| c.absolute((w - BOX.0) * 0.5, (h - BOX.1) * 0.5).w(BOX.0).h(BOX.1).scale(k);
    let lines = place(canvas(m.shape(th::text().alpha(0.76), th::veil(0.24), none, none))).transition(draw()).enter_delay(delay);
    let colour = place(canvas(m.shape(none, none, accent.alpha(0.88), th::bg()))).transition(draw()).enter_delay(delay + 0.16).looping(LoopSpec::opacity(4.0, 0.0, 0.72, 1.0));
    el().w(w).h(h).child(colour).child(lines)
}

/// Crisp small inline version of `Ill::Unplugged` for compact status pills on error screens.
pub fn ill_unplugged_inline(size: f32, accent: Color) -> El {
    let k = size / 24.0;
    let w = (24.0 * k).round();
    let h = (20.0 * k).round();
    let mut cloud = arc([6.8 * k, 11.4 * k], 3.1 * k, FRAC_PI_2, PI + 1.15);
    cloud.extend(arc([11.4 * k, 8.6 * k], 4.2 * k, PI + 0.45, TAU - 0.15));
    cloud.extend(arc([16.5 * k, 11.0 * k], 3.3 * k, -1.55, FRAC_PI_2));
    cloud.push([6.8 * k, 14.5 * k]);
    let shape = Shape::new().stroke_with(cloud, true, 1.5, LineCap::Round, th::text2()).line([5.6 * k, 16.2 * k], [18.0 * k, 3.8 * k], 1.65, LineCap::Round, accent);
    canvas(shape).w(w).h(h)
}

// ---- Settings navigation icons ------------------------------------------------------------------

/// Clean, logical monochrome outline icons for each Settings sidebar tab.
pub fn settings_icon(tab: crate::ui::settings::SetTab, active: bool) -> El {
    use super::icons;
    use crate::ui::settings::SetTab;
    let ic = match tab {
        SetTab::General => &icons::SET_GENERAL,
        SetTab::Sound => &icons::SET_SOUND,
        SetTab::Player => &icons::SET_PLAYER,
        SetTab::Keys => &icons::SET_KEYS,
        SetTab::Storage => &icons::SET_STORAGE,
        SetTab::About => &icons::SET_ABOUT,
        #[cfg(feature = "dev-tools")]
        SetTab::Dev => &icons::SPARKLE,
    };
    let ink = if active { th::text() } else { th::text2() };
    rune::icon(ic, 17.0).color(ink)
}
