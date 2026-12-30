use rune::{Align, Cursor, El, TextStyle, col, icon, row};

use crate::app::State;
use crate::i18n::{Lang, S};
use crate::store::QualityPref;
use crate::theme as th;
use crate::ui::np::icons as np_icons;
use crate::ui::{
    icons,
    kit::{self, GlowPress as _, Hover as _, label},
};

fn modal_desc(text: impl Into<String>) -> El {
    label(text.into(), TextStyle::new(13.5, 430.0).family(th::SANS).lh(19.0), th::text2()).wrap().w_full().align(Align::Center)
}

pub fn download_confirm(s: &State, w: f32, _h: f32) -> El {
    let tracks = s.download_confirm.as_deref().unwrap_or(&[]);
    let count = tracks.len();
    let total_secs: u64 = tracks.iter().map(|t| t.duration_ms.unwrap_or(195_000) / 1000).sum();
    let lang = s.lang;

    let summary_text = if total_secs > 0 { format!("{} · {}", lang.tracks(count), lang.duration(total_secs)) } else { lang.tracks(count) };
    let summary = modal_desc(summary_text);

    let quality_section = col().key("download-quality-section").w_full().gap(6.0).child(download_quality_choice(s, total_secs));

    kit::dialog_head(
        "download-confirm",
        w,
        S::DownloadConfirm.get(lang),
        Some(summary),
        vec![quality_section],
        vec![
            kit::btn_modal_cancel("download-cancel", S::Cancel.get(lang)).on_press(|s: &mut State| s.cancel_download()),
            kit::btn_modal_primary("download-accept", S::Download.get(lang), None).on_press(|s: &mut State| s.confirm_download()),
        ],
        State::cancel_download,
    )
}

fn download_quality_choice(s: &State, total_secs: u64) -> El {
    let lang = s.lang;
    let mut choice = col().key("download-quality").w_full().gap(4.0);
    for (quality, desc, kbps) in
        [(QualityPref::Saver, S::QualitySaverDesc, 64_u64), (QualityPref::Balanced, S::QualityBalancedDesc, 192_u64), (QualityPref::Best, S::QualityBestDesc, 680_u64)]
    {
        let on = s.download_quality == quality;
        let title = np_icons::quality_label(quality).get(lang);
        let approx_bytes = total_secs.saturating_mul(kbps * 1000 / 8);
        let size_el = (total_secs > 0).then(|| label(lang.approx_size(approx_bytes), th::MONO, if on { th::text2() } else { th::text3() }));
        let check = row().w(16.0).h_full().center().children(on.then(|| icon(&icons::CHECK, 14.0).color(th::text())));
        let text_col = col()
            .grow(1.0)
            .min_w(0.0)
            .gap(1.0)
            .child(label(title, if on { th::BODY_M } else { th::BODY }, if on { th::text() } else { th::text2() }).truncate())
            .child(label(desc.get(lang), th::SMALL, th::text3()).truncate());

        let item = row()
            .key(format!("download-q-{quality:?}"))
            .role("radio")
            .label(title)
            .checked(on)
            .w_full()
            .h(50.0)
            .pl(14.0)
            .pr(12.0)
            .gap(10.0)
            .radius(14.0)
            .continuous_corners()
            .items_center()
            .cursor(Cursor::Pointer)
            .fill(if on { th::glass_hover() } else { rune::Color::TRANSPARENT })
            .hov(th::glass_fill())
            .glow_press(14.0)
            .on_press(move |s: &mut State| s.download_quality = quality)
            .child(text_col)
            .children(size_el)
            .child(check);
        choice = choice.child(item);
    }
    choice
}

pub fn delete_download_confirm(s: &State, w: f32, _h: f32) -> El {
    let lang = s.lang;
    let count = s.delete_download_confirm.as_ref().map_or(0, Vec::len);
    let batch = count > 1;
    let title = if batch { S::DeleteDownloadsConfirm } else { S::DeleteDownloadConfirm };
    let desc = match (lang, batch) {
        (Lang::Ru, true) => format!("Скачанные файлы ({count}) будут удалены с этого устройства."),
        (Lang::Ru, false) => "Файл будет удалён с этого устройства. Его можно скачать снова позже.".to_owned(),
        (Lang::En, true) => format!("Downloaded files ({count}) will be removed from this device."),
        (Lang::En, false) => "The file will be removed from this device. You can download it again later.".to_owned(),
    };
    let verb = match lang {
        Lang::Ru => "Удалить",
        Lang::En => "Delete",
    };
    kit::dialog_head(
        "delete-download-confirm",
        w,
        title.get(lang),
        Some(modal_desc(desc)),
        vec![],
        vec![
            kit::btn_modal_cancel("delete-download-cancel", S::Cancel.get(lang)).on_press(|s: &mut State| s.cancel_delete_download()),
            kit::btn_modal_danger("delete-download-accept", verb, None).on_press(|s: &mut State| s.confirm_delete_download()),
        ],
        State::cancel_delete_download,
    )
}

