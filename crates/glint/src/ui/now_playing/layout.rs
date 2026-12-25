use rune::{
    ArenaDecision, ArenaEvent, ArenaMember, ArenaOutput, ArenaPointerKind, ArenaResolution, ContactTracker, Cursor, El, GesturePhase, Icon, RecognizerOutput, Spring, Tx, col,
    icon, row,
};

use crate::app::{NpTab, Popover, State, Station, WaveChoice};
use crate::i18n::{Lang, S};
use crate::store::PlayerLayout;
use crate::theme::{self as th, Pal};
use crate::ui::icons as ui_icons;
use crate::ui::kit::{self, GlowPress as _, Hover as _, PAGE_PAD, TITLE_H};
use crate::ui::shapes::Ill;

pub(super) struct StageCtx<'a> {
    pub(super) s: &'a State,
    pub(super) t: &'a glint_core::api::Track,
    pub(super) full_title: String,
    pub(super) lang: Lang,
    pub(super) light: bool,
    pub(super) tab: NpTab,
    pub(super) mobile: bool,
    pub(super) tight_h: bool,
    pub(super) w: f32,
    pub(super) h: f32,
    pub(super) x: f32,
    pub(super) side: f32,
    pub(super) cover_h: f32,
    pub(super) safe_t: f32,
    pub(super) safe_b: f32,
    pub(super) seed: f32,
    pub(super) come: f32,
    pub(super) c_body: f32,
    pub(super) front: bool,
    pub(super) settled: bool,
    pub(super) slide: Spring,
    pub(super) repeat_icon: &'static Icon,
    pub(super) vol_icon: &'static Icon,
}

pub(super) fn wave_choices_for(s: &State, t: &glint_core::api::Track, full_title: &str) -> Vec<WaveChoice> {
    let lang = s.lang;
    let mut choices = vec![WaveChoice { station: Station::Track(t.id.clone()), kind: S::ByTrack.get(lang).to_owned(), name: full_title.to_owned() }];
    for a in t.artists.iter().take(3) {
        choices.push(WaveChoice { station: Station::Artist(a.id.clone()), kind: S::ByArtist.get(lang).to_owned(), name: a.name.clone() });
    }
    if let Some(al) = t.albums.first() {
        choices.push(WaveChoice { station: Station::Album(al.id.clone()), kind: S::ByRelease.get(lang).to_owned(), name: al.title.clone() });
    }
    choices
}

pub(super) fn trigger_wave_action(s: &mut State, t: &glint_core::api::Track, full_title: &str, anchor: &'static str) {
    let choices = wave_choices_for(s, t, full_title);
    if choices.len() > 1 {
        s.open_popover(Popover::Waves { choices, anchor: anchor.into() });
    } else {
        s.start_station(&Station::Track(t.id.clone()), full_title);
    }
}

#[expect(clippy::too_many_arguments, reason = "compact helper for Focus player utility pill buttons")]
pub(super) fn standard_pill_btn(key: &'static str, ic: &'static Icon, glyph: f32, w: f32, h: f32, active: bool, disabled: bool, name: &str) -> El {
    let r = h * 0.5;
    if disabled {
        return row().key(key).role("button").label(name).help(name).disabled(true).w(w).h(h).radius(r).center().child(icon(ic, glyph).color(th::veil(0.18)));
    }
    let rest_fill = if active { th::surface_selected() } else { th::veil(0.0) };
    let rest_col = if active { th::text() } else { th::text2() };
    row()
        .key(key)
        .role("button")
        .label(name)
        .help(name)
        .checked(active)
        .w(w)
        .h(h)
        .radius(r)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .fill(rest_fill)
        .hov(th::surface_hover())
        .hov_group()
        .glow_press(r)
        .child(icon(ic, glyph).color(rest_col).gcol(th::text()))
}

