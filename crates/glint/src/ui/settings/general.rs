//! General (account, appearance, graphics, system) and Shortcuts pages of Settings.

use rune::{Color, Cursor, El, Tx, col, icon, row};

use super::{ROW_PAD, figure, found_mark, group, item, item_enabled, item_key, item_responsive, segmented, toggle, toggle_enabled};
use crate::app::State;
use crate::i18n::{Lang, S};
use crate::keys::{self, Act};
use crate::store::ThemeMode;
use crate::theme::{self as th, veil};
use crate::ui::{
    dock, icons,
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
    let title = row().gap(8.0).items_center().child(label(name, crate::ui::design::row_title(), th::text()).truncate().min_w(0.0));
    let mut info = col().grow(1.0).min_w(0.0).gap(2.5).child(title);
    if let Some(login) = login {
        let peek = s.id_peek;
        let shown = if peek { login } else { "•".repeat(login.chars().count().clamp(6, 10)) };
        info = info.child(
            label(shown, crate::ui::design::row_sub(), if peek { th::text2() } else { th::text3() })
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
        let sh = crate::ui::design::btn_sm_h();
        let sr = sh * 0.5;
        row()
            .key("set-signout")
            .role("button")
            .label(S::SignOut.get(lang))
            .help(S::SignOut.get(lang))
            .w(sh)
            .h(sh)
            .radius(sr)
            .center()
            .cursor(Cursor::Pointer)
            .fill(th::chip_fill(1.0))
            .border(1.0, th::chip_border(1.0))
            .hov(th::chip_hover())
            .glow_press(sr)
            .on_press(|s: &mut State| s.sign_out())
            .child(icon(&icons::SIGN_OUT, 16.0).color(th::text2()))
    } else {
        kit::btn_small("set-signout", S::SignOut.get(lang), Some(&icons::SIGN_OUT)).on_press(|s: &mut State| s.sign_out())
    };
    crate::ui::design::block_surface(
        row().key("set-account").w_full().px(crate::ui::design::row_pad_x()).py(if mobile { 14.0 } else { 13.0 }).gap(14.0).items_center(),
        crate::ui::design::card_r(),
    )
    .children(found_mark("set-account"))
    .child(dock::account_picture(s, if mobile { 42.0 } else { 44.0 }, &first))
    .child(info)
    .child(sign_out)
}

pub(super) fn general(s: &State, k: &rune_kit::Kit) -> Vec<El> {
    let lang = s.lang;
    let modes = [ThemeMode::Dark, ThemeMode::Light, ThemeMode::System];
    let theme =
        segmented(k, &[S::ThemeDark.get(lang), S::ThemeLight.get(lang), S::ThemeSystem.get(lang)], modes.iter().position(|m| *m == s.settings.theme).unwrap_or(0), move |s, i| {
            s.settings.theme = modes[i];
            s.mark_settings_dirty();
        });
    let langs = [Lang::En, Lang::Ru];
    let language = segmented(k, &["English", "Русский"], langs.iter().position(|l| *l == s.lang).unwrap_or(0), move |s, i| s.set_lang(langs[i]));

    let motion = toggle(k, s.settings.reduce_motion, S::ReduceMotion.get(lang), |s| {
        s.settings.reduce_motion = !s.settings.reduce_motion;
        s.mark_settings_dirty();
    });

    if kit::is_mobile() {
        let bugs_ok = !s.settings.reduce_motion;
        let butterflies = toggle_enabled(k, s.settings.butterflies && bugs_ok, bugs_ok, S::Butterflies.get(lang), |s| {
            s.settings.butterflies = !s.settings.butterflies;
            s.mark_settings_dirty();
        });
        let mut gfx_rows = vec![item_enabled(S::Butterflies.get(lang), None, butterflies, bugs_ok)];
        if s.settings.butterflies && bugs_ok {
            let count = s.settings.butterfly_count.clamp(1, 10);
            let step_btn = |key: &'static str, glyph: &'static str, enabled: bool, delta: i8| {
                let mut b =
                    row().key(key).role("button").label(glyph).w(32.0).h(32.0).radius(16.0).center().fill(th::chip_fill(1.0)).border(1.0, th::chip_border(1.0)).child(label(
                        glyph,
                        rune::TextStyle::new(15.5, 600.0).family(th::SANS).lh(16.0),
                        if enabled { th::text() } else { th::fade(th::text3(), 0.55) },
                    ));
                if enabled {
                    b = b.cursor(Cursor::Pointer).hov(th::chip_hover()).glow_press(16.0).on_press(move |s: &mut State| {
                        let cur = s.settings.butterfly_count.clamp(1, 10) as i8;
                        let next = (cur + delta).clamp(1, 10) as u8;
                        if s.settings.butterfly_count != next {
                            s.settings.butterfly_count = next;
                            s.mark_settings_dirty();
                        }
                    });
                }
                b
            };
            let val_pill = row().min_w(44.0).h(32.0).px(12.0).radius(16.0).center().fill(th::glass_fill()).border(1.0, th::glass_border()).child(figure(count.to_string()));
            let ctl = row().gap(6.0).items_center().child(step_btn("set-bug-dec", "−", count > 1, -1)).child(val_pill).child(step_btn("set-bug-inc", "+", count < 10, 1));
            gfx_rows.push(item(S::ButterflyCount.get(lang), None, ctl));
        }
        gfx_rows.push(item(S::ReduceMotion.get(lang), None, motion));
        return vec![
            account_card(s),
            group(
                "set-appearance",
                Some(S::SetAppearance.get(lang)),
                vec![item_responsive(S::Theme.get(lang), None, theme), item_responsive(S::Language.get(lang), None, language)],
                None,
            ),
            home_player_group(s, k),
            group("set-graphics", Some(S::SetGraphics.get(lang)), gfx_rows, None),
        ];
    }

    let bugs_ok = !s.settings.reduce_motion;
    let butterflies = toggle_enabled(k, s.settings.butterflies && bugs_ok, bugs_ok, S::Butterflies.get(lang), |s| {
        s.settings.butterflies = !s.settings.butterflies;
        s.mark_settings_dirty();
    });

    let tray = s.settings.show_tray;
    let auto = s.settings.autostart;
    let mut sys_rows = vec![item(S::Autostart.get(lang), None, toggle(k, auto, S::Autostart.get(lang), |s| s.set_autostart(!s.settings.autostart)))];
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

    let mut gfx_rows = vec![item_enabled(S::Butterflies.get(lang), None, butterflies, bugs_ok)];
    if s.settings.butterflies && bugs_ok {
        let count = s.settings.butterfly_count.clamp(1, 10);
        let frac = f32::from(count - 1) / 9.0;
        let ctl = row().gap(10.0).items_center().child(figure(count.to_string())).child(super::level_w("set-bug-count", frac, 110.0, |s, f| {
            let next = (1.0 + f.clamp(0.0, 1.0) * 9.0).round() as u8;
            let next = next.clamp(1, 10);
            if s.settings.butterfly_count != next {
                s.settings.butterfly_count = next;
                s.mark_settings_dirty();
            }
        }));
        gfx_rows.push(item(S::ButterflyCount.get(lang), None, ctl));
    }
    gfx_rows.push(item(S::ReduceMotion.get(lang), None, motion));

    let mut groups = vec![
        account_card(s),
        group("set-appearance", Some(S::SetAppearance.get(lang)), vec![item_responsive(S::Theme.get(lang), None, theme), item(S::Language.get(lang), None, language)], None),
        home_player_group(s, k),
        group("set-graphics", Some(S::SetGraphics.get(lang)), gfx_rows, None),
    ];
    if !cfg!(target_os = "android") {
        groups.push(group("set-system", Some(S::SetSystem.get(lang)), sys_rows, None));
    }
    groups
}

/// Search and listening history, on the Storage page.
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
    row().h(22.0).min_w(22.0).px(6.5).radius(5.5).center().fill(veil(0.065)).border(1.0, veil(0.09)).child(label(text.to_owned(), th::LABEL, th::text2()))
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
            caps = caps.child(row().gap(3.5).items_center().children(chord.iter().map(|c| key_cap(c))));
        }
    }
    let button = row()
        .key(format!("key-{}", act.id()))
        .role("button")
        .label(name)
        .h(30.0)
        .px(7.0)
        .radius(7.5)
        .items_center()
        .cursor(Cursor::Pointer)
        .fill(if waiting { veil(0.10) } else { Color::TRANSPARENT })
        .border(1.0, if waiting { th::text().alpha(0.4) } else { Color::TRANSPARENT })
        .hov(veil(0.055))
        .press(veil(0.095))
        .on_press(move |s: &mut State, tx: &mut Tx| {
            tx.blur();
            s.rebind = if s.rebind == Some(act) { None } else { Some(act) };
        })
        .child(caps);
    let key = item_key(name);
    row()
        .key(key.clone())
        .w_full()
        .h(40.0)
        .px(ROW_PAD)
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
            .h(40.0)
            .px(ROW_PAD)
            .gap(12.0)
            .items_center()
            .children(found_mark(&back))
            .child(label(S::ScBack.get(lang).to_owned(), th::BODY, th::text()).grow(1.0).min_w(0.0))
            .child(key_cap("Esc")),
    );
    vec![group("set-keys", None, rows, Some(S::KeyHint.get(lang)))]
}

