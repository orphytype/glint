mod brand;
mod core;
mod graphics;
mod media;
mod network;
mod platform;
mod playback;
mod state;
#[cfg(feature = "tooling")]
mod tooling;
mod ui;

pub(crate) use brand::{mark as brand_mark, theme, wordmark};
pub(crate) use core::{autostart, diagnostics as diag_log, haptics as haptic, i18n, keys, updater as update};
pub(crate) use glint_core::censor as fkcensor;
#[cfg(feature = "tooling")]
pub(crate) use glint_core::fixtures;
pub(crate) use glint_core::fuzzy as fuzzy_match;
pub(crate) use glint_core::genre;
pub(crate) use glint_core::palette;
pub(crate) use glint_core::storage as store;
pub(crate) use glint_core::tags as audio_tags;
pub(crate) use graphics as fx;
pub(crate) use media::{artwork as art, playlists};
pub(crate) use network as net;
pub(crate) use playback as player;
pub(crate) use state as app;
#[cfg(feature = "tooling")]
pub(crate) use tooling::scenes;

#[cfg(feature = "diag")]
#[global_allocator]
static ALLOC: procwatch::alloc::Counting = procwatch::alloc::Counting::system();

use std::sync::Arc;

use rune::Tx;
use state::{State, lifecycle};
use store::Store;

struct RuneCredentials;

impl store::CredentialStore for RuneCredentials {
    fn read(&self, service: &str) -> Option<Vec<u8>> {
        rune::credentials::Credentials::system().read(service).ok().flatten().map(|c| c.secret().to_vec())
    }

    fn write(&self, service: &str, account: &str, secret: &[u8]) -> bool {
        rune::credentials::Credentials::system().write(service, account, secret).is_ok()
    }

    fn delete(&self, service: &str) -> bool {
        rune::credentials::Credentials::system().delete(service).is_ok()
    }
}

fn open_store() -> Store {
    #[cfg(target_os = "android")]
    if let Some(d) = rune::dirs::AppDirs::new("glint") {
        return Store::open_at(d.config(), d.cache(), false);
    }
    Store::open()
}

#[allow(dead_code)]
const INSTANCE_ID: &str = "io.github.orphytype.glint";

const VERSION_BANNER: &str = concat!("Glint ", env!("CARGO_PKG_VERSION"));

pub(crate) static APP_FONTS: &[&[u8]] =
    &[include_bytes!("../assets/fonts/Onest[wght].ttf"), include_bytes!("../assets/fonts/Cormorant[wght].ttf"), include_bytes!("../assets/fonts/Cormorant-Italic[wght].ttf")];

pub fn start() {
    rune::marks::mark("glint.main");
    #[cfg(windows)]
    platform::attach_parent_console();
    store::set_credential_store(Arc::new(RuneCredentials));
    glint_update::handle_apply_cli(|| open_store().updates_dir());
    let headless = app::is_headless();
    let mut store = if headless { Store::none() } else { open_store() };
    if !headless {
        rune::handoff::Handoff::new().stage_warm_banner(VERSION_BANNER).cache_dir_opt(store.cache_root()).init();
    }
    if matches!(std::env::args().nth(1).as_deref(), Some("--version" | "-V")) {
        println!("{VERSION_BANNER}");
        return;
    }
    #[cfg(not(target_os = "android"))]
    if !headless && std::env::var_os("GLINT_DATA_DIR").is_none() && !rune::single_instance(INSTANCE_ID) {
        return;
    }
    rune::set_gpu_memory_policy(rune::GpuMemoryPolicy::Manual { block_size: (4 << 20)..(4 << 20) });
    rune::prewarm_gpu();
    let mut settings = store.load();
    keys::sanitize(&mut settings.keys);
    if !headless {
        #[cfg(windows)]
        platform::set_app_id();
        platform::sync_seasonal_icon(settings.seasonal_icon);
    }
    fx::set_fps_cap(settings.fps_cap);
    fx::set_shader_fps(settings.shader_fps);
    fx::set_shader_quality(settings.shader_quality);
    if !headless {
        store.apply_cache_override(settings.custom_cache_dir.as_deref());
    }
    if !headless {
        let stream_dir = store.cache_root().map(|r| r.join("stream"));
        if let Some(dir) = &stream_dir {
            glint_core::audio::set_stream_dir(dir.clone());
        }
        diag_log::init(store.logs_dir(), settings.logging);
    }
    let initial_size = if cfg!(target_os = "android") { (390.0, 844.0) } else { (1320.0, 820.0) };
    let spec = rune::AppSpec {
        min_size: if cfg!(target_os = "android") { None } else { Some((360.0, 560.0)) },
        #[cfg(feature = "tooling")]
        scenes: scenes::SCENES,
        fonts: APP_FONTS,
        families: ("Onest", "IBM Plex Mono"),
        poll: Some(lifecycle::poll),
        on_key: Some(lifecycle::on_key),
        ..rune::AppSpec::new("Glint", initial_size, || State::new(None, Store::none(), store::Settings::default(), true), ui::view)
    };
    let saved = (!headless).then(|| store.load_window()).flatten();
    let auto_hide = !headless && settings.autostart && settings.autostart_hidden && settings.show_tray;
    let hidden = auto_hide && autostart::started_at_login();
    let mut app = rune::App::new(spec)
        .app_id("glint")
        .prewarm_effects(rune::PrewarmEffects::LAYER_BLUR | rune::PrewarmEffects::BACKDROP_BLUR)
        .offscreen_placement(rune::OffscreenPlacement::ClampToNearest)
        .ambient_fps(settings.fps_cap.hz())
        .unfocused_fps(30.0)
        .trim_heap_at_rest(true)
        .window_options(rune::WindowOptions::default().visible(!hidden));
    if auto_hide {
        app = app.windowless_at_login();
    }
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
    let mini_sub = rune::App::new(mini_spec).windowless().release_gpu_when_closed().ambient_fps(0.0).unfocused_fps(0.0).srgb_blend(true);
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
        .on_focus(lifecycle::on_focus)
        .on_visibility(lifecycle::on_visibility)
        .on_power(lifecycle::on_power)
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
    let pipe_cache_path = store.cache_root().map(|r| r.join(format!("pipelines-{}.bin", env!("CARGO_PKG_VERSION"))));
    let app = app.compositor(fx::Gfx::new(pipe_cache_path));
    let app = app
        .srgb_blend(true)
        .wheel_line(app::WHEEL_STEP)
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
            if s.mini_open {
                return;
            }
            if !s.keeps_running_when_closed() {
                tx.quit();
            } else if s.settings.mini_on_close && !s.mini_open {
                s.set_mini_player(true);
            } else {
                s.trim_hidden_memory();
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

#[cfg(target_os = "android")]
rune::android_main!(start);

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_io_github_orphytype_glint_GlintApp_nativeInitAndroidContext(env: *mut jni_sys::JNIEnv, _class: jni_sys::jobject, context: jni_sys::jobject) {
    platform::sys::android::init_android_context(env, context);
}
