use rune::{Cursor, Transition, col, el, icon, row};

use super::{choice_row, choice_sheet_title};
use crate::app::{Source, State, Station, WaveChoice};
use crate::i18n::S;
use crate::store::QualityPref;
use crate::theme as th;
use crate::ui::menu::{Entry, PAD};
use crate::ui::np::icons as np_icons;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, label, menu_row},
    settings,
};

const SLEEP_STOPS: &[u32] = &[5, 10, 15, 20, 30, 45, 60, 90, 120];

pub(in crate::ui::menus) fn sleep_timer_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let touch = crate::ui::design::is_touch();
    let active = s.sleep_timer_active();
    let eot = s.sleep_end_of_track;
    let rem = s.sleep_remaining_mins();
    let accent = s.pal().accent;
    let unit = S::SleepMinShort.get(lang);

    let mut out: Vec<Entry> = Vec::new();
    let mut head = row()
        .key("sl-head")
        .w_full()
        .h(if touch { 40.0 } else { 34.0 })
        .px(12.0)
        .gap(8.0)
        .items_center()
        .child(icon(&icons::MOON, 15.5).color(if active { accent } else { th::text2() }))
        .child(label(S::SleepTimer.get(lang), rune::TextStyle::new(15.0, 680.0).family(th::SANS).lh(19.0), th::text()))
        .child(el().grow(1.0));
    if active {
        let badge_txt = if eot {
            S::SleepEndOfTrack.get(lang).to_owned()
        } else if let Some(m) = rem {
            format!("{m} {unit}")
        } else {
            String::new()
        };
        if !badge_txt.is_empty() {
            head = head.child(label(badge_txt, rune::TextStyle::new(12.0, 620.0).family(th::SANS).lh(15.0), accent));
        }
    }
    out.push(Entry::Head(head));
    out.push(Entry::Divider);

    let row_h = if touch { 46.0 } else { kit::MENU_ROW };
    let row_r = if touch { 12.0 } else { 10.0 };
    let row_px = 12.0;

    if active {
        let off_txt = match lang {
            crate::i18n::Lang::Ru => "Выключить таймер",
            crate::i18n::Lang::En => "Turn off timer",
        };
        let off_col = th::rgb(0xff6b5e);
        out.push(Entry::Row(
            row()
                .key("sl-off")
                .role("button")
                .label(off_txt)
                .w_full()
                .h(row_h)
                .px(row_px)
                .gap(10.0)
                .radius(row_r)
                .items_center()
                .cursor(Cursor::Pointer)
                .hov(off_col.alpha(0.12))
                .glow_press(row_r)
                .on_press(|s: &mut State| {
                    s.close_popover();
                    s.clear_sleep_timer();
                })
                .child(icon(&icons::CLOSE, 16.0).color(off_col))
                .child(label(off_txt, th::BODY_M, off_col).grow(1.0).min_w(0.0).truncate()),
        ));
    }

    out.push(Entry::Row(
        row()
            .key("sl-eot")
            .role("radio")
            .label(S::SleepEndOfTrack.get(lang))
            .checked(eot)
            .w_full()
            .h(row_h)
            .px(row_px)
            .gap(10.0)
            .radius(row_r)
            .items_center()
            .cursor(Cursor::Pointer)
            .fill(if eot { th::veil(0.085) } else { rune::Color::TRANSPARENT })
            .hov(th::glass_hover())
            .glow_press(row_r)
            .on_press(|s: &mut State| {
                s.close_popover();
                s.set_sleep_end_of_track();
            })
            .child(icon(&icons::NOTE, 16.0).color(if eot { accent } else { th::text2() }))
            .child(label(S::SleepEndOfTrack.get(lang), crate::ui::design::choice_text(eot), if eot { th::text() } else { th::text2() }).grow(1.0).min_w(0.0).truncate())
            .children(eot.then(|| icon(&icons::CHECK, 15.0).color(th::text()))),
    ));

    out.push(Entry::Divider);

    let mut list = col().key("sl-presets").w_full().gap(2.0);
    for &mins in SLEEP_STOPS {
        let on = !eot && rem == Some(mins);
        let text = format!("{mins} {unit}");
        list = list.child(
            row()
                .key(format!("sl-opt-{mins}"))
                .role("radio")
                .label(text.as_str())
                .checked(on)
                .w_full()
                .h(row_h)
                .px(row_px)
                .gap(10.0)
                .radius(row_r)
                .items_center()
                .cursor(Cursor::Pointer)
                .fill(if on { th::veil(0.085) } else { rune::Color::TRANSPARENT })
                .hov(th::glass_hover())
                .glow_press(row_r)
                .on_press(move |s: &mut State| {
                    crate::haptic::tick();
                    s.close_popover();
                    s.set_sleep_minutes(mins);
                })
                .child(label(text, crate::ui::design::choice_text(on), if on { th::text() } else { th::text2() }).grow(1.0).min_w(0.0))
                .children(on.then(|| icon(&icons::CHECK, 15.0).color(th::text()))),
        );
    }

    let list_h = if touch { 244.0 } else { 216.0 };
    let scroll = col().key("sl-scroll").w_full().h(list_h).scroll(rune::ScrollSpec { stick_bottom: false }).scroll_edge_fade(18.0).child(list);
    out.push(Entry::Block(scroll, list_h));
    out
}

