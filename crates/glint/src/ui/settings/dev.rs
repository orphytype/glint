use rune::{El, row};

use super::{figure, group, is_desktop_ui, item, item_responsive, segmented, toggle};
use crate::app::{State, ToastAction, ToastGroup, ToastKind};
use crate::i18n::{Lang, S};
use crate::store::PlayerLayout;
use crate::ui::kit;

fn dev_build_label() -> String {
    let profile = if cfg!(debug_assertions) { "debug" } else { "release" };
    match option_env!("GLINT_DEV_SHA").filter(|s| !s.is_empty()) {
        Some(sha) => format!("v{}-dev ({sha}) · {profile}", env!("CARGO_PKG_VERSION")),
        None => format!("v{}-dev · {profile}", env!("CARGO_PKG_VERSION")),
    }
}

pub(super) fn dev(s: &State, k: &rune_kit::Kit) -> Vec<El> {
    let lang = s.lang;

    let (pyrs, pyr_bytes, ubufs) = crate::fx::gpu_stats();
    let pyr_mb = pyr_bytes as f64 / (1024.0 * 1024.0);
    let gpu_line = match lang {
        Lang::Ru => format!("{pyrs} пир. · {pyr_mb:.1} МБ · {ubufs} U"),
        Lang::En => format!("{pyrs} pyr · {pyr_mb:.1} MB · {ubufs} U"),
    };
    let session_line = match lang {
        Lang::Ru => format!("{} в очереди · {} скачано", s.player.queue.len(), s.downloads.len()),
        Lang::En => format!("{} queued · {} downloaded", s.player.queue.len(), s.downloads.len()),
    };

    let fps_toggle = toggle(k, s.settings.show_fps, S::ShowFps.get(lang), |s| {
        s.settings.show_fps = !s.settings.show_fps;
        crate::fx::reset_fps();
        s.fps_disp = (0, 0);
        s.lives.fps_hud.set("— FPS");
        s.mark_settings_dirty();
    });
    let runtime_actions = row()
        .gap(8.0)
        .items_center()
        .child(kit::btn_small("dev-fps-reset", S::DevResetFps.get(lang), None).on_press(|s: &mut State| {
            crate::fx::reset_fps();
            s.fps_disp = (0, 0);
            s.lives.fps_hud.set("— FPS");
        }))
        .child(kit::btn_small("dev-trim-mem", S::DevTrimMemory.get(lang), None).on_press(|s: &mut State, tx: &mut rune::Tx| {
            s.trim_memory_pressure(tx);
            let _ = crate::diag_log::trim_working_set_if_above(0);
            let msg = s.tr(S::DevTrimMemoryDone);
            s.toast(msg);
        }));

    let wave_style = segmented(k, &[S::WaveStyleGlass.get(lang), S::WaveStyleClassic.get(lang)], usize::from(s.settings.wave_look.form.min(1)), move |s, i| {
        s.settings.wave_look.form = i.min(1) as u8;
        s.mark_settings_dirty();
    });
    let snow_btns = row()
        .gap(8.0)
        .items_center()
        .child(kit::btn_small("dev-blizzard", S::DevBlizzard.get(lang), None).on_press(|s: &mut State| {
            s.close_settings();
            if !s.settings.winter_fx {
                s.settings.winter_fx = true;
                s.mark_settings_dirty();
            }
            s.blizzard_at = s.now;
            crate::fx::trigger_snow_blizzard();
        }))
        .child(kit::btn_small("dev-snow-add", S::DevAddSnow.get(lang), None).on_press(|_s: &mut State| {
            crate::fx::add_snow_minutes(5.0);
        }))
        .child(kit::btn_small("dev-snow-clear", S::ClearSnow.get(lang), None).on_press(|_s: &mut State| {
            crate::fx::trigger_snow_clear();
        }));

    let mut play_rows = Vec::new();
    if is_desktop_ui() {
        let layouts = [PlayerLayout::Focus, PlayerLayout::Standard];
        let layout_ctrl = segmented(
            k,
            &[S::PlayerLayoutStandard.get(lang), S::PlayerLayoutClassic.get(lang)],
            layouts.iter().position(|l| *l == s.settings.player_layout).unwrap_or(0),
            move |s, i| {
                s.settings.player_layout = layouts[i];
                s.mark_settings_dirty();
            },
        );
        play_rows.push(item_responsive(S::PlayerLayout.get(lang), None, layout_ctrl));
    }
    play_rows.push(item_responsive(S::WaveStyle.get(lang), None, wave_style));
    play_rows.push(item_responsive(S::DevSnowActions.get(lang), None, snow_btns));
    play_rows.push(item(
        "Design Board (Liquid Glass v2)",
        Some("Interactive preview of the redesigned rune-kit and Liquid Glass components."),
        kit::btn_small("dev-open-design-board", "Open board", None).on_press(|s: &mut State| {
            s.close_settings();
            s.go(crate::app::Page::DesignBoard);
        }),
    ));

    let force_holiday = toggle(k, crate::app::dev_force_holiday(), S::DevForceHoliday.get(lang), |s| {
        let next = !crate::app::dev_force_holiday();
        crate::app::set_dev_force_holiday(next);
        if next && !s.settings.winter_fx {
            s.settings.winter_fx = true;
            s.mark_settings_dirty();
        }
    });

    let ny_year = crate::core::calendar::upcoming_new_year();
    let ny_next = ny_year.saturating_add(1);
    let ny_pre_lbl = format!("{ny_year} ({})", S::DevNyBefore.get(lang));
    let ny_post_lbl = format!("{ny_year} ({})", S::DevNyAfter.get(lang));
    let ny_next_lbl = format!("{ny_next}");
    let ny_btns = row()
        .gap(8.0)
        .items_center()
        .child(kit::btn_small("dev-ny-pre", &ny_pre_lbl, None).on_press(move |s: &mut State| {
            s.close_settings();
            s.open_new_year_greeting_phase(Some(ny_year), Some(false));
        }))
        .child(kit::btn_small("dev-ny-post", &ny_post_lbl, None).on_press(move |s: &mut State| {
            s.close_settings();
            s.open_new_year_greeting_phase(Some(ny_year), Some(true));
        }))
        .child(kit::btn_small("dev-ny-next", &ny_next_lbl, None).on_press(move |s: &mut State| {
            s.close_settings();
            s.open_new_year_greeting_phase(Some(ny_next), Some(false));
        }));

    let reset_ny = kit::btn_small("dev-ny-reset", S::ResetFolder.get(lang), None).on_press(|s: &mut State| {
        s.settings.new_year_greeted = 0;
        s.settings.new_year_upcoming_greeted = 0;
        s.settings.winter_fx_season = 0;
        s.mark_settings_dirty();
        let msg = s.tr(S::DevResetDone);
        s.toast(msg);
    });

    let splash_btns = row()
        .gap(8.0)
        .items_center()
        .child(kit::btn_small("dev-splash-holiday", S::DevSplashHoliday.get(lang), None).on_press(|s: &mut State| {
            crate::ui::splash::dev_replay(s, true);
        }))
        .child(kit::btn_small("dev-splash-normal", S::DevSplashNormal.get(lang), None).on_press(|s: &mut State| {
            crate::ui::splash::dev_replay(s, false);
        }));

    let toast_btns = row()
        .gap(8.0)
        .items_center()
        .child(kit::btn_small("dev-toast-dislike", S::DevToastDislike.get(lang), None).on_press(|s: &mut State| {
            let track = s.current().cloned().unwrap_or_else(|| glint_core::api::Track {
                id: "dev-track".into(),
                real_id: None,
                title: "Dev Test Track".into(),
                version: None,
                artists: Vec::new(),
                albums: Vec::new(),
                duration_ms: Some(180_000),
                cover_uri: None,
                og_image: None,
                available: Some(true),
                content_warning: None,
                lyrics_info: None,
                r128: None,
                track_parameters: None,
            });
            let msg = s.tr(S::Disliked);
            s.toast_with_action(msg, ToastKind::Dislike, ToastAction::UndoDislike(Box::new(track)));
        }))
        .child(kit::btn_small("dev-toast-info", S::DevToastInfo.get(lang), None).on_press(|s: &mut State| {
            let msg = s.tr(S::UpdateChecking);
            s.toast_loading_in(ToastGroup::Update, msg);
        }))
        .child(kit::btn_small("dev-toast-ok", S::DevToastSuccess.get(lang), None).on_press(|s: &mut State| {
            let msg = s.tr(S::UpToDate);
            s.toast_success_in(ToastGroup::Update, msg);
        }))
        .child(kit::btn_small("dev-toast-err", S::DevToastError.get(lang), None).on_press(|s: &mut State| {
            let msg = s.tr(S::UpdateFailed);
            s.toast_error_in(ToastGroup::Update, msg);
        }));

    let mock_idx = match &s.update {
        crate::update::Ui::Available(_) => 1,
        crate::update::Ui::Ready(_) => 2,
        _ => 0,
    };
    let mock_update = segmented(k, &[S::DevUpdateOff.get(lang), S::DevUpdateAvail.get(lang), S::DevUpdateReady.get(lang)], mock_idx, |s, i| {
        let info = glint_update::ReleaseInfo {
            version: format!("{}-dev", env!("CARGO_PKG_VERSION")),
            page_url: format!("https://github.com/orphytype/glint/releases/tag/v{}", env!("CARGO_PKG_VERSION")),
            notes: "Dev test update notification.".into(),
        };
        s.update = match i {
            1 => crate::update::Ui::Available(info),
            2 => crate::update::Ui::Ready(info),
            _ => crate::update::Ui::Idle,
        };
    });

    vec![
        group(
            "set-g-dev-runtime",
            Some(S::DevRuntime.get(lang)),
            vec![
                item(S::DevBuildInfo.get(lang), None, figure(dev_build_label())),
                item(S::DevGpuInfo.get(lang), None, figure(gpu_line)),
                item(S::DevSessionInfo.get(lang), None, figure(session_line)),
                item(S::ShowFps.get(lang), None, fps_toggle),
                item_responsive(S::Diagnostics.get(lang), None, runtime_actions),
            ],
            None,
        ),
        group("set-g-dev-playground", Some(S::DevPlayground.get(lang)), play_rows, None),
        group(
            "set-g-dev-seasonal",
            Some(S::DevSeasonal.get(lang)),
            vec![
                item(S::DevForceHoliday.get(lang), Some(S::DevForceHolidayNote.get(lang)), force_holiday),
                item_responsive(S::DevNewYearCard.get(lang), None, ny_btns),
                item(S::DevNewYearReset.get(lang), None, reset_ny),
                item_responsive(S::DevSplash.get(lang), None, splash_btns),
            ],
            None,
        ),
        group(
            "set-g-dev-states",
            Some(S::DevToasts.get(lang)),
            vec![item_responsive(S::DevToasts.get(lang), None, toast_btns), item_responsive(S::DevUpdateMock.get(lang), Some(S::DevUpdateMockNote.get(lang)), mock_update)],
            None,
        ),
    ]
}
