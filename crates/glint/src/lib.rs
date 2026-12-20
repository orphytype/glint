//! Glint: a Yandex Music client on the RUNE UI framework.

mod app;
mod art;
mod audio_tags;
mod autostart;
mod backdrop;
mod brand_mark;
mod butterflies;
mod diag_log;
#[cfg(feature = "tooling")]
mod fixtures;
mod fkcensor;
mod fuzzy_match;
mod fx;
mod genre;
mod haptic;
mod i18n;
mod keys;
mod net;
mod palette;
mod platform;
mod player;
mod playlists;
#[cfg(feature = "tooling")]
mod scenes;
mod store;
mod theme;
mod ui;
mod update;
mod wordmark;

#[cfg(feature = "diag")]
#[global_allocator]
static ALLOC: procwatch::alloc::Counting = procwatch::alloc::Counting::system();

use std::time::Duration;

use rune::{Key, KeyEvent, Tx};

use app::{Load, NpTab, Page, State};
use store::Store;

/// Names the running Glint to a later launch (the pipe on Windows, the socket on Linux).
#[allow(dead_code)]
const INSTANCE_ID: &str = "io.github.orphytype.glint";

/// Single-line version banner printed by `--version` and verified by `rune-update`.
const VERSION_BANNER: &str = concat!("Glint ", env!("CARGO_PKG_VERSION"));

pub(crate) static APP_FONTS: &[&[u8]] = &[
    include_bytes!("../assets/fonts/Onest[wght].ttf"),
    include_bytes!("../assets/fonts/Commissioner[FLAR,VOLM,slnt,wght].ttf"),
    include_bytes!("../assets/fonts/Cormorant[wght].ttf"),
    include_bytes!("../assets/fonts/Cormorant-Italic[wght].ttf"),
    include_bytes!("../assets/fonts/MusticaPro-SemiBold.otf"),
];