pub(in crate::ui::menus) fn wave_entries(s: &State, choices: &[WaveChoice]) -> Vec<Entry> {
    let touch = crate::ui::design::is_touch();
    let mut out: Vec<Entry> = Vec::new();
    if touch {
        out.push(choice_sheet_title("pw-title", S::WaveTitle.get(s.lang)));
    }
    let row_h = if touch { 54.0 } else { kit::MENU_ROW };
    let row_r = if touch { 13.0 } else { 8.0 };
    let row_px = if touch { 14.0 } else { 10.0 };
    let ico_sz = if touch { 20.0 } else { 18.0 };
    for (i, c) in choices.iter().enumerate() {
        let station = c.station.clone();
        let wname = c.name.clone();
        let on = matches!(&s.player.source, Source::Wave { preset, .. } if station.is(preset)) && s.current().is_some();
        let ic = match station {
            Station::Track(_) => &icons::NOTE,
            Station::Artist(_) => &icons::USER,
            Station::Album(_) => &icons::DISC,
            Station::Collection => &icons::HEART,
        };
        if !touch {
            kit::note_menu_w(14.0 + 20.0 + 18.0 + 10.0 + kit::measure_w(&c.kind, th::BODY).ceil() + 14.0 + kit::measure_w(&c.name, th::SMALL).min(150.0).ceil() + 12.0);
        }
        let body = if touch {
            row()
                .key(format!("pw-{i}"))
                .role("button")
                .label(c.kind.as_str())
                .checked(on)
                .w_full()
                .h(row_h)
                .px(row_px)
                .gap(13.0)
                .items_center()
                .radius(row_r)
                .cursor(Cursor::Pointer)
                .fill(if on { th::veil(0.095) } else { rune::Color::TRANSPARENT })
                .hov(th::glass_hover())
                .glow_press(row_r)
                .on_press(move |s: &mut State| {
                    s.close_popover();
                    s.start_station(&station, &wname);
                })
                .child(icon(ic, ico_sz).color(if on { th::text() } else { th::text2() }))
                .child(
                    col()
                        .grow(1.0)
                        .min_w(0.0)
                        .gap(1.5)
                        .child(label(c.kind.clone(), crate::ui::design::choice_text(on), if on { th::text() } else { th::text().alpha(0.92) }).truncate())
                        .child(label(c.name.clone(), crate::ui::design::row_sub(), th::text2()).truncate()),
                )
                .children(on.then(|| icon(&icons::CHECK, 16.0).color(th::text())))
        } else {
            row()
                .key(format!("pw-{i}"))
                .role("button")
                .label(c.kind.as_str())
                .checked(on)
                .w_full()
                .h(row_h)
                .px(row_px)
                .gap(10.0)
                .items_center()
                .radius(row_r)
                .cursor(Cursor::Pointer)
                .transition(Transition::none())
                .fill(if on { th::veil(0.08) } else { rune::Color::TRANSPARENT })
                .hov(th::veil(0.06))
                .press(th::veil(0.10))
                .on_press(move |s: &mut State| {
                    s.close_popover();
                    s.start_station(&station, &wname);
                })
                .child(icon(ic, ico_sz).color(if on { th::text() } else { th::text2() }))
                .child(label(c.kind.clone(), th::BODY, th::text()))
                .child(el().grow(1.0))
                .child(label(c.name.clone(), th::SMALL, th::text2()).truncate().max_w(150.0))
        };
        out.push(Entry::Block(body, row_h));
    }
    out
}

