use rune::{El, row};

use super::{group, item, item_responsive, toggle};
use crate::app::{SantaState, State, ToastAction, ToastKind};
use crate::i18n::S;
use crate::ui::kit;

pub(super) fn dev(s: &State, k: &rune_kit::Kit) -> Vec<El> {
    let lang = s.lang;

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
    let ny_pre_lbl = format!("{ny_year} (До)");
    let ny_post_lbl = format!("{ny_year} (После)");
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
        }))
        .child(kit::btn_small("dev-snow-add", S::DevAddSnow.get(lang), None).on_press(|_s: &mut State| {
            crate::fx::add_snow_minutes(5.0);
        }));

    let reset_ny = kit::btn_small("dev-ny-reset", S::ResetFolder.get(lang), None).on_press(|s: &mut State| {
        s.santa_state = SantaState::Idle;
        s.santa_edit.clear();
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
            let track = s.current().cloned().unwrap_or_else(|| ym_api::Track {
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
            let msg = s.tr(S::LyricCopied);
            s.toast(msg);
        }))
        .child(kit::btn_small("dev-toast-err", S::DevToastError.get(lang), None).on_press(|s: &mut State| {
            let msg = s.tr(S::OfflineOnlyTrack);
            s.toast_error(msg);
        }));

    let mock_on = matches!(s.update, crate::update::Ui::Ready(_));
    let mock_update = toggle(k, mock_on, S::DevUpdateMock.get(lang), |s| {
        if matches!(s.update, crate::update::Ui::Ready(_)) {
            s.update = crate::update::Ui::Idle;
        } else {
            s.update = crate::update::Ui::Ready(glint_update::ReleaseInfo {
                version: format!("{}-dev", env!("CARGO_PKG_VERSION")),
                page_url: format!("https://github.com/orphytype/glint/releases/tag/v{}", env!("CARGO_PKG_VERSION")),
                notes: "Dev test update notification.".into(),
            });
        }
    });

    vec![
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
            vec![item_responsive(S::DevToasts.get(lang), None, toast_btns), item(S::DevUpdateMock.get(lang), Some(S::DevUpdateMockNote.get(lang)), mock_update)],
            None,
        ),
    ]
}