pub fn start() {
    rune::marks::mark("glint.main");
    #[cfg(windows)]
    platform::attach_parent_console();
    // Intercept `--apply-update` (and Linux install/uninstall helpers) before single-instance
    // locking or GUI initialization.
    glint_update::handle_apply_cli(|| Store::open().updates_dir());
    let headless = app::is_headless();
    // Handle `--stage-warm` / `RUNE_STAGE_WARM=1 --version`, Windows PCA cleanup, leaving the
    // install directory so updates can rename it cleanly, readiness handshake, and launch-page
    // prefetching.
    let store = if headless { Store::none() } else { Store::open() };
    if !headless {
        rune::handoff::Handoff::new().stage_warm_banner(VERSION_BANNER).cache_dir_opt(store.cache_root()).init();
    }
    if matches!(std::env::args().nth(1).as_deref(), Some("--version" | "-V")) {
        println!("{VERSION_BANNER}");
        return;
    }
    // One Glint per person: a second launch asks the first to come forward (out of the tray, up
    // from behind other windows) and ends. A run with its own data folder is a test copy and is
    // left to run beside the real one.
    #[cfg(not(target_os = "android"))]
    if !headless && std::env::var_os("GLINT_DATA_DIR").is_none() && !rune::single_instance(INSTANCE_ID) {
        return;
    }
    #[cfg(not(target_os = "android"))]
    if !headless {
        #[cfg(windows)]
        platform::set_app_id();
        platform::set_window_icon();
    }
    let settings = store.load();
    rune::set_gpu_memory_policy(rune::GpuMemoryPolicy::Manual { block_size: (4 << 20)..(4 << 20) });
    rune::prewarm_gpu();
    if !headless {
        let stream_dir = store.cache_root().map(|r| r.join("stream"));
        if let Some(dir) = &stream_dir {
            ym_audio::set_stream_dir(dir.clone());
        }
        net::sweep_temp_streams(stream_dir);
        diag_log::init(store.logs_dir(), settings.logging);
    }
    let initial_size = if cfg!(target_os = "android") { (390.0, 844.0) } else { (1320.0, 820.0) };
    let spec = rune::AppSpec {
        min_size: if cfg!(target_os = "android") { None } else { Some((360.0, 560.0)) },
        #[cfg(feature = "tooling")]
        scenes: scenes::SCENES,
        fonts: APP_FONTS,
        families: ("Onest", "IBM Plex Mono"),
        poll: Some(poll),
        on_key: Some(on_key),
        ..rune::AppSpec::new("Glint", initial_size, || State::new(None, Store::none(), store::Settings::default(), true), ui::view)
    };
    let saved = (!headless).then(|| store.load_window()).flatten();
    // Started at login with "start in the tray" on: the window waits until the tray opens it.
    let hidden = !headless && autostart::started_at_login() && settings.autostart && settings.autostart_hidden && settings.show_tray;
    let mut app =
        rune::App::new(spec).app_id("glint").ambient_fps(120.0).unfocused_fps(30.0).trim_heap_at_rest(true).window_options(rune::WindowOptions::default().visible(!hidden));
    if let Some(w) = saved {
        app = app.window_placement(rune::WindowPlacement { position: w.position, content_size: w.size, scale: w.scale, maximized: w.maximized, ..Default::default() });
    } else if !headless {
        app = app.centered();
    }
    let mini_size = settings.mini_style.size();
    let mini_spec = rune::AppSpec {
        min_size: Some((0.0, 0.0)),
        fonts: APP_FONTS,
        families: ("Onest", "IBM Plex Mono"),
        on_key: Some(ui::mini::on_key),
        ..rune::AppSpec::new("Glint Mini", mini_size, ui::mini::MiniState::default, ui::mini::view)
    };
    let mini_sub = rune::App::new(mini_spec).windowless().release_gpu_when_closed().ambient_fps(120.0).unfocused_fps(30.0).srgb_blend(true);
    let (mini_handle, mini_win) = if !headless && !cfg!(target_os = "android") {
        let mut mini_opts =
            rune::WindowOptions::default().transparent(true).borderless(true).always_on_top(settings.mini_always_on_top).visible(false).resizable(false).min_size((0.0, 0.0));
        if let Some(pos) = settings.mini_pos {
            mini_opts = mini_opts.position(pos);
        }
        let (h, w) = app.window(rune::WindowSpec::from_app("mini", mini_sub).options(mini_opts));
        (Some(h), Some(w))
    } else {
        (None, None)
    };
    #[cfg(not(target_os = "android"))]
    let app = app.titlebar(rune::Titlebar::new(ui::kit::CAPTION_H));
    let app = app
        .on_window(platform::place::keep_window)
        .on_focus(on_focus)
        .on_visibility(on_visibility)
        .on_power(on_power)
        .on_network_change(|s: &mut State, status: rune::NetworkStatus, _tx: &mut Tx| s.on_network_change(status))
        .on_memory_warning(|s: &mut State, tx: &mut Tx| {
            s.trim_memory_pressure(tx);
            true
        })
        .on_active_trim(|s: &mut State, _tx: &mut Tx| {
            if !s.menu_moving() && !s.is_resizing() {
                s.trim_offscreen_covers();
            }
            false
        })
        .on_rest(|s: &mut State, _tx: &mut Tx| {
            s.trim_offscreen_covers();
            if s.now - s.ws_trimmed_at >= 15.0 && diag_log::trim_working_set_if_above(30 << 20) {
                s.ws_trimmed_at = s.now;
            }
            s.log_mem("rest");
            false
        });
    #[cfg(not(target_os = "android"))]
    let app = app.keep_running();
    let app = app.compositor(fx::Gfx::new());
    let app = app
        .srgb_blend(true)
        .wheel_line(app::WHEEL_STEP)
        // A hidden window holds no GPU memory: the tray and the mini player don't pay for it.
        .release_gpu_when_closed()
        .on_close(|s: &mut State, tx: &mut Tx| {
            if let Some(win) = &s.mini_win
                && let Some(p) = win.placement()
            {
                s.settings.mini_pos = Some(p.position);
            }
            s.save_settings_now();
            if s.ynison_dirty || s.player.playing {
                s.publish_ynison_async();
            }
            platform::place::save(&s.store);
            if let Some(app) = &s.app {
                s.remax = platform::place::hold(app);
            }
            fx::release_gpu();
            ui::splash::arm_reopen(s);
            s.trim_hidden_memory();
            // With the mini player open the app goes on in it.
            if s.mini_open {
                return;
            }
            if !s.keeps_running_when_closed() {
                tx.quit();
            } else if s.settings.mini_on_close && !s.mini_open {
                s.set_mini_player(true);
            }
        })
        .on_quit(|s: &mut State, _tx: &mut Tx| {
            diag_log::event("app", "quit");
            if let Some(win) = &s.mini_win
                && let Some(p) = win.placement()
            {
                s.settings.mini_pos = Some(p.position);
            }
            s.save_settings_now();
            s.publish_ynison_blocking();
            platform::place::save(&s.store);
            s.quitting_updater();
            s.shutdown_desktop();
            rune::release_instance();
        });
    let handle = app.handle();
    app.init(move || {
        let mut state = State::new(Some(handle), store, settings, headless);
        state.mini_app = mini_handle;
        state.mini_win = mini_win;
        if !headless {
            #[cfg(feature = "diag")]
            if let Ok(name) = std::env::var("GLINT_DIAG_SCENE")
                && let Some((_, apply)) = scenes::SCENES.iter().find(|(k, _)| *k == name)
            {
                apply(&mut state);
                state.player.sim_started = true;
            } else {
                state.boot();
            }
            #[cfg(not(feature = "diag"))]
            state.boot();
        }
        state
    })
    .run();
}

