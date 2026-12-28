use glint_core::audio::{BANDS, MAX_GAIN_DB};
use rune::{Cursor, Drag, El, Tx, col, el, row};

use super::{figure, group, is_desktop_ui, item, item_responsive, segmented, toggle};
use crate::app::{Popover, State};
use crate::i18n::{Lang, S};
use crate::store::{MiniStyle, PlayerLayout, QualityPref, VolumeStyle};
use crate::theme::{self as th, veil};
use crate::ui::{
    kit::{self, label},
    menu,
};

const EQ_H: f32 = 122.0;
const EQ_PAD: f32 = 10.0;
const EQ_W: f32 = 34.0;
const HZ_LABELS: [&str; BANDS] = ["31.5", "63", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];

pub(super) fn sound(s: &State, k: &rune_kit::Kit) -> Vec<El> {
    let lang = s.lang;
    let desktop = is_desktop_ui();
    let qs = [QualityPref::Saver, QualityPref::Balanced, QualityPref::Best];
    let q = segmented(
        k,
        &[S::QualitySaver.get(lang), S::QualityBalanced.get(lang), S::QualityBest.get(lang)],
        qs.iter().position(|q| *q == s.settings.quality).unwrap_or(2),
        move |s, i| s.set_quality(qs[i]),
    );
    let norm = toggle(k, s.settings.normalize_volume, S::NormalizeVolume.get(lang), |s| s.set_normalize_volume(!s.settings.normalize_volume));
    let cf_vals: [u8; 6] = [0, 2, 4, 6, 8, 12];
    let cf_idx = cf_vals
        .iter()
        .position(|&v| v == s.settings.crossfade_secs)
        .unwrap_or_else(|| cf_vals.iter().enumerate().min_by_key(|(_, v)| v.abs_diff(s.settings.crossfade_secs)).map_or(0, |(i, _)| i));
    let cf_labels: [&str; 6] =
        if lang == Lang::Ru { [S::CrossfadeOff.get(lang), "2с", "4с", "6с", "8с", "12с"] } else { [S::CrossfadeOff.get(lang), "2s", "4s", "6s", "8s", "12s"] };
    let crossfade = segmented(k, &cf_labels, cf_idx, move |s, i| s.set_crossfade_secs(cf_vals[i]));

    let mut audio_rows = vec![item_responsive(S::Quality.get(lang), None, q)];
    if desktop {
        let cur_dev = s.settings.output_device.as_deref().unwrap_or_else(|| S::SystemDefault.get(lang));
        let open = s.popover_open && matches!(s.popover, Some(Popover::OutputDevice { .. }));
        let picker = kit::btn_select("out-dev", cur_dev, 200.0, open).on_press(|s: &mut State| s.open_popover(Popover::OutputDevice { anchor: "out-dev".into() }));
        audio_rows.push(item(S::OutputDevice.get(lang), None, picker));
    }
    audio_rows.push(item(S::NormalizeVolume.get(lang), Some(S::NormalizeVolumeNote.get(lang)), norm));
    audio_rows.push(item_responsive(S::Crossfade.get(lang), None, crossfade));
    audio_rows.push(item(
        S::FckCensor.get(lang),
        Some(S::FckCensorNote.get(lang)),
        toggle(k, s.settings.fkcensor, S::FckCensor.get(lang), |s| s.set_fkcensor(!s.settings.fkcensor)),
    ));
    audio_rows.push(item(S::LessAi.get(lang), Some(S::LessAiNote.get(lang)), toggle(k, s.settings.less_ai, S::LessAi.get(lang), |s| s.set_less_ai(!s.settings.less_ai))));
    audio_rows.push(item(
        S::PlayOnLaunch.get(lang),
        Some(S::PlayOnLaunchNote.get(lang)),
        toggle(k, s.settings.play_on_launch, S::PlayOnLaunch.get(lang), |s| {
            s.settings.play_on_launch = !s.settings.play_on_launch;
            s.mark_settings_dirty();
        }),
    ));

    vec![group("set-sound", Some(S::SetAudio.get(lang)), audio_rows, None), equalizer(s, k)]
}

