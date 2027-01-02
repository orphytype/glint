use rune::{Align, Color, Cursor, El, Tx, col, icon, row};

use super::{figure, found_mark, group, is_desktop_ui, item, item_key, item_responsive, segmented, toggle};
use crate::app::State;
use crate::i18n::{Lang, S};
use crate::keys::{self, Act};
use crate::store::{FpsCap, ShaderFps, ShaderQuality, SnowDensity, SnowStyle, ThemeMode, UiScale, UiSoundLevel, UiSoundTheme};
use crate::theme::{self as th, veil};
use crate::ui::{
    design as ds, dock, icons,
    kit::{self, GlowPress as _, Hover as _, label},
};

fn account_card(s: &State) -> El {
    let lang = s.lang;
    let (name, login) = match &s.account {
        Some(a) => {
            let shown = if a.display_name.is_empty() { a.login.clone() } else { a.display_name.clone() };
            (shown, Some(a.login.clone()))
        }
        None => (String::new(), None),
    };
    let first = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
    let title = row().gap(8.0).items_center().child(label(name, ds::row_title(), th::text()).truncate().min_w(0.0));
    let mut info = col().grow(1.0).min_w(0.0).gap(2.5).child(title);
    if let Some(login) = login {
        let peek = s.id_peek;
        let shown = if peek { login } else { "•".repeat(login.chars().count().clamp(6, 10)) };
        info = info.child(
            label(shown, ds::row_sub(), if peek { th::text2() } else { th::text3() })
                .key("set-login")
                .truncate()
                .min_w(0.0)
                .cursor(Cursor::Default)
                .help(if peek { "" } else { S::IdHidden.get(lang) })
                .on_hover_change(|s: &mut State, on: bool, _tx: &mut Tx| s.id_peek = on),
        );
    }
    let mobile = kit::is_mobile();
    let sign_out = if mobile {
        let sh = ds::btn_sm_h();
        let sr = sh * 0.5;
        row()
            .key("set-signout")
            .role("button")
            .label(S::SignOutAccount.get(lang))
            .help(S::SignOutAccount.get(lang))
            .w(sh)
            .h(sh)
            .radius(sr)
            .continuous_corners()
            .center()
            .cursor(Cursor::Pointer)
            .fill(th::glass_fill())
            .hov(th::glass_hover())
            .glow_press(sr)
            .on_press(|s: &mut State| s.sign_out())
            .child(icon(&icons::SIGN_OUT, 16.0).color(th::text2()))
    } else {
        kit::btn_small("set-signout", S::SignOutAccount.get(lang), Some(&icons::SIGN_OUT)).on_press(|s: &mut State| s.sign_out())
    };
    let card_fill = if th::light() { th::rgba(0xffffff, 0.82) } else { th::rgba(0xffffff, 0.040) };
    let card_border = if th::light() { th::rgba(0x111118, 0.09) } else { th::rgba(0xffffff, 0.075) };
    row()
        .key("set-account")
        .w_full()
        .px(14.0)
        .py(if mobile { 14.0 } else { 12.0 })
        .gap(14.0)
        .radius(ds::card_r())
        .continuous_corners()
        .fill(card_fill)
        .border(0.5, card_border)
        .items_center()
        .children(found_mark("set-account"))
        .child(dock::account_picture(s, if mobile { 42.0 } else { 44.0 }, &first))
        .child(info)
        .child(sign_out)
}