pub(super) fn dock_cell_btn(key: &'static str, ic: &'static Icon, glyph: f32, active: bool, disabled: bool, name: &str) -> El {
    let r = 11.0;
    if disabled {
        return row().key(key).role("button").label(name).help(name).disabled(true).grow(1.0).min_w(0.0).h_full().radius(r).center().child(icon(ic, glyph).color(th::veil(0.18)));
    }
    let rest_fill = if active { th::surface_selected() } else { th::veil(0.0) };
    let rest_col = if active { th::text() } else { th::text2() };
    row()
        .key(key)
        .role("button")
        .label(name)
        .help(name)
        .checked(active)
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .radius(r)
        .continuous_corners()
        .center()
        .cursor(Cursor::Pointer)
        .fill(rest_fill)
        .hov(th::surface_hover())
        .hov_group()
        .glow_press(r)
        .child(icon(ic, glyph).color(rest_col).gcol(th::text()))
}

pub(super) const STANDARD_COVER_MIN: f32 = 220.0;
pub(super) const STANDARD_COVER_MAX: f32 = 430.0;
pub(super) const FOCUS_COVER_MIN: f32 = 230.0;
pub(super) const FOCUS_COVER_MAX: f32 = 520.0;
pub(super) const FOCUS_COVER_PANEL_MAX: f32 = 452.0;
pub(super) const CLASSIC_CONTROLS_MAX: f32 = 440.0;

pub(super) const FOCUS_BAR_H: f32 = 100.0;
pub(super) const FOCUS_BAR_RESERVE: f32 = FOCUS_BAR_H + 28.0;

pub(super) const QUEUE_MAX: f32 = 820.0;
pub(super) const TITLE_H_PAD: f32 = 6.0;

pub(super) const MOBILE_DOCK_H: f32 = 44.0;
pub(super) const MOBILE_DOCK_GAP: f32 = 14.0;

pub(super) fn standard_controls_h(h: f32) -> f32 {
    if kit::is_mobile() {
        return 22.0 + 28.0 + 54.0 + 16.0 + 24.0 + 4.0 + 16.0 + 24.0 + 64.0;
    }
    let tight = h < 660.0;
    if tight {
        14.0 + 54.0 + 10.0 + 22.0 + 3.0 + 16.0 + 6.0 + 46.0 + 22.0 + 24.0 + 10.0 + 36.0
    } else {
        18.0 + 56.0 + 14.0 + 24.0 + 4.0 + 16.0 + 8.0 + 54.0 + 26.0 + 24.0 + 14.0 + 40.0
    }
}

pub(super) fn classic_rest(h: f32) -> f32 {
    if kit::is_mobile() {
        return standard_controls_h(h) + MOBILE_DOCK_H + MOBILE_DOCK_GAP + 46.0;
    }
    standard_controls_h(h) + 20.0
}

pub fn seed_of(id: &str) -> f32 {
    (id.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(u32::from(b))) % 997) as f32 + 0.5
}

pub fn active_layout(s: &State) -> PlayerLayout {
    if kit::is_mobile() { PlayerLayout::Standard } else { s.settings.player_layout }
}

#[derive(Clone, Copy, Debug)]
enum DownPanPhase {
    Idle,
    Armed { contact_id: u64, origin: (f32, f32), last_time: f64 },
    Active { contact_id: u64, origin: (f32, f32), prev: (f32, f32), last_time: f64, vel_y: f32 },
    Done,
}

/// Downward-only vertical pan recognizer for mobile sheet dismiss.
/// Rejects horizontal and upward drags immediately so cover swipes and seekbar scrubs stay crisp,
/// while letting a downward swipe starting on any control dismiss the sheet cleanly.
pub(crate) struct DownPanRecognizer {
    slop: f32,
    arena_won: bool,
    phase: DownPanPhase,
    pending_out: Vec<RecognizerOutput>,
}

impl DownPanRecognizer {
    pub(crate) fn new(slop: f32) -> Self {
        Self { slop, arena_won: false, phase: DownPanPhase::Idle, pending_out: Vec::new() }
    }

    fn emit(&mut self, item: RecognizerOutput, out: &mut Vec<RecognizerOutput>) {
        if self.arena_won {
            out.push(item);
        } else {
            self.pending_out.push(item);
        }
    }
}