pub(in crate::ui::menus) fn eq_entries(s: &State) -> Vec<Entry> {
    let current = s.player.eq.preset_name();
    glint_core::audio::PRESETS
        .iter()
        .map(|&(name, gains)| {
            let text = settings::preset_label(name, s.lang);
            choice_row(format!("eq-preset-{name}"), &text, current == Some(name), move |s: &mut State| {
                s.player.eq.gains_db = gains;
                s.apply_eq();
            })
        })
        .collect()
}

pub(in crate::ui::menus) fn quality_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let touch = crate::ui::design::is_touch();
    let row_h = if touch { 52.0 } else { kit::MENU_ROW };
    let row_r = if touch { 13.0 } else { 10.0 };
    let max = crate::ui::dock::current_track_max_quality(s);
    let mut out = Vec::new();
    if touch {
        out.push(choice_sheet_title("quality-title", S::Quality.get(lang)));
    }
    for quality in [QualityPref::Saver, QualityPref::Balanced, QualityPref::Best] {
        let text = np_icons::quality_label(quality).get(lang);
        let selected = s.settings.quality == quality;
        let ink = if selected { th::text() } else { th::text2() };
        let detail = crate::ui::dock::quality_rate_text(quality, max, lang, true);
        if !touch {
            kit::note_menu_w(14.0 + 24.0 + kit::measure_w(text, th::BODY_M).ceil() + 14.0 + kit::measure_w(&detail, th::MONO).ceil() + 10.0 + 16.0 + 12.0);
        }
        let check = row().w(18.0).h_full().center().children(selected.then(|| icon(&icons::CHECK, if touch { 16.5 } else { 15.0 }).color(th::text())));
        let row_el = row()
            .key(format!("quality-{quality:?}"))
            .role("radio")
            .label(text)
            .checked(selected)
            .w_full()
            .h(row_h)
            .pl(if touch { 14.0 } else { 12.0 })
            .pr(if touch { 12.0 } else { 10.0 })
            .gap(if touch { 12.0 } else { 10.0 })
            .items_center()
            .radius(row_r)
            .cursor(Cursor::Pointer)
            .fill(if selected { th::veil(if touch { 0.095 } else { 0.085 }) } else { rune::Color::TRANSPARENT })
            .hov(th::glass_hover())
            .glow_press(row_r)
            .on_press(move |s: &mut State| {
                crate::haptic::tick();
                s.set_quality(quality);
                s.close_popover();
            })
            .children(touch.then(|| icon(np_icons::quality_icon(quality), 20.0).color(if selected { th::text() } else { th::text3() })))
            .child(label(text, crate::ui::design::choice_text(selected), ink).grow(1.0).min_w(0.0).truncate())
            .child(label(detail, th::MONO, if selected { th::text2() } else { th::text3() }))
            .child(check);
        out.push(Entry::Block(row_el, row_h));
    }
    out
}

pub(in crate::ui::menus) const UPDATE_W: f32 = 312.0;

