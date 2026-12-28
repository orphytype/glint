use std::time::Duration;

use rune::{Key, KeyEvent, Tx};

use super::{Load, NpTab, Page, Session, State};
use crate::brand::theme;
use crate::core::{diagnostics as diag_log, haptics as haptic};
use crate::graphics as fx;
use crate::media::butterflies;
use crate::platform;
use crate::ui;

pub fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    haptic::drain_to(tx);
    s.window_visible = s.headless || tx.window_visible();
    let was = s.track_mark();
    let mut changed = s.tick(t);
    changed |= s.poll_updater(tx);
    s.animate_if_moved(tx, &was);
    if let Some(until) = s.queue_passing {
        if s.now >= until {
            s.queue_passing = None;
            changed = true;
        } else {
            tx.wake_after(Duration::from_secs_f64(until - s.now));
        }
    }
    if let Some((_, until)) = &s.settings_found {
        if s.now >= *until {
            s.settings_found = None;
            changed = true;
        } else {
            tx.wake_after(Duration::from_secs_f64(until - s.now));
        }
    }
    startup_report(tx);
    {
        use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
        static GPU: AtomicBool = AtomicBool::new(false);
        static TIERS: AtomicU8 = AtomicU8::new(0);
        if !GPU.load(Ordering::Relaxed) && fx::gpu_up() && !GPU.swap(true, Ordering::Relaxed) {
            diag_log::write_system(&s.settings, s.update_method, s.win_size.get());
            s.startup_trim_at = Some(s.now + 3.0);
            s.log_mem("gpu:ready");
            changed = true;
        }
        let tiers = u8::from(fx::glass_ready())
            | (u8::from(fx::wave_ready()) << 1)
            | (u8::from(fx::mood_ready()) << 2)
            | (u8::from(fx::ribbon_ready()) << 3)
            | (u8::from(fx::ready()) << 4)
            | (u8::from(fx::stage_ready()) << 5)
            | (u8::from(fx::bars_ready()) << 6)
            | (u8::from(fx::gpu_up()) << 7);
        if TIERS.swap(tiers, Ordering::Relaxed) != tiers {
            changed = true;
        }
    }
    let shown = s.headless || s.app.as_ref().is_none_or(rune::AppHandle::is_visible);
    let visible = s.active_screen();
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static WAS_SHOWN: AtomicBool = AtomicBool::new(true);
        if WAS_SHOWN.swap(shown, Ordering::Relaxed) && !shown && !s.mini_open {
            s.trim_hidden_memory();
        }
    }
    if shown
        && s.remax
        && !s.headless
        && let Some(maximized) = platform::place::maximized()
    {
        s.remax = false;
        if !maximized {
            tx.toggle_maximized();
        }
    }
    let splash_moving = ui::splash::step(s);
    if splash_moving {
        if !visible {
            tx.wake_after(Duration::from_millis(50));
        }
        changed = true;
    } else if ui::splash::waiting(s) {
        tx.wake_after(Duration::from_millis(250));
    } else if ui::splash::awaiting_gpu(s) {
        tx.wake_after(Duration::from_millis(120));
    }

    if s.desktop_pending() {
        tx.wake_after(Duration::from_secs_f64((platform::bridge::DESKTOP_AFTER_S - s.now).max(0.0) + 0.02));
    }
    if s.player.playing || s.player.loading {
        let wake = if visible {
            Duration::from_millis(250)
        } else if s.mini_open || s.player.loading {
            Duration::from_millis(500)
        } else {
            let mut next_s = (15.0 - (s.now - s.playback_saved_at)).clamp(0.5, 15.0);
            if s.player.next.is_none() && s.player.next_loading.is_none() && s.player.dur_ms > 0 {
                let left_ms = s.player.dur_ms.saturating_sub(s.player.pos_ms);
                let to_prefetch_s = left_ms.saturating_sub(18_000) as f64 / 1000.0;
                next_s = next_s.min(to_prefetch_s.max(0.25));
            }
            if let Some(until) = s.sleep_until {
                next_s = next_s.min((until - s.now).max(0.1));
            }
            Duration::from_secs_f64(next_s)
        };
        tx.wake_after(wake);
    } else if let Some(until) = s.sleep_until {
        tx.wake_after(Duration::from_secs_f64((until - s.now).max(0.1)));
    }
    if let Some(at) = s.settings_dirty_at {
        tx.wake_after(Duration::from_secs_f64((at + 0.85 - s.now).max(0.05)));
    }
    let fx_step = fx::tick_step_s();
    let uncapped = fx_step <= 0.0;
    let resizing = s.is_resizing();
    if ui::take_hscroll_dirty() {
        changed = true;
    }
    if resizing {
        tx.wake_after(Duration::from_secs_f64(s.resize_settles_in()));
    } else if s.resized_at.replace(f64::NEG_INFINITY).is_finite() {
        changed = true;
    }
    if let Some((key, y, until)) = s.scroll_restore.as_ref() {
        let (y, late) = (*y, s.now > *until);
        let mut clear = late;
        match super::page_scroll(key) {
            Some([offset, _]) if (offset - y).abs() < 1.0 => clear = true,
            Some([offset, _]) if y <= 0.5 && offset >= 1.0 => tx.scroll_to_instant(key.as_str(), 0.0, 0.0),
            Some([_, max]) if max >= y - 0.5 || (late && max > 0.0) => tx.scroll_to_instant(key.as_str(), 0.0, y.min(max)),
            None if y <= 0.5 => tx.scroll_to_instant(key.as_str(), 0.0, 0.0),
            _ => {}
        }
        if clear {
            s.scroll_restore = None;
        } else if !visible {
            tx.wake_after(Duration::from_millis(50));
        }
    }
    let menu_moving = s.menu_moving();
    if menu_moving {
        if !visible {
            tx.wake_after(Duration::from_millis(50));
        }
        changed = true;
    }
    if s.player.loading
        && !s.show_play_loader()
        && let Some(at) = s.loading_since
    {
        let left = (0.28 - (s.now - at)).max(0.01);
        tx.wake_after(Duration::from_secs_f64(left));
    }
    s.ui_animating = visible && (splash_moving || menu_moving || s.scroll_restore.is_some());

    let fx_on = visible && fx::wants_tick();
    let bugs_on = visible && s.bugs_alive();
    let wiping_now = visible && s.np_open && s.np_panel() == NpTab::Lyrics && (ui::np::wiping(s) || ui::np::counting(s));
    let want_bugs = usize::from(s.settings.butterfly_count.clamp(1, 10));
    if bugs_on && (s.swarm.seed != s.home_seed || s.swarm.bugs.len() != want_bugs) {
        s.swarm = butterflies::Swarm::new(s.home_seed, want_bugs);
        s.bugs_at = s.now;
        changed = true;
    }
    if wiping_now {
        if resizing {
            tx.wake_after(Duration::from_millis(50));
        } else {
            const LYRIC_STEP: f64 = 1.0 / 60.0;
            if s.now >= s.lyric_next {
                use std::sync::atomic::{AtomicU64, Ordering};
                static LAST_LYRIC_SIG: AtomicU64 = AtomicU64::new(u64::MAX);
                if let Some(sig) = ui::np::wiping_key(s)
                    && LAST_LYRIC_SIG.swap(sig, Ordering::Relaxed) != sig
                {
                    changed = true;
                }
                s.lyric_next = if s.lyric_next > 0.0 && s.now - s.lyric_next < LYRIC_STEP { s.lyric_next + LYRIC_STEP } else { s.now + LYRIC_STEP };
            }
            if !s.ui_animating {
                tx.wake_after(Duration::from_secs_f64((s.lyric_next - s.now).max(0.004)));
            }
        }
    } else {
        s.lyric_next = 0.0;
    }
    if fx_on || bugs_on {
        if resizing {
            tx.wake_after(Duration::from_millis(50));
        } else if s.now >= s.fx_next {
            let bug_dt = (s.now - s.bugs_at).clamp(0.0, 0.1) as f32;
            s.bugs_at = s.now;
            let mut bug_wait = None;
            if bugs_on {
                let scroll = super::page_scroll("home").map_or(0.0, |p| p[0]);
                let geom = s.bug_geom.borrow();
                bug_wait = s.swarm.step(s.now, bug_dt, &geom, scroll);
            }
            if uncapped {
                s.fx_next = s.now;
                if !s.ui_animating && !fx_on {
                    let wait = bug_wait.unwrap_or(Duration::from_millis(1));
                    tx.wake_after(wait);
                }
            } else {
                let wait = if fx_on { Duration::from_secs_f64(fx_step) } else { bug_wait.map_or(Duration::from_secs_f64(fx_step), |d| d.max(Duration::from_secs_f64(fx_step))) };
                s.fx_next = if fx_on && s.fx_next > 0.0 && s.now - s.fx_next < fx_step { s.fx_next + fx_step } else { s.now + wait.as_secs_f64() };
                if !s.ui_animating {
                    tx.wake_after(Duration::from_secs_f64((s.fx_next - s.now).max(0.001)));
                    if fx_on && !changed {
                        s.fx_phase = !s.fx_phase;
                        s.fx_pulse.set([0.0, if s.fx_phase { 1.0 } else { 0.0 }]);
                    }
                }
            }
        } else if !s.ui_animating && !uncapped {
            tx.wake_after(Duration::from_secs_f64((s.fx_next - s.now).max(0.001)));
        }
    }

    if s.np_open && s.np_panel() == NpTab::Queue && !s.player.queue.is_empty() {
        let cur = s.player.index.unwrap_or(0);
        if s.queue_placed != Some(cur) {
            let y = ui::np::queue_offset(cur);
            if s.queue_placed.is_none() {
                if let Some([offset, max]) = super::page_scroll("np-queue") {
                    let target = y.min(max);
                    if (offset - target).abs() >= 1.0 {
                        tx.scroll_to_instant("np-queue", 0.0, target);
                    }
                    s.queue_placed = Some(cur);
                    changed = true;
                } else if s.np.t > 0.02 {
                    tx.scroll_to_instant("np-queue", 0.0, y);
                    changed = true;
                }
            } else {
                if !s.settings.reduce_motion {
                    tx.animated();
                }
                tx.scroll_to_with("np-queue", 0.0, y, theme::SLIDE);
                s.queue_passing = Some(s.now + 0.26);
                s.queue_placed = Some(cur);
                changed = true;
            }
        }
    } else {
        if s.queue_placed.is_some() {
            super::clear_scroll("np-queue");
        }
        s.queue_placed = None;
    }

    let showing = s.np_open && s.np_panel() == NpTab::Lyrics && s.current().is_some();
    if showing != s.lyrics_showing {
        s.lyrics_showing = showing;
        s.lyrics.user_scroll_at = None;
        if showing {
            s.lyrics_opened_at = s.now;
            s.lyrics_snap = 2;
            s.scroll_lyrics = true;
            changed = true;
        } else {
            s.lyrics_snap = 0;
        }
    }
    if showing && s.lyrics_snap > 0 {
        s.lyrics.user_scroll_at = None;
        s.scroll_lyrics = false;
        s.lyrics_snap -= 1;
        let counted = matches!(&s.lyrics.lyrics, Load::Ready(l) if ui::np::count_start(l).is_some());
        let target = match s.lyrics.active {
            Some(i) => format!("ly-{i}"),
            None if counted => "ly-note".to_owned(),
            None => "ly-0".to_owned(),
        };
        tx.scroll_center_in_instant("np-lyrics", target);
        if s.lyrics_snap > 0 {
            tx.wake_after(Duration::from_millis(16));
        }
    } else if showing && let Some(at) = s.lyrics.user_scroll_at {
        let elapsed = s.now - at;
        if elapsed >= 3.5 {
            s.lyrics.user_scroll_at = None;
            s.scroll_lyrics = true;
            changed = true;
        } else {
            tx.wake_after(Duration::from_secs_f64((3.5 - elapsed).max(0.05)));
        }
    }
    if showing && s.lyrics_snap == 0 && s.scroll_lyrics && s.lyrics.user_scroll_at.is_none() {
        s.scroll_lyrics = false;
        let counted = matches!(&s.lyrics.lyrics, Load::Ready(l) if ui::np::count_start(l).is_some());
        let target = match s.lyrics.active {
            Some(i) => format!("ly-{i}"),
            None if counted => "ly-note".to_owned(),
            None => "ly-0".to_owned(),
        };
        if !s.settings.reduce_motion && s.np.t >= 0.99 {
            tx.animated();
        }
        tx.scroll_center_in("np-lyrics", target);
    }

    if s.focus_search {
        s.focus_search = false;
        if s.page == Page::Search {
            tx.focus("search-input", false);
        }
    }
    changed
}