fn sound_group(s: &State, k: &rune_kit::Kit) -> El {
    let lang = s.lang;
    let on = s.settings.ui_sounds;
    let sw = toggle(k, on, S::UiSounds.get(lang), |s| {
        s.settings.ui_sounds = !s.settings.ui_sounds;
        s.mark_settings_dirty();
        if s.settings.ui_sounds {
            glint_core::audio::ui_sfx::preview(s.settings.ui_sound_theme, s.settings.ui_sound_level, glint_core::audio::ui_sfx::Cue::Toggle);
        }
    });
    let mut rows = vec![item(S::UiSounds.get(lang), Some(S::UiSoundsHint.get(lang)), sw)];
    if on {
        let themes = [UiSoundTheme::Paper, UiSoundTheme::Glass, UiSoundTheme::Soft];
        let theme_ctrl = segmented(
            k,
            &[S::UiSoundPaper.get(lang), S::UiSoundGlass.get(lang), S::UiSoundSoft.get(lang)],
            themes.iter().position(|t| *t == s.settings.ui_sound_theme).unwrap_or(0),
            move |s, i| {
                s.settings.ui_sound_theme = themes[i];
                s.mark_settings_dirty();
                glint_core::audio::ui_sfx::preview(s.settings.ui_sound_theme, s.settings.ui_sound_level, glint_core::audio::ui_sfx::Cue::Success);
            },
        );
        let levels = [UiSoundLevel::Subtle, UiSoundLevel::Normal, UiSoundLevel::Strong];
        let level_ctrl = segmented(
            k,
            &[S::UiSoundSubtle.get(lang), S::UiSoundNormal.get(lang), S::UiSoundStrong.get(lang)],
            levels.iter().position(|l| *l == s.settings.ui_sound_level).unwrap_or(1),
            move |s, i| {
                s.settings.ui_sound_level = levels[i];
                s.mark_settings_dirty();
                glint_core::audio::ui_sfx::preview(s.settings.ui_sound_theme, s.settings.ui_sound_level, glint_core::audio::ui_sfx::Cue::Tap);
            },
        );
        let typing_sw = toggle(k, s.settings.ui_sound_typing, S::UiSoundTyping.get(lang), |s| {
            s.settings.ui_sound_typing = !s.settings.ui_sound_typing;
            s.mark_settings_dirty();
        });
        rows.push(item_responsive(S::UiSoundThemeLabel.get(lang), None, theme_ctrl));
        rows.push(item_responsive(S::UiSoundLevelLabel.get(lang), None, level_ctrl));
        rows.push(item(S::UiSoundTyping.get(lang), Some(S::UiSoundTypingHint.get(lang)), typing_sw));
    }
    group("set-ui-sfx", None, rows, None)
}

fn holiday_group(s: &State, k: &rune_kit::Kit) -> El {
    let lang = s.lang;
    let on = s.settings.winter_fx;

    let sw = toggle(k, on, S::HolidayMode.get(lang), |s| {
        s.settings.winter_fx = !s.settings.winter_fx;
        s.mark_settings_dirty();
    });

    let mut rows = vec![item(S::HolidayMode.get(lang), Some(S::HolidayModeHint.get(lang)), sw)];
    if on {
        let styles = [SnowStyle::Flakes, SnowStyle::Mixed, SnowStyle::Snow];
        let style_ctrl = segmented(
            k,
            &[S::SnowFlakes.get(lang), S::SnowMixed.get(lang), S::SnowDots.get(lang)],
            styles.iter().position(|m| *m == s.settings.snow_style).unwrap_or(0),
            move |s, i| {
                s.settings.snow_style = styles[i];
                s.mark_settings_dirty();
            },
        );
        let densities = [SnowDensity::Light, SnowDensity::Normal, SnowDensity::Heavy];
        let density_ctrl = segmented(
            k,
            &[S::SnowLight.get(lang), S::SnowNormal.get(lang), S::SnowHeavy.get(lang)],
            densities.iter().position(|m| *m == s.settings.snow_density).unwrap_or(1),
            move |s, i| {
                s.settings.snow_density = densities[i];
                s.mark_settings_dirty();
            },
        );
        rows.push(item_responsive(S::SnowStyleLabel.get(lang), None, style_ctrl));
        rows.push(item_responsive(S::SnowDensityLabel.get(lang), None, density_ctrl));
    }

    let _ = Align::Start;
    group("set-holiday", None, rows, None)
}