pub fn name_dialog(s: &State, w: f32) -> El {
    let lang = s.lang;
    let edit_target = match &s.name_dialog {
        Some(crate::playlists::NamePurpose::Edit { uid, kind, .. }) => Some((*uid, *kind)),
        _ => None,
    };
    let (title, action) = if edit_target.is_some() { (S::EditPlaylist, S::Save) } else { (S::NewPlaylist, S::Create) };
    let p = s.pal();
    let input_style = if kit::is_mobile() { TextStyle::new(16.0, 480.0).family(th::SANS).lh(22.0) } else { th::BODY };
    let name_field = rune::text_input(&s.name_edit, input_style)
        .key("name-field")
        .single_line()
        .grow(1.0)
        .min_w(0.0)
        .label(S::PlaylistName.get(lang))
        .color(th::text())
        .placeholder(S::PlaylistName.get(lang), th::text3())
        .caret(s.caret_color(s.name_edit.focused, p.accent), p.accent.alpha(0.30))
        .on_edit(|s: &mut State| &mut s.name_edit)
        .on_submit(|s: &mut State, _tx: &mut rune::Tx| s.submit_name());
    let mut fields = Vec::new();
    if let Some((uid, kind)) = edit_target {
        let (preview_cover, has_custom_cover) = if s.page == crate::app::Page::Playlist(uid, kind) {
            (s.detail.cover.clone(), s.detail.playlist_cover_custom)
        } else if let crate::app::Load::Ready(v) = &s.library.playlists {
            v.iter()
                .find(|pl| pl.owner_uid() == uid && pl.kind == kind)
                .map(|pl| (pl.cover_template().map(str::to_owned), pl.cover.as_ref().is_some_and(|c| c.custom)))
                .unwrap_or((None, false))
        } else {
            (None, false)
        };
        let cover_btn_label = if has_custom_cover { S::ChangeCover } else { S::ChooseCover }.get(lang);
        let mut cover_actions =
            row().gap(8.0).items_center().flex_wrap().child(kit::btn_small("name-cover-pick", cover_btn_label, None).on_press(move |_s: &mut State, tx: &mut rune::Tx| {
                let opts = rune::FileDialogOptions { title: cover_btn_label.to_owned(), ..Default::default() }.filter(S::ImageFiles.get(lang), &["png", "jpg", "jpeg", "webp"]);
                tx.pick_file(opts, move |s: &mut State, res, _tx: &mut rune::Tx| {
                    if let Ok(Some(handle)) = res {
                        s.set_playlist_cover_handle(uid, kind, handle);
                    }
                });
            }));
        if has_custom_cover {
            cover_actions = cover_actions.child(kit::btn_small("name-cover-clear", S::RemoveCover.get(lang), None).on_press(move |s: &mut State| {
                s.clear_playlist_cover(uid, kind);
            }));
        }
        fields.push(
            row()
                .key("name-cover-row")
                .w_full()
                .gap(12.0)
                .items_center()
                .child(kit::cover(s, preview_cover.as_deref(), 64.0, 12.0))
                .child(col().grow(1.0).min_w(0.0).gap(6.0).child(label(S::PlaylistCover.get(lang), th::SMALL, th::text2())).child(cover_actions)),
        );
    }
    let field_r = if kit::is_mobile() { 14.0 } else { 12.0 };
    let field_h = if kit::is_mobile() { 44.0 } else { 40.0 };
    fields.push(
        kit::field_surface(row().key("name-field-box").w_full().h(field_h).px(14.0).items_center().clip_rounded(field_r))
            .radius(field_r)
            .child(row().grow(1.0).min_w(0.0).h_full().items_center().clip_rounded(0.0).child(name_field)),
    );
    if edit_target.is_some() {
        let desc_field = rune::text_input(&s.desc_edit, input_style)
            .key("desc-field")
            .single_line()
            .grow(1.0)
            .min_w(0.0)
            .label(S::Description.get(lang))
            .color(th::text())
            .placeholder(S::PlaylistDescPlaceholder.get(lang), th::text3())
            .caret(s.caret_color(s.desc_edit.focused, p.accent), p.accent.alpha(0.30))
            .on_edit(|s: &mut State| &mut s.desc_edit)
            .on_submit(|s: &mut State, _tx: &mut rune::Tx| s.submit_name());
        fields.push(
            kit::field_surface(row().key("desc-field-box").w_full().h(field_h).px(14.0).items_center().clip_rounded(field_r))
                .radius(field_r)
                .child(row().grow(1.0).min_w(0.0).h_full().items_center().clip_rounded(0.0).child(desc_field)),
        );
    }
    let empty = s.name_edit.text.trim().is_empty();
    let accept_btn = if empty {
        kit::btn_modal_primary_enabled("name-accept", action.get(lang), None, false)
    } else {
        kit::btn_modal_primary_enabled("name-accept", action.get(lang), None, true).on_press(|s: &mut State| s.submit_name())
    };
    kit::dialog(
        "name-dialog",
        w,
        title.get(lang),
        fields,
        vec![kit::btn_modal_cancel("name-cancel", S::Cancel.get(lang)).on_press(|s: &mut State| s.close_name_dialog()), accept_btn],
        State::close_name_dialog,
    )
}

pub fn delete_playlist_confirm(s: &State, w: f32) -> El {
    let lang = s.lang;
    let name = s.delete_playlist_confirm.as_ref().map(|(_, _, t)| t.trim()).unwrap_or("");
    let desc = if name.is_empty() { S::DeletePlaylistNote.get(lang).to_owned() } else { S::DeletePlaylistNamedNote.get(lang).replace("{}", name) };
    kit::dialog_head(
        "delete-playlist",
        w,
        S::DeletePlaylistTitle.get(lang),
        Some(modal_desc(desc)),
        vec![],
        vec![
            kit::btn_modal_cancel("delete-playlist-cancel", S::Cancel.get(lang)).on_press(|s: &mut State| s.delete_playlist_confirm = None),
            kit::btn_modal_danger("delete-playlist-accept", S::DeletePlaylist.get(lang), None).on_press(|s: &mut State| s.delete_playlist()),
        ],
        |s| s.delete_playlist_confirm = None,
    )
}