pub(super) fn player(s: &State, k: &rune_kit::Kit) -> Vec<El> {
    let lang = s.lang;
    let desktop = is_desktop_ui();
    let mut out = Vec::new();
    if desktop {
        let layouts = [PlayerLayout::Focus, PlayerLayout::Standard];
        let layout = segmented(
            k,
            &[S::PlayerLayoutStandard.get(lang), S::PlayerLayoutClassic.get(lang)],
            layouts.iter().position(|l| *l == s.settings.player_layout).unwrap_or(0),
            move |s, i| {
                s.settings.player_layout = layouts[i];
                s.mark_settings_dirty();
            },
        );
        let vol_styles = [VolumeStyle::VerticalHover, VolumeStyle::Inline];
        let vol_style =
            segmented(k, &[S::VolumeVertical.get(lang), S::VolumeInline.get(lang)], vol_styles.iter().position(|v| *v == s.settings.volume_style).unwrap_or(0), move |s, i| {
                s.settings.volume_style = vol_styles[i];
                s.close_volume();
                s.mark_settings_dirty();
            });
        let dock_seek_always = toggle(k, s.settings.dock_seek_always, S::DockSeekAlways.get(lang), |s| {
            s.settings.dock_seek_always = !s.settings.dock_seek_always;
            s.mark_settings_dirty();
        });
        out.push(group(
            "set-screen",
            Some(S::SetPlayerScreen.get(lang)),
            vec![
                item_responsive(S::PlayerLayout.get(lang), None, layout),
                item_responsive(S::VolumeControl.get(lang), None, vol_style),
                item(S::DockSeekAlways.get(lang), None, dock_seek_always),
            ],
            None,
        ));
    }
    out.push(lyrics(s, k));
    if desktop {
        out.push(mini_section(s, k));
    }
    out
}

fn look_choice(s: &State, k: &rune_kit::Kit, i: usize, opts: [S; 3]) -> El {
    let names = opts.map(|o| o.get(s.lang));
    segmented(k, &names, usize::from(menu::stage_value(s, i)), move |s, v| menu::set_stage_value(s, i, v as u8))
}

pub(in crate::ui) fn level_w(key: &str, value: f32, lw: f32, set: impl Fn(&mut State, f32) + 'static) -> El {
    let v = value.clamp(0.0, 1.0);
    let ink = th::text();
    el().key(key.to_owned())
        .role("slider")
        .w(lw)
        .h(22.0)
        .cursor(Cursor::Pointer)
        .on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| {
            let f = if d.w > 0.0 { (d.x / d.w).clamp(0.0, 1.0) } else { 0.0 };
            set(s, (f * 100.0).round() / 100.0);
        })
        .child(el().absolute(0.0, 9.5).w(lw).h(3.0).radius(1.5).fill(veil(0.12)))
        .child(el().absolute(0.0, 9.5).w((lw * v).max(3.0)).h(3.0).radius(1.5).fill(ink))
        .child(el().absolute((lw * v - 6.5).clamp(0.0, lw - 13.0), 4.5).w(13.0).h(13.0).radius(6.5).fill(ink))
}

pub(super) fn lyrics(s: &State, k: &rune_kit::Kit) -> El {
    let lang = s.lang;
    let font = s.settings.lyric_look.font.min(1);
    let faces = segmented(k, &["Onest", "Cormorant"], usize::from(font), |s, i| {
        s.settings.lyric_look.font = i as u8;
        s.mark_settings_dirty();
    });
    let mut rows = vec![item_responsive(S::LyricsFont.get(lang), None, faces)];
    for (j, (name, opts)) in menu::lyric_rows().into_iter().enumerate() {
        rows.push(item_responsive(name.get(lang), None, look_choice(s, k, j, opts)));
    }
    group("set-lyrics", Some(S::SetLyrics.get(lang)), rows, None)
}