pub(super) fn general(s: &State, k: &rune_kit::Kit) -> Vec<El> {
    let lang = s.lang;
    let desktop = is_desktop_ui();

    let modes = [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System];
    let theme =
        segmented(k, &[S::ThemeDark.get(lang), S::ThemeLight.get(lang), S::ThemeSystem.get(lang)], modes.iter().position(|m| *m == s.settings.theme).unwrap_or(0), move |s, i| {
            s.settings.theme = modes[i];
            s.mark_settings_dirty();
        });
    let langs = [Lang::En, Lang::Ru];
    let language = segmented(k, &["English", "Русский"], langs.iter().position(|l| *l == s.lang).unwrap_or(0), move |s, i| s.set_lang(langs[i]));
    let ui_scale = segmented(k, &UiScale::LABELS, UiScale::ALL.iter().position(|v| *v == s.settings.ui_scale).unwrap_or(2), move |s, i| {
        s.settings.ui_scale = UiScale::ALL[i];
        s.mark_settings_dirty();
    });
    let wave_style = segmented(k, &[S::WaveStyleGlass.get(lang), S::WaveStyleClassic.get(lang)], usize::from(s.settings.wave_look.form.min(1)), move |s, i| {
        s.settings.wave_look.form = i.min(1) as u8;
        s.mark_settings_dirty();
    });
    let seasonal_icon = toggle(k, s.settings.seasonal_icon, S::SeasonalIcon.get(lang), |s| s.set_seasonal_icon(!s.settings.seasonal_icon));
    let motion = toggle(k, s.settings.reduce_motion, S::ReduceMotion.get(lang), |s| {
        s.settings.reduce_motion = !s.settings.reduce_motion;
        s.mark_settings_dirty();
    });

    let appearance_rows = vec![
        item_responsive(S::Theme.get(lang), None, theme),
        item_responsive(S::Language.get(lang), None, language),
        item_responsive(S::UiScale.get(lang), None, ui_scale),
        item_responsive(S::WaveStyle.get(lang), None, wave_style),
    ];
    let behavior_rows =
        vec![item(S::SeasonalIcon.get(lang), Some(S::SeasonalIconNote.get(lang)), seasonal_icon), item(S::ReduceMotion.get(lang), Some(S::ReduceMotionNote.get(lang)), motion)];

    let refresh_lbl = match crate::platform::sys::display_refresh_hz() {
        Some(hz) if hz != 60 && hz != 120 && lang == Lang::Ru => format!("{hz} Гц"),
        Some(hz) if hz != 60 && hz != 120 => format!("{hz} Hz"),
        _ => S::FpsLimitRefresh.get(lang).to_owned(),
    };
    let fps_caps = [FpsCap::Fps60, FpsCap::Fps120, FpsCap::Refresh];
    let fps_labels = ["60", "120", refresh_lbl.as_str()];
    let fps_ctl = segmented(k, &fps_labels, fps_caps.iter().position(|c| *c == s.settings.fps_cap).unwrap_or(2), move |s, i| {
        let cap = fps_caps[i];
        s.settings.fps_cap = cap;
        crate::fx::set_fps_cap(cap);
        s.fx_next = 0.0;
        s.mark_settings_dirty();
    });

    let shader_fps_opts = [ShaderFps::Fps30, ShaderFps::Fps60];
    let shader_fps_labels = ["30", "60"];
    let shader_fps_ctl = segmented(k, &shader_fps_labels, shader_fps_opts.iter().position(|c| *c == s.settings.shader_fps).unwrap_or(1), move |s, i| {
        let cap = shader_fps_opts[i];
        s.settings.shader_fps = cap;
        crate::fx::set_shader_fps(cap);
        s.fx_next = 0.0;
        s.mark_settings_dirty();
    });

    let qualities = [ShaderQuality::Low, ShaderQuality::Medium, ShaderQuality::High];
    let quality_labels = [S::QualityLow.get(lang), S::QualityMedium.get(lang), S::QualityHigh.get(lang)];
    let quality_ctl = segmented(k, &quality_labels, qualities.iter().position(|q| *q == s.settings.shader_quality).unwrap_or(2), move |s, i| {
        let q = qualities[i];
        s.settings.shader_quality = q;
        crate::fx::set_shader_quality(q);
        s.mark_settings_dirty();
    });

    let perf_rows = vec![
        item_responsive(S::FpsLimit.get(lang), None, fps_ctl),
        item_responsive(S::ShaderFps.get(lang), None, shader_fps_ctl),
        item_responsive(S::ShaderQuality.get(lang), None, quality_ctl),
    ];

    let offline = toggle(k, s.settings.offline_mode, S::OfflineMode.get(lang), |s| s.set_offline_mode(!s.settings.offline_mode));

    let behavior_title = if lang == Lang::Ru { "Интерфейс и ощущения" } else { "Experience" };
    let mut groups = vec![
        account_card(s),
        group("set-appearance", Some(S::SetAppearance.get(lang)), appearance_rows, None),
        group("set-behavior", Some(behavior_title), behavior_rows, None),
        sound_group(s, k),
        group("set-performance", Some(S::SetPerformance.get(lang)), perf_rows, None),
    ];
    if crate::app::is_holiday_season() {
        groups.push(holiday_group(s, k));
    }

    if desktop {
        let rpc = toggle(k, s.settings.discord_rpc, S::DiscordRpc.get(lang), |s| s.set_discord_rpc(!s.settings.discord_rpc));
        let tray = s.settings.show_tray;
        let auto = s.settings.autostart;
        let mut sys_rows = vec![
            item(S::OfflineMode.get(lang), Some(S::OfflineModeNote.get(lang)), offline),
            item(S::DiscordRpc.get(lang), Some(S::DiscordRpcNote.get(lang)), rpc),
            item(S::Autostart.get(lang), None, toggle(k, auto, S::Autostart.get(lang), |s| s.set_autostart(!s.settings.autostart))),
        ];
        if auto && tray {
            sys_rows.push(item(
                S::AutostartHidden.get(lang),
                None,
                toggle(k, s.settings.autostart_hidden, S::AutostartHidden.get(lang), |s| {
                    s.settings.autostart_hidden = !s.settings.autostart_hidden;
                    s.mark_settings_dirty();
                }),
            ));
        }
        sys_rows.push(item(S::TrayIcon.get(lang), None, toggle(k, tray, S::TrayIcon.get(lang), |s| s.set_show_tray(!s.settings.show_tray))));
        if tray {
            sys_rows.push(item(S::CloseToTray.get(lang), None, toggle(k, s.settings.close_to_tray, S::CloseToTray.get(lang), |s| s.set_close_to_tray(!s.settings.close_to_tray))));
        }
        groups.push(group("set-system", Some(S::SetSystemAndSync.get(lang)), sys_rows, None));
    } else {
        groups.push(group("set-offline-m", None, vec![item(S::OfflineMode.get(lang), Some(S::OfflineModeNote.get(lang)), offline)], None));
    }

    groups
}