fn home_player_group(s: &State, k: &rune_kit::Kit) -> El {
    let ru = s.lang == Lang::Ru;
    let mobile = kit::is_mobile();
    let sizes: [&str; 3] = if ru { ["Малая", "Средняя", "Крупная"] } else { ["Small", "Medium", "Large"] };
    let styles: [&str; 3] = if ru { ["Стекло", "Минимал", "Плотный"] } else { ["Glass", "Minimal", "Solid"] };

    let size_ctl = segmented(k, &sizes, usize::from(s.settings.home_look.cover_size.min(2)), |s, i| {
        s.settings.home_look.cover_size = i as u8;
        s.mark_settings_dirty();
    });
    let style_ctl = segmented(k, &styles, usize::from(s.settings.home_look.bar_style.min(2)), |s, i| {
        s.settings.home_look.bar_style = i as u8;
        s.mark_settings_dirty();
    });

    let mut rows = vec![item_responsive(if ru { "Размер обложки" } else { "Cover size" }, None, size_ctl)];
    if mobile {
        rows.push(item_responsive(if ru { "Стиль кнопок" } else { "Controls style" }, None, style_ctl));
        rows.push(item(
            if ru { "Соседние обложки" } else { "Side cover peek" },
            None,
            toggle(k, s.settings.home_look.show_peek, if ru { "Соседние обложки" } else { "Side cover peek" }, |s| {
                s.settings.home_look.show_peek = !s.settings.home_look.show_peek;
                s.mark_settings_dirty();
            }),
        ));
        rows.push(item(
            if ru { "Прогресс трека" } else { "Track progress" },
            None,
            toggle(k, s.settings.home_look.show_progress, if ru { "Прогресс трека" } else { "Track progress" }, |s| {
                s.settings.home_look.show_progress = !s.settings.home_look.show_progress;
                s.mark_settings_dirty();
            }),
        ));
        rows.push(item(
            if ru { "Лента Моих волн" } else { "My Waves strip" },
            None,
            toggle(k, s.settings.home_look.show_waves, if ru { "Лента Моих волн" } else { "My Waves strip" }, |s| {
                s.settings.home_look.show_waves = !s.settings.home_look.show_waves;
                s.mark_settings_dirty();
            }),
        ));
    }
    group("set-home-player", Some(if ru { "Главная и Моя волна" } else { "Home & My Wave" }), rows, None)
}