impl ArenaMember for DownPanRecognizer {
    fn name(&self) -> &'static str {
        "np_dismiss_pan"
    }

    fn on_event(&mut self, event: &ArenaEvent, contacts: &ContactTracker, out: &mut Vec<RecognizerOutput>) -> ArenaDecision {
        match *event {
            ArenaEvent::Blur { now } => {
                if let DownPanPhase::Active { origin, prev, .. } = self.phase {
                    let total_dy = prev.1 - origin.1 - self.slop;
                    self.phase = DownPanPhase::Done;
                    self.emit(RecognizerOutput::Pan { phase: GesturePhase::Ended, pos: prev, dx: 0.0, dy: 0.0, total_dx: 0.0, total_dy, time: now, cancelled: true }, out);
                } else {
                    self.phase = DownPanPhase::Done;
                }
                ArenaDecision::Reject
            }
            ArenaEvent::Tick { .. } => ArenaDecision::Pending,
            ArenaEvent::Pointer(ev) => match self.phase {
                DownPanPhase::Idle => {
                    if ev.kind == ArenaPointerKind::Down {
                        if contacts.len() > 1 {
                            self.phase = DownPanPhase::Done;
                            return ArenaDecision::Reject;
                        }
                        self.phase = DownPanPhase::Armed { contact_id: ev.contact_id, origin: ev.pos, last_time: ev.time };
                    }
                    ArenaDecision::Pending
                }
                DownPanPhase::Armed { contact_id, origin, last_time } => {
                    if contacts.len() > 1 {
                        self.phase = DownPanPhase::Done;
                        return ArenaDecision::Reject;
                    }
                    if ev.contact_id != contact_id {
                        return ArenaDecision::Pending;
                    }
                    match ev.kind {
                        ArenaPointerKind::Move => {
                            let dx0 = ev.pos.0 - origin.0;
                            let dy0 = ev.pos.1 - origin.1;
                            if dy0 > self.slop && dy0 > dx0.abs() * 1.15 {
                                let dt = (ev.time - last_time).max(0.004) as f32;
                                let vel_y = (dy0 / dt).clamp(-4000.0, 4000.0);
                                let total_dy = dy0 - self.slop;
                                self.phase = DownPanPhase::Active { contact_id, origin, prev: ev.pos, last_time: ev.time, vel_y };
                                self.emit(
                                    RecognizerOutput::Pan {
                                        phase: GesturePhase::Began,
                                        pos: ev.pos,
                                        dx: vel_y,
                                        dy: 0.0,
                                        total_dx: 0.0,
                                        total_dy: 0.0,
                                        time: ev.time,
                                        cancelled: false,
                                    },
                                    out,
                                );
                                self.emit(
                                    RecognizerOutput::Pan {
                                        phase: GesturePhase::Moved,
                                        pos: ev.pos,
                                        dx: vel_y,
                                        dy: total_dy,
                                        total_dx: 0.0,
                                        total_dy,
                                        time: ev.time,
                                        cancelled: false,
                                    },
                                    out,
                                );
                                if self.arena_won { ArenaDecision::Pending } else { ArenaDecision::Accept }
                            } else if dx0.abs() > self.slop || dy0 < -self.slop {
                                self.phase = DownPanPhase::Done;
                                ArenaDecision::Reject
                            } else {
                                ArenaDecision::Pending
                            }
                        }
                        ArenaPointerKind::Up | ArenaPointerKind::Cancel => {
                            self.phase = DownPanPhase::Done;
                            ArenaDecision::Reject
                        }
                        ArenaPointerKind::Down => ArenaDecision::Pending,
                    }
                }
                DownPanPhase::Active { contact_id, origin, prev, last_time, vel_y } => {
                    if ev.contact_id != contact_id {
                        return ArenaDecision::Pending;
                    }
                    match ev.kind {
                        ArenaPointerKind::Move => {
                            let dy = ev.pos.1 - prev.1;
                            let dt = (ev.time - last_time) as f32;
                            let next_vel = if dt > 0.001 && dt < 0.25 { vel_y * 0.45 + (dy / dt).clamp(-4000.0, 4000.0) * 0.55 } else { vel_y };
                            let total_dy = ev.pos.1 - origin.1 - self.slop;
                            self.phase = DownPanPhase::Active { contact_id, origin, prev: ev.pos, last_time: ev.time, vel_y: next_vel };
                            self.emit(
                                RecognizerOutput::Pan { phase: GesturePhase::Moved, pos: ev.pos, dx: next_vel, dy, total_dx: 0.0, total_dy, time: ev.time, cancelled: false },
                                out,
                            );
                            ArenaDecision::Pending
                        }
                        ArenaPointerKind::Up | ArenaPointerKind::Cancel => {
                            let cancelled = ev.kind == ArenaPointerKind::Cancel;
                            let total_dy = ev.pos.1 - origin.1 - self.slop;
                            let final_vel = if ev.time - last_time > 0.08 { 0.0 } else { vel_y };
                            self.phase = DownPanPhase::Done;
                            self.emit(
                                RecognizerOutput::Pan { phase: GesturePhase::Ended, pos: ev.pos, dx: final_vel, dy: 0.0, total_dx: 0.0, total_dy, time: ev.time, cancelled },
                                out,
                            );
                            ArenaDecision::Pending
                        }
                        ArenaPointerKind::Down => ArenaDecision::Pending,
                    }
                }
                DownPanPhase::Done => ArenaDecision::Pending,
            },
        }
    }

    fn on_resolve(&mut self, resolution: ArenaResolution, out: &mut Vec<RecognizerOutput>) {
        match resolution {
            ArenaResolution::Accepted => {
                self.arena_won = true;
                out.append(&mut self.pending_out);
            }
            ArenaResolution::Rejected => {
                self.pending_out.clear();
                self.phase = DownPanPhase::Done;
            }
            ArenaResolution::Cancelled => {
                self.pending_out.clear();
                if self.arena_won
                    && let DownPanPhase::Active { origin, prev, last_time, .. } = self.phase
                {
                    let total_dy = prev.1 - origin.1 - self.slop;
                    out.push(RecognizerOutput::Pan { phase: GesturePhase::Ended, pos: prev, dx: 0.0, dy: 0.0, total_dx: 0.0, total_dy, time: last_time, cancelled: true });
                }
                self.phase = DownPanPhase::Done;
            }
        }
    }

    fn reset(&mut self) {
        self.arena_won = false;
        self.phase = DownPanPhase::Idle;
        self.pending_out.clear();
    }
}