pub(super) fn history(s: &State) -> El {
    let lang = s.lang;
    let clear = |key: &str, empty: bool, f: fn(&mut State)| -> El {
        if empty {
            return figure(S::HistoryEmpty.get(lang).to_owned());
        }
        kit::btn_small(key.to_owned(), S::ClearShort.get(lang), None).on_press(move |s: &mut State| {
            f(s);
            let text = s.tr(S::HistoryCleared);
            s.toast(text);
        })
    };
    group(
        "set-history",
        Some(S::SetHistory.get(lang)),
        vec![
            item(S::SearchHistory.get(lang), None, clear("set-clear-searches", s.settings.search_history.is_empty(), State::clear_search_history)),
            item(S::ListeningHistory.get(lang), None, clear("set-clear-played", s.listening_history.is_empty(), State::clear_listening_history)),
        ],
        None,
    )
}

fn key_cap(text: &str) -> El {
    row().h(24.0).min_w(24.0).px(7.0).radius(7.0).continuous_corners().center().fill(th::glass_fill()).child(label(text.to_owned(), th::LABEL, th::text2()))
}

fn shortcut_row(s: &State, act: Act) -> El {
    let lang = s.lang;
    let waiting = s.rebind == Some(act);
    let name = act.name().get(lang);
    let mut caps = row().gap(6.0).items_center();
    if waiting {
        caps = caps.child(label(S::KeyPress.get(lang).to_owned(), th::SMALL, th::text()));
    } else {
        let all = keys::keycaps(&s.settings, act);
        if all.is_empty() {
            caps = caps.child(label(S::KeyNone.get(lang).to_owned(), th::SMALL, th::text3()));
        }
        for (i, chord) in all.iter().enumerate() {
            if i > 0 {
                caps = caps.child(label("/".to_owned(), th::SMALL, th::text3()));
            }
            caps = caps.child(row().gap(4.0).items_center().children(chord.iter().map(|c| key_cap(c))));
        }
    }
    let button = row()
        .key(format!("key-{}", act.id()))
        .role("button")
        .label(name)
        .h(32.0)
        .px(8.0)
        .radius(9.0)
        .continuous_corners()
        .items_center()
        .cursor(Cursor::Pointer)
        .fill(if waiting { th::glass_hover() } else { Color::TRANSPARENT })
        .hov(th::glass_fill())
        .press(th::glass_hover())
        .on_press(move |s: &mut State, tx: &mut Tx| {
            tx.blur();
            s.rebind = if s.rebind == Some(act) { None } else { Some(act) };
        })
        .child(caps);
    let key = item_key(name);
    row()
        .key(key.clone())
        .w_full()
        .h(44.0)
        .px(2.0)
        .gap(12.0)
        .items_center()
        .children(found_mark(&key))
        .child(label(name.to_owned(), th::BODY, th::text()).grow(1.0).min_w(0.0))
        .child(button)
}

pub(super) fn shortcuts(s: &State) -> Vec<El> {
    let lang = s.lang;
    let mut rows: Vec<El> = Act::ALL.into_iter().map(|act| shortcut_row(s, act)).collect();
    let back = item_key(S::ScBack.get(lang));
    rows.push(
        row()
            .key(back.clone())
            .w_full()
            .h(44.0)
            .px(2.0)
            .gap(12.0)
            .items_center()
            .children(found_mark(&back))
            .child(label(S::ScBack.get(lang).to_owned(), th::BODY, th::text()).grow(1.0).min_w(0.0))
            .child(key_cap("Esc")),
    );
    let _ = veil;
    vec![group("set-keys", None, rows, Some(S::KeyHint.get(lang)))]
}