pub fn on_focus(s: &mut State, focused: bool, tx: &mut Tx) {
    s.window_focused = focused;
    s.on_update_focus(focused);
    if !focused {
        return;
    }
    s.fx_next = 0.0;
    s.lyric_next = 0.0;
    s.sync_lives();
    if s.session == Session::Live && !s.player.playing && !s.player.loading && s.now - s.ynison_pulled_at >= 15.0 {
        s.pull_ynison(false);
    }
    tx.wake_after(Duration::from_millis(1));
}

pub fn on_visibility(s: &mut State, visible: bool, tx: &mut Tx) {
    s.window_visible = visible;
    if visible {
        if s.player.playing
            && let Some(e) = &s.player.engine
        {
            e.ensure_output();
        }
        s.fx_next = 0.0;
        s.sync_lives();
        tx.wake_after(Duration::from_millis(1));
    }
}

pub fn on_power(s: &mut State, event: rune::PowerEvent, tx: &mut Tx) {
    match event {
        rune::PowerEvent::WillSleep | rune::PowerEvent::ScreenLocked | rune::PowerEvent::SessionInactive => {
            s.system_sleeping = true;
        }
        rune::PowerEvent::DidWake { .. } | rune::PowerEvent::ScreenUnlocked | rune::PowerEvent::SessionActive => {
            s.system_sleeping = false;
            if s.player.playing
                && let Some(e) = &s.player.engine
            {
                e.ensure_output();
            }
            s.fx_next = 0.0;
            s.sync_lives();
            tx.wake_after(Duration::from_millis(1));
        }
        _ => {}
    }
}