pub(super) fn attach_np_dismiss(el: El, h: f32) -> El {
    el.on_gesture_arena(
        |arena| {
            arena.add(DownPanRecognizer::new(4.5));
        },
        move |s: &mut State, out: ArenaOutput, _tx: &mut Tx| {
            if let RecognizerOutput::Pan { phase, dx: vy, total_dy, cancelled, .. } = out.output {
                let h_drag = h.max(360.0);
                match phase {
                    GesturePhase::Began | GesturePhase::Moved => {
                        let was_past = s.np.t < 0.84;
                        s.np_dragging = true;
                        let dy = total_dy.max(0.0);
                        s.np.t = (1.0 - dy / h_drag).clamp(0.0, 1.0);
                        s.np.v = 0.0;
                        if !was_past && s.np.t < 0.84 {
                            crate::haptic::tick();
                        }
                    }
                    GesturePhase::Ended => {
                        s.np_dragging = false;
                        s.np.v = (-vy / h_drag).clamp(-6.0, 6.0);
                        if !cancelled && (s.np.t < 0.84 || (vy > 300.0 && s.np.t < 0.96)) {
                            crate::haptic::light();
                            s.set_np(false);
                        } else {
                            s.set_np(true);
                        }
                    }
                }
            }
        },
    )
}

pub(super) fn mobile_cover_step(cover_h: f32) -> f32 {
    // Center cover rests at scale 1.0 and adjacent covers at 0.88 (sum of half-widths = 0.94 * cover_h),
    // keeping a constant 14pt visual gap throughout the entire swipe.
    (0.94 * cover_h + 14.0).round()
}