fn mini_section(s: &State, k: &rune_kit::Kit) -> El {
    let lang = s.lang;
    let mini_styles = [MiniStyle::Compact, MiniStyle::Standard, MiniStyle::Cover];
    let mini_style_idx = mini_styles.iter().position(|st| *st == s.settings.mini_style).unwrap_or(1);
    let mini_style_ctl = segmented(k, &[S::MiniCompact.get(lang), S::MiniStandard.get(lang), S::MiniCover.get(lang)], mini_style_idx, move |s, i| s.set_mini_style(mini_styles[i]));
    let op_frac = ((s.settings.mini_opacity.clamp(0.65, 1.0) - 0.65) / 0.35).clamp(0.0, 1.0);
    let op_pct = format!("{}%", (s.settings.mini_opacity.clamp(0.65, 1.0) * 100.0).round() as i32);
    let op_ctl = row().gap(10.0).items_center().child(figure(op_pct)).child(level_w("set-mini-opacity", op_frac, 110.0, |s, f| {
        s.set_mini_opacity(0.65 + f * 0.35);
    }));
    let mut rows = vec![
        item(S::MiniStyle.get(lang), None, mini_style_ctl),
        item(
            S::MiniAlwaysOnTop.get(lang),
            None,
            toggle(k, s.settings.mini_always_on_top, S::MiniAlwaysOnTop.get(lang), |s| s.set_mini_always_on_top(!s.settings.mini_always_on_top)),
        ),
        item(S::MiniOpacity.get(lang), None, op_ctl),
    ];
    if s.settings.show_tray && s.settings.close_to_tray {
        rows.push(item(
            S::MiniOnClose.get(lang),
            None,
            toggle(k, s.settings.mini_on_close, S::MiniOnClose.get(lang), |s| {
                s.settings.mini_on_close = !s.settings.mini_on_close;
                s.mark_settings_dirty();
            }),
        ));
    }
    group("set-mini", Some(S::MiniPlayer.get(lang)), rows, None)
}

pub(crate) fn preset_label(name: &str, lang: Lang) -> String {
    match (name, lang) {
        ("flat", _) => S::Flat.get(lang).to_owned(),
        ("bass", _) => S::BassBoost.get(lang).to_owned(),
        ("treble", _) => S::Bright.get(lang).to_owned(),
        ("vocal", _) => S::Vocal.get(lang).to_owned(),
        ("rock", Lang::Ru) => "Рок".to_owned(),
        ("pop", Lang::Ru) => "Поп".to_owned(),
        ("electronic", Lang::Ru) => "Электроника".to_owned(),
        ("acoustic", Lang::Ru) => "Акустика".to_owned(),
        ("classical", Lang::Ru) => "Классика".to_owned(),
        ("loudness", Lang::Ru) => "Громкость".to_owned(),
        (other, _) => {
            let mut c = other.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        }
    }
}

const HZ_LABELS_COMPACT: [&str; BANDS] = ["32", "63", "125", "250", "500", "1k", "2k", "4k", "8k", "16k"];