pub fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    if let Some(act) = s.rebind {
        return s.record_key(act, ev, tx);
    }
    #[cfg(not(target_os = "android"))]
    if (ev.mods.ctrl || ev.mods.cmd) && !ev.mods.alt {
        let key_ch = match &ev.key {
            Key::Command(c) => Some(*c),
            Key::Text(t) => t.chars().next().filter(|_| t.chars().count() == 1),
            _ => None,
        };
        let next = match key_ch {
            Some('=' | '+') => Some(s.settings.ui_scale.step(1)),
            Some('-' | '_') => Some(s.settings.ui_scale.step(-1)),
            Some('0') => Some(crate::store::UiScale::S100),
            _ => None,
        };
        if let Some(scale) = next {
            if s.settings.ui_scale != scale {
                s.settings.ui_scale = scale;
                s.mark_settings_dirty();
            }
            return true;
        }
    }
    let typing = tx.text_focused();
    if s.lightbox_open {
        match ev.key {
            Key::Escape => {
                s.close_lightbox();
                return true;
            }
            Key::Left => {
                s.lightbox_step(-1);
                return true;
            }
            Key::Right => {
                s.lightbox_step(1);
                return true;
            }
            _ => {}
        }
    }
    if matches!(ev.key, Key::Escape) {
        return s.step_back(typing);
    }
    if s.session == Session::LoggedOut {
        return false;
    }
    s.answer_key(ev, tx, typing)
}

fn startup_report(tx: &mut Tx) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.load(Ordering::Relaxed) {
        return;
    }
    let Ok(mode) = std::env::var("GLINT_STARTUP") else {
        DONE.store(true, Ordering::Relaxed);
        return;
    };
    let marks = rune::marks::marks();
    let Some(start) = marks.iter().find(|(n, _)| *n == "glint.main").map(|(_, t)| *t) else { return };
    if !marks.iter().any(|(n, _)| *n == "frame.first.presented") {
        tx.wake_after(Duration::from_millis(1));
        return;
    }
    DONE.store(true, Ordering::Relaxed);
    for (name, at) in &marks {
        eprintln!("{:>8.1} ms  {name}", at.duration_since(start).as_secs_f64() * 1000.0);
    }
    for (name, v) in rune::marks::metrics() {
        eprintln!("{v:>12}  {name}");
    }
    if mode == "exit" {
        tx.quit();
    }
}