pub fn cover_side(s: &State, w: f32, h: f32) -> f32 {
    let mode = active_layout(s);
    let safe_v = kit::safe_top() + kit::safe_bottom();
    let pad = if kit::is_mobile() {
        18.0
    } else if w < 760.0 {
        16.0
    } else {
        PAGE_PAD
    };
    let avail_h = (h - safe_v).max(320.0);
    // Leave side margin on mobile so previous/next queue covers peek cleanly on both edges.
    let max_w = if kit::is_mobile() { (w - 76.0).clamp(232.0, 360.0) } else { (w - 2.0 * pad).max(240.0) };
    let top_res = if kit::is_mobile() { 20.0 } else { TITLE_H + 40.0 };
    match mode {
        PlayerLayout::Standard => {
            let rest = classic_rest(avail_h);
            let min_cover = if kit::is_mobile() { 148.0 } else { STANDARD_COVER_MIN };
            (avail_h - top_res - rest).clamp(min_cover, STANDARD_COVER_MAX).min(max_w).round()
        }
        PlayerLayout::Focus => {
            let panel = s.np_panel() != NpTab::Closed;
            let cap = if panel { FOCUS_COVER_PANEL_MAX } else { FOCUS_COVER_MAX };
            (avail_h - top_res - FOCUS_BAR_RESERVE - 24.0).clamp(FOCUS_COVER_MIN, cap).min(max_w).round()
        }
    }
}

pub fn columns(s: &State, w: f32, h: f32, panel: bool) -> (f32, f32, f32, f32) {
    let pad = if w < 760.0 {
        14.0
    } else if kit::is_tablet() {
        kit::TABLET_PAD
    } else {
        PAGE_PAD
    };
    if kit::is_mobile() && panel {
        let panel_w = (w - 2.0 * pad).max(240.0).round();
        let side = cover_side(s, w, h).min(panel_w).round();
        return (((w - side) * 0.5).round(), side, pad, panel_w);
    }
    let mode = active_layout(s);
    let cov = cover_side(s, w, h);
    let mpad = if kit::is_mobile() { 20.0 } else { pad };
    let full_col = (w - 2.0 * mpad).max(240.0);
    if !panel {
        let side = if kit::is_mobile() { full_col.min(CLASSIC_CONTROLS_MAX).round() } else { cov.min(full_col).round() };
        return (((w - side) * 0.5).round(), side, w, 0.0);
    }
    let gap = (w * 0.052).clamp(32.0, 96.0);
    let avail = (w - 2.0 * pad - gap).max(420.0);
    let (min_side, max_share, max_cap) = match mode {
        PlayerLayout::Standard => (260.0, 0.42, STANDARD_COVER_MAX),
        PlayerLayout::Focus => (250.0, 0.44, FOCUS_COVER_PANEL_MAX),
    };
    let max_side = (avail * max_share).clamp(min_side, max_cap);
    let side = cov.clamp(min_side, max_side).min((avail - 240.0).max(min_side)).round();
    let panel_w = (avail - side).clamp(220.0, QUEUE_MAX);
    let total = side + gap + panel_w;
    let x = ((w - total) * 0.5).max(pad).round();
    let panel_x = (x + side + gap).round();
    (x, side, panel_x, panel_w)
}

pub(super) fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

pub(super) fn ease_out(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x).powi(3)
}

pub(super) fn bar_accent(s: &State) -> rune::Color {
    let light = th::light();
    let sat = s.palette.wave[1].clamp(0.0, 1.0);
    if sat < 0.16 {
        return th::text();
    }
    let a = s.palette.accent;
    if light { th::srgb([a[0] * 0.72, a[1] * 0.72, a[2] * 0.72]) } else { th::srgb([(a[0] + 0.18).min(1.0), (a[1] + 0.18).min(1.0), (a[2] + 0.18).min(1.0)]) }
}

pub(super) fn notice(p: &Pal, x: f32, w: f32, h: f32, kind: Ill, title: &str) -> El {
    col().absolute(x, 0.0).w(w).h(h).center().gap(12.0).child(crate::ui::shapes::ill(kind, 96.0, p.accent, 0.04)).child(kit::label(title, th::H3, th::text2()).mt(2.0))
}

#[expect(dead_code, reason = "re-exported icon helper for wave actions")]
pub(super) const WAVE_ICON: &Icon = &ui_icons::SPARKLE;