fn eq_band(s: &State, i: usize, mobile: bool) -> El {
    let g = s.player.eq.gains_db[i];
    let eq_h = if mobile { 132.0 } else { EQ_H };
    let band_w = if mobile { 28.0 } else { EQ_W };
    let usable = eq_h - 2.0 * EQ_PAD;
    let knob_y = EQ_PAD + (0.5 - g / (2.0 * MAX_GAIN_DB)) * usable;
    let mid_y = EQ_PAD + 0.5 * usable;
    let (top, height) = if knob_y < mid_y { (knob_y, mid_y - knob_y) } else { (mid_y, knob_y - mid_y) };
    let color = th::text();
    let rail = veil(0.12);
    let tick = veil(0.22);
    let value = if g.abs() < 0.05 {
        "0".to_owned()
    } else if mobile && (g - g.round()).abs() < 0.05 {
        format!("{:+.0}", g.round())
    } else {
        format!("{g:+.1}")
    };
    let mx = band_w * 0.5;
    let hz = if mobile { HZ_LABELS_COMPACT[i] } else { HZ_LABELS[i] };
    let mono = if mobile { rune::TextStyle::new(10.0, 500.0).family(th::SANS).lh(12.0).features("'tnum' 1") } else { th::MONO };

    let slider = el()
        .key(format!("eq-{i}"))
        .role("slider")
        .label(format!("{hz} Hz"))
        .w(band_w)
        .h(eq_h)
        .cursor(Cursor::Pointer)
        .on_drag(move |s: &mut State, d: &mut Drag, _tx: &mut Tx| {
            if d.cancelled() {
                return;
            }
            let f = ((d.y - EQ_PAD) / usable).clamp(0.0, 1.0);
            let mut gain = ((0.5 - f) * 2.0 * MAX_GAIN_DB * 2.0).round() / 2.0;
            if gain.abs() <= 0.5 {
                gain = 0.0;
            }
            if (s.player.eq.gains_db[i] - gain).abs() > f32::EPSILON {
                s.player.eq.gains_db[i] = gain;
                s.apply_eq();
            }
        })
        .touch_drags_at_once()
        .child(el().absolute(mx - 1.0, EQ_PAD).w(2.0).h(usable).radius(1.0).fill(rail))
        .child(el().absolute(mx - 5.0, mid_y - 0.5).w(10.0).h(1.0).fill(tick))
        .child(el().absolute(mx - 1.5, top).w(3.0).h(height.max(0.5)).radius(1.5).fill(color))
        .child(el().absolute(mx - 5.5, knob_y - 5.5).w(11.0).h(11.0).radius(5.5).fill(color));

    let mut c = col().key(format!("eq-col-{i}")).gap(4.0).items_center();
    c = if mobile { c.grow(1.0).min_w(0.0) } else { c.w(EQ_W) };
    c.child(label(value, mono, th::text2())).child(slider).child(label(hz, mono, th::text3()))
}

fn equalizer(s: &State, k: &rune_kit::Kit) -> El {
    let lang = s.lang;
    let enabled = s.player.eq.enabled;
    let on = toggle(k, enabled, S::EqEnabled.get(lang), |s| {
        s.player.eq.enabled = !s.player.eq.enabled;
        s.apply_eq();
    });
    let mut rows = vec![item(S::EqEnabled.get(lang), None, on)];
    if enabled {
        let current = s.player.eq.preset_name().map_or_else(|| "—".to_owned(), |n| preset_label(n, lang));
        let open = s.popover_open && matches!(s.popover, Some(Popover::EqPreset { .. }));
        let presets = kit::btn_select("eq-preset", &current, 152.0, open).on_press(|s: &mut State| s.open_popover(Popover::EqPreset { anchor: "eq-preset".into() }));
        let reset = kit::btn_small("eq-reset", S::EqReset.get(lang), None).on_press(|s: &mut State| {
            s.player.eq.gains_db = [0.0; BANDS];
            s.player.eq.preamp_db = 0.0;
            s.apply_eq();
        });
        let mobile = kit::is_mobile();
        let bands = if mobile {
            row().w_full().px(4.0).pt(12.0).pb(12.0).children((0..BANDS).map(|i| eq_band(s, i, true)))
        } else {
            row().w_full().px(4.0).pt(12.0).pb(10.0).justify_between().children((0..BANDS).map(|i| eq_band(s, i, false)))
        };
        rows.push(item_responsive(S::EqPreset.get(lang), None, row().gap(8.0).items_center().child(presets).child(reset)));
        rows.push(bands);
    }
    group("set-eq", Some(S::Equalizer.get(lang)), rows, None)
}