pub(in crate::ui::menus) fn update_entries(s: &State) -> Vec<Entry> {
    use crate::update::Ui;
    let lang = s.lang;
    let (release, status, progress): (Option<&glint_update::ReleaseInfo>, String, Option<f32>) = match &s.update {
        Ui::Available(r) => (Some(r), S::UpdateMenuSub.get(lang).to_owned(), None),
        Ui::Ready(r) => {
            let status = if cfg!(target_os = "android") { S::UpdateDownloadedSub } else { S::UpdateReadySub };
            (Some(r), status.get(lang).to_owned(), None)
        }
        Ui::NeedsPermission(r) => (Some(r), S::UpdateNeedsPermTitle.get(lang).to_owned(), None),
        Ui::Downloading { release, done, total, verifying } => {
            if *verifying {
                (Some(release), S::UpdateVerifying.get(lang).to_owned(), Some(1.0))
            } else {
                let frac = if *total > 0 { (*done as f32 / *total as f32).clamp(0.0, 1.0) } else { 0.0 };
                let pct = (frac * 100.0).round() as u32;
                (Some(release), format!("{} · {pct}%", S::UpdateDownloading.get(lang)), Some(frac))
            }
        }
        Ui::Installing => {
            let status = if cfg!(target_os = "android") { S::UpdateConfirmAndroid } else { S::UpdateInstalling };
            (None, status.get(lang).to_owned(), Some(1.0))
        }
        _ => return Vec::new(),
    };
    let ver = release.map_or_else(|| env!("CARGO_PKG_VERSION").to_owned(), |r| r.version.trim_start_matches('v').to_owned());
    let head_h = 56.0;
    let head =
        row().key("upd-head").w_full().h(head_h).px(10.0).gap(12.0).items_center().child(settings::app_mark(38.0)).child(
            col().grow(1.0).min_w(0.0).gap(2.0).child(label(format!("Glint {ver}"), th::BODY_M, th::text()).truncate()).child(label(status, th::SMALL, th::text2()).truncate()),
        );
    let mut out = vec![Entry::Block(head, head_h)];
    if let Some(r) = release
        && !r.notes.is_empty()
    {
        let text_w = UPDATE_W - 2.0 * PAD - 20.0;
        let max_h = th::SMALL.line_height * 5.0;
        let measured = rune::text::measure(&r.notes, &[], th::SMALL, Some(text_w)).1.ceil().min(max_h);
        let block_h = measured + 10.0;
        let notes =
            col().key("upd-notes").w_full().h(block_h).px(10.0).pb(10.0).child(label(r.notes.clone(), th::SMALL, th::text2()).wrap().max_lines(5).align(rune::Align::Start));
        out.push(Entry::Block(notes, block_h));
    }
    if let Some(frac) = progress {
        let bar_h = 14.0;
        let track_w = UPDATE_W - 2.0 * PAD - 20.0;
        let fill_w = (track_w * frac).max(if frac > 0.0 { 4.0 } else { 0.0 });
        let bar = row()
            .key("upd-progress")
            .w_full()
            .h(bar_h)
            .px(10.0)
            .pb(8.0)
            .items_center()
            .child(el().w_full().h(4.0).radius(2.0).fill(th::veil(0.12)).child(el().w(fill_w).h(4.0).radius(2.0).fill(s.pal().accent)));
        out.push(Entry::Block(bar, bar_h));
    }
    if let Some(r) = release {
        let ready = matches!(s.update, Ui::Ready(_));
        let needs_perm = matches!(s.update, Ui::NeedsPermission(_));
        let android_install = cfg!(target_os = "android") && matches!(s.update, Ui::Available(_)) && s.update_method.can_install();
        out.push(Entry::Divider);
        if needs_perm {
            out.push(Entry::Row(menu_row("upd-perm", &icons::EXTERNAL, S::UpdateOpenSettings.get(lang), false).on_press(|s: &mut State| {
                s.close_popover();
                s.open_update_permission_settings();
            })));
        }
        if ready || needs_perm || android_install {
            let lbl = if ready || needs_perm { if cfg!(target_os = "android") { S::UpdateInstallApk } else { S::UpdateRestart } } else { S::UpdateDownload };
            let ic = if ready || needs_perm { &icons::UPDATE_RING } else { &icons::DOWNLOAD };
            out.push(Entry::Row(menu_row("upd-install", ic, lbl.get(lang), false).on_press(move |s: &mut State| {
                s.close_popover();
                s.install_update();
            })));
        }
        let url = r.page_url.clone();
        out.push(Entry::Row(menu_row("upd-page", &icons::EXTERNAL, S::UpdateReleasePage.get(lang), false).on_press(move |s: &mut State, tx: &mut rune::Tx| {
            s.close_popover();
            let _ = tx.open_url(&url);
        })));
    }
    out
}

pub(in crate::ui::menus) fn output_device_entries(s: &State) -> Vec<Entry> {
    let lang = s.lang;
    let current = s.settings.output_device.as_deref();
    let mut out = Vec::new();
    let is_default = current.is_none();
    out.push(Entry::Row(menu_row("out-dev-default", &icons::VOLUME, S::SystemDefault.get(lang), is_default).on_press(|s: &mut State| {
        s.close_popover();
        #[cfg(not(target_os = "android"))]
        s.set_output_device(None);
    })));
    #[cfg(not(target_os = "android"))]
    {
        let devices = glint_core::audio::list_output_devices();
        if !devices.is_empty() {
            out.push(Entry::Divider);
        }
        for (i, dev) in devices.into_iter().enumerate() {
            let selected = current == Some(dev.as_str());
            let name = dev.clone();
            out.push(Entry::Row(menu_row(format!("out-dev-{i}"), &icons::VOLUME, &dev, selected).on_press(move |s: &mut State| {
                s.close_popover();
                s.set_output_device(Some(name.clone()));
            })));
        }
    }
    out
}