/// Runs at the start of every frame: advances the player and turns what it found into requests.
fn poll(s: &mut State, t: f64, tx: &mut Tx) -> bool {
    haptic::drain_to(tx);
    s.window_visible = s.headless || tx.window_visible();
    let was = s.track_mark();
    let mut changed = s.tick(t);
    changed |= s.poll_updater(tx);
    s.animate_if_moved(tx, &was);
    // The queue's headings come back once the tracks have passed them.
    if let Some(until) = s.queue_passing {
        if s.now >= until {
            s.queue_passing = None;
            changed = true;
        } else {
            tx.wake_after(Duration::from_secs_f64(until - s.now));
        }
    }
    // A setting found from the Settings search stays lit for a moment.
    if let Some((_, until)) = &s.settings_found {
        if s.now >= *until {
            s.settings_found = None;
            changed = true;
        } else {
            tx.wake_after(Duration::from_secs_f64(until - s.now));
        }
    }
    startup_report(tx);
    // The compositor tiers came up: rebuild the view with glass or shape slots as each finishes.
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
    // `shown` is false only when the window is explicitly hidden/closed to the tray; `visible`
    // is false whenever the window is hidden, minimized, occluded, or the screen is locked.
    let shown = s.headless || s.app.as_ref().is_none_or(rune::AppHandle::is_visible);
    let visible = s.active_screen();
    {
        use std::sync::atomic::{AtomicBool, Ordering};
        static WAS_SHOWN: AtomicBool = AtomicBool::new(true);
        if WAS_SHOWN.swap(shown, Ordering::Relaxed) && !shown {
            fx::release_gpu();
            ui::splash::arm_reopen(s);
            s.trim_hidden_memory();
        }
    }
    if !shown {
        fx::release_gpu();
    } else if s.remax
        && !s.headless
        && let Some(maximized) = platform::place::maximized()
    {
        s.remax = false;
        if !maximized {
            tx.toggle_maximized();
        }
    }
    // The launch screen moves every frame until it has faded out.
    let splash_moving = ui::splash::step(s);
    if splash_moving {
        if !visible {
            tx.wake_after(Duration::from_millis(50));
        }
        changed = true;
    } else if ui::splash::waiting(s) {
        // Started in the tray: the launch screen begins once the window is shown.
        tx.wake_after(Duration::from_millis(250));
    } else if ui::splash::awaiting_gpu(s) {
        // Short safety wake while the CPU splash hands over to the GPU so readiness is never missed.
        tx.wake_after(Duration::from_millis(120));
    }

    if s.desktop_pending() {
        tx.wake_after(Duration::from_secs_f64((platform::bridge::DESKTOP_AFTER_S - s.now).max(0.0) + 0.02));
    }
    // Schedule the next playback wake only as often as something actually needs it:
    // - visible & focused: 250 ms for crisp seek bar / clock updates
    // - visible & unfocused: 1000 ms (or 250 ms if Now Playing lyrics are open)
    // - hidden / minimized / occluded: 500 ms if the mini player is open, otherwise only at the
    //   next prefetch window, 15 s playback snapshot save, or sleep timer (`ym-audio` pushes
    //   track end/advance asynchronously via `app.update`).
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
    let dt = (s.now - s.prev_now).clamp(0.0, 0.05) as f32;
    // Cap compositor shaders and word-by-word lyrics at 90 Hz whenever the window is visible.
    let fx_step = fx::tick_step_s();
    let lyric_step: f64 = if s.window_focused { 1.0 / 120.0 } else { 1.0 / 30.0 };
    let resizing = s.is_resizing();
    if ui::take_hscroll_dirty() {
        changed = true;
    }
    // Rebuild the glass once the last size holds, even on a paused or otherwise idle page.
    if resizing {
        tx.wake_after(Duration::from_secs_f64(s.resize_settles_in()));
    } else if s.resized_at.replace(f64::NEG_INFINITY).is_finite() {
        changed = true;
    }
    // Restore a remembered scroll offset on back/forward, or snap back to the top when `y == 0.0`.
    if let Some((key, y, until)) = s.scroll_restore.as_ref() {
        let (y, late) = (*y, s.now > *until);
        let mut clear = late;
        match app::page_scroll(key) {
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
    // Menus, the open player, and the details sheet step on springs at full display refresh rate.
    let menu_moving = s.menu_moving();
    if menu_moving {
        if !visible {
            tx.wake_after(Duration::from_millis(50));
        }
        changed = true;
    }
    let _ = dt;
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
    if fx_on || bugs_on || wiping_now {
        if fx_on {
            fx::arm_tick();
        }
        if resizing {
            tx.wake_after(Duration::from_millis(50));
        } else if s.now >= s.fx_next {
            let bug_dt = (s.now - s.bugs_at).clamp(0.0, 0.1) as f32;
            s.bugs_at = s.now;
            let mut bug_wait = None;
            if bugs_on {
                let scroll = app::page_scroll("home").map_or(0.0, |p| p[0]);
                let geom = s.bug_geom.borrow();
                bug_wait = s.swarm.step(s.now, bug_dt, &geom, scroll);
            }
            if wiping_now {
                use std::sync::atomic::{AtomicU32, Ordering};
                static LAST_LYRIC_BUCKET: AtomicU32 = AtomicU32::new(u32::MAX);
                let div = if s.window_focused { 8 } else { 33 };
                let bucket = s.lyric_ms() / div;
                if LAST_LYRIC_BUCKET.swap(bucket, Ordering::Relaxed) != bucket || ui::np::counting(s) {
                    changed = true;
                }
            }
            let step = if wiping_now { lyric_step.min(fx_step) } else { fx_step };
            let wait = if fx_on || wiping_now { Duration::from_secs_f64(step) } else { bug_wait.map_or(Duration::from_secs_f64(step), |d| d.max(Duration::from_secs_f64(step))) };
            s.fx_next = if (fx_on || wiping_now) && s.fx_next > 0.0 && s.now - s.fx_next < step { s.fx_next + step } else { s.now + wait.as_secs_f64() };
            if !s.ui_animating {
                tx.wake_after(Duration::from_secs_f64((s.fx_next - s.now).max(1.0 / 120.0)));
                if fx_on && !changed {
                    s.fx_phase = !s.fx_phase;
                    s.fx_pulse.set([0.0, if s.fx_phase { 1.0 } else { 0.0 }]);
                }
            }
        } else if !s.ui_animating {
            tx.wake_after(Duration::from_secs_f64((s.fx_next - s.now).max(1.0 / 120.0)));
        }
    }

    // The queue opens with the track before the playing one at its top, and follows as another
    // track starts (gliding there; at once as it opens).
    if s.np_open && s.np_panel() == NpTab::Queue && !s.player.queue.is_empty() {
        let cur = s.player.index.unwrap_or(0);
        if s.queue_placed != Some(cur) {
            let y = ui::np::queue_offset(cur);
            if s.queue_placed.is_none() {
                tx.scroll_to_y("np-queue", y);
            } else {
                // On the rows' spring, so the headings hold still while the tracks pass them.
                if !s.settings.reduce_motion {
                    tx.animated();
                }
                tx.scroll_to_with("np-queue", 0.0, y, theme::SLIDE);
                s.queue_passing = Some(s.now + 0.26);
            }
            s.queue_placed = Some(cur);
            changed = true;
        }
    } else {
        s.queue_placed = None;
    }

    // Keep the lyric that is being sung in the middle of its panel, pausing auto-scroll for 4 s
    // whenever the user scrolls manually and smoothly returning focus once they stop.
    let showing = s.np_open && s.np_panel() == NpTab::Lyrics && s.current().is_some();
    if showing != s.lyrics_showing {
        s.lyrics_showing = showing;
        s.lyrics.user_scroll_at = None;
        if showing {
            s.scroll_lyrics = true;
        }
    }
    if showing && let Some(at) = s.lyrics.user_scroll_at {
        let elapsed = s.now - at;
        if elapsed >= 4.0 {
            s.lyrics.user_scroll_at = None;
            s.scroll_lyrics = true;
            changed = true;
        } else {
            tx.wake_after(Duration::from_secs_f64((4.0 - elapsed).max(0.05)));
        }
    }
    if showing && s.scroll_lyrics && s.lyrics.user_scroll_at.is_none() {
        s.scroll_lyrics = false;
        // Before the first line has started (a seek back to the intro, say) nothing is being sung
        // yet, and the list goes back to the top so the first line waits at its resting place.
        // With a count-in, the note above the lines is what waits there.
        let counted = matches!(&s.lyrics.lyrics, Load::Ready(l) if ui::np::count_start(l).is_some());
        let target = match s.lyrics.active {
            Some(i) => format!("ly-{i}"),
            None if counted => "ly-note".to_owned(),
            None => "ly-0".to_owned(),
        };
        // The clock moved the line, not a press, and RUNE lands such a change at once: ask for
        // the glide (unless motion is reduced).
        if !s.settings.reduce_motion {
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

/// Tracks window focus for background frame pacing, ambient pauses, and scheduled update checks.
fn on_focus(s: &mut State, focused: bool, tx: &mut Tx) {
    s.window_focused = focused;
    s.on_update_focus(focused);
    if !focused {
        return;
    }
    fx::disarm_tick();
    s.fx_next = 0.0;
    s.sync_lives();
    if s.session == app::Session::Live && !s.player.playing && !s.player.loading && s.now - s.ynison_pulled_at >= 15.0 {
        s.pull_ynison(false);
    }
    tx.wake_after(Duration::from_millis(16));
}

/// Pauses all visual ticks when the window is minimized, hidden, or occluded, and resumes cleanly
/// as soon as it comes back on screen.
fn on_visibility(s: &mut State, visible: bool, tx: &mut Tx) {
    s.window_visible = visible;
    if visible {
        fx::disarm_tick();
        s.fx_next = 0.0;
        s.sync_lives();
        tx.wake_after(Duration::from_millis(16));
    }
}

/// Suspends visual rendering while the system sleeps or the screen is locked.
fn on_power(s: &mut State, event: rune::PowerEvent, tx: &mut Tx) {
    match event {
        rune::PowerEvent::WillSleep | rune::PowerEvent::ScreenLocked | rune::PowerEvent::SessionInactive => {
            s.system_sleeping = true;
        }
        rune::PowerEvent::DidWake { .. } | rune::PowerEvent::ScreenUnlocked | rune::PowerEvent::SessionActive => {
            s.system_sleeping = false;
            fx::disarm_tick();
            s.fx_next = 0.0;
            s.sync_lives();
            tx.wake_after(Duration::from_millis(16));
        }
        _ => {}
    }
}

/// Shortcuts: keys no text field wants (`keys.rs` has what each one does).
fn on_key(s: &mut State, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // Settings is waiting for the new key of an action.
    if let Some(act) = s.rebind {
        return s.record_key(act, ev, tx);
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
        // A menu opened from Settings closes before Settings does.
        if s.popover_open && s.settings_open {
            s.close_popover();
            return true;
        }
        if s.settings_open {
            s.close_settings();
            return true;
        }
        if s.sheet_open {
            s.sheet_open = false;
            return true;
        }
        if s.popover_open {
            s.close_popover();
            return true;
        }
        if s.vol_open {
            s.close_volume();
            return true;
        }
        if s.tmenu_open {
            s.close_track_menu();
            return true;
        }
        if s.menu_open {
            s.menu_open = false;
            return true;
        }
        if s.np_open {
            if s.np_panel() != NpTab::Closed {
                s.set_np_tab(NpTab::Closed);
                return true;
            }
            s.set_np(false);
            return true;
        }
        if s.page == Page::Library && s.library.tab != app::LibTab::Overview && !typing {
            s.load_library_tab(app::LibTab::Overview);
            return true;
        }
        if !s.history.is_empty() && !typing {
            s.back();
            return true;
        }
        return false;
    }
    if s.session == app::Session::LoggedOut {
        return false;
    }
    s.answer_key(ev, tx, typing)
}

/// With `GLINT_STARTUP` set, prints how long each launch step took once the first frame is on
/// screen (from `main`), and with `GLINT_STARTUP=exit` quits there: the launch-time check.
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

#[cfg(target_os = "android")]
rune::android_main!(start);

/// Initializes `ndk-context` from `GlintApp.onCreate` so `cpal`/`rodio` can open Android AAudio streams.
///
/// # Safety
/// Called by ART via JNI with a valid `JNIEnv*` and Android `Application` `Context` object.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_io_github_orphytype_glint_GlintApp_nativeInitAndroidContext(env: *mut jni_sys::JNIEnv, _class: jni_sys::jobject, context: jni_sys::jobject) {
    use std::sync::Once;
    static INIT: Once = Once::new();
    INIT.call_once(|| {
        if env.is_null() || context.is_null() {
            return;
        }
        // SAFETY: `env` and `context` are valid JNI references passed by ART for this call.
        unsafe {
            let mut vm: *mut jni_sys::JavaVM = std::ptr::null_mut();
            let Some(get_vm) = (**env).GetJavaVM else { return };
            if get_vm(env, &mut vm) != jni_sys::JNI_OK || vm.is_null() {
                return;
            }
            let Some(new_global) = (**env).NewGlobalRef else { return };
            let global_ctx = new_global(env, context);
            if !global_ctx.is_null() {
                ndk_context::initialize_android_context(vm.cast(), global_ctx.cast());
            }
        }
    });
}
