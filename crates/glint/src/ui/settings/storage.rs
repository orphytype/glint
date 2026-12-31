use rune::{Align, Cursor, El, Icon, Tx, col, el, row};

use super::{app_mark, danger_btn, figure, found_mark, group, item, item_below, item_responsive, toggle};
use crate::app::State;
use crate::i18n::{Lang, S};
use crate::theme::{self as th, veil};
use crate::ui::{
    icons,
    kit::{self, Hover as _, label},
};

const TOTAL: rune::TextStyle = rune::TextStyle::new(26.0, 620.0).family(th::SANS).tracking(-0.5).lh(32.0).features("'tnum' 1");
const STORE_HUES: [u32; 3] = [0x5e5ce6, 0x30b158, 0xff9f0a];
const REPO: &str = "https://github.com/orphytype/glint";
const DONATE_URL: &str = "https://pay.cloudtips.ru/p/4516ec71";

fn donate_qr_pixels() -> &'static rune::Pixels {
    static QR: std::sync::OnceLock<rune::Pixels> = std::sync::OnceLock::new();
    QR.get_or_init(|| {
        let px = rune::Pixels::new();
        if let Some(img) = crate::art::decode(include_bytes!("../../../assets/donate-qr.png"), 240) {
            px.set(img.width, img.height, img.rgba);
        }
        px
    })
}

fn size(bytes: u64, lang: Lang) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let ru = lang == Lang::Ru;
    let b = bytes as f64;
    let (n, unit) = if b >= GB {
        (format!("{:.1}", b / GB), if ru { "ГБ" } else { "GB" })
    } else if b >= MB {
        (format!("{:.1}", b / MB), if ru { "МБ" } else { "MB" })
    } else if b >= KB {
        (format!("{:.0}", b / KB), if ru { "КБ" } else { "KB" })
    } else {
        (bytes.to_string(), if ru { "Б" } else { "B" })
    };
    let n = if ru { n.replace('.', ",") } else { n };
    format!("{n}\u{a0}{unit}")
}

fn delete_content(s: &mut State) {
    if let Some(d) = &s.cache {
        let _ = d.clear();
    }
    s.art.clear_raw();
    s.wipe_downloads();
    s.disk_usage.set((0, 0, 0, f64::NEG_INFINITY));
    s.disk_usage_busy.set(false);
}

pub(super) fn storage(s: &State) -> Vec<El> {
    let lang = s.lang;
    let (images, audio, metadata) = {
        let (images, audio, metadata, at) = s.disk_usage.get();
        if s.now - at < 5.0 || s.disk_usage_busy.get() {
            (images, audio, metadata)
        } else if let Some(app) = s.app.clone() {
            s.disk_usage_busy.set(true);
            let cache = s.cache.clone();
            let downloads = s.download_store.clone();
            let spawned = std::thread::Builder::new().name("glint-disk-usage".into()).spawn(move || {
                let images = cache.as_ref().map_or(0, |d| d.total_bytes());
                let (audio, metadata) = downloads.as_ref().map_or((0, 0), |d| d.usage());
                app.update(move |s, _tx| {
                    s.disk_usage.set((images, audio, metadata, s.now));
                    s.disk_usage_busy.set(false);
                });
            });
            if spawned.is_err() {
                s.disk_usage_busy.set(false);
            }
            (images, audio, metadata)
        } else {
            let images = s.cache.as_ref().map_or(0, |d| d.total_bytes());
            let (audio, metadata) = s.download_store.as_ref().map_or((0, 0), |d| d.usage());
            s.disk_usage.set((images, audio, metadata, s.now));
            (images, audio, metadata)
        }
    };
    let total = images + audio + metadata;
    let kinds = [(S::CacheImages, images), (S::CacheAudio, audio), (S::CacheMetadata, metadata)];

    let mut bar = row().key("store-bar").w_full().h(10.0).radius(5.0).gap(2.0).fill(veil(0.06));
    if total > 0 {
        let nonzero: Vec<(usize, u64)> = kinds.iter().enumerate().filter(|(_, (_, b))| *b > 0).map(|(i, (_, b))| (i, *b)).collect();
        let last = nonzero.len().saturating_sub(1);
        for (pos, (i, bytes)) in nonzero.into_iter().enumerate() {
            let l = if pos == 0 { 5.0 } else { 0.0 };
            let r = if pos == last { 5.0 } else { 0.0 };
            bar = bar.child(el().key(format!("store-bar-{i}")).h_full().min_w(5.0).grow(bytes as f32 / total as f32).corners([l, r, r, l]).fill(th::rgb(STORE_HUES[i])));
        }
    }
    let legend = row().w_full().gap(16.0).flex_wrap().children(kinds.iter().enumerate().map(|(i, (name, bytes))| {
        row()
            .gap(6.0)
            .items_center()
            .child(el().w(7.0).h(7.0).radius(3.5).fill(th::rgb(STORE_HUES[i])))
            .child(label(name.get(lang).to_owned(), th::SMALL, th::text2()))
            .child(figure(size(*bytes, lang)))
    }));
    let delete = if total > 0 {
        danger_btn("content-delete", S::DeleteContent.get(lang)).on_press(|s: &mut State| {
            delete_content(s);
            let text = s.tr(S::ContentDeleted);
            s.toast(text);
        })
    } else {
        figure(S::HistoryEmpty.get(lang).to_owned())
    };
    let used = col()
        .key("store-used")
        .w_full()
        .padding(16.0)
        .gap(14.0)
        .radius(crate::ui::design::card_r())
        .continuous_corners()
        .fill(th::glass_fill())
        .children(found_mark("store-used"))
        .child(
            row()
                .w_full()
                .items_center()
                .justify_between()
                .child(col().gap(2.0).child(label(S::StorageUsed.get(lang).to_owned(), crate::ui::design::row_sub(), th::text3())).child(label(
                    size(total, lang),
                    TOTAL,
                    th::text(),
                )))
                .child(delete),
        )
        .child(bar)
        .child(legend);

    let used_block = if kit::is_mobile() {
        col().key("store-used-wrap").w_full().child(label(S::Storage.get(lang).to_owned(), crate::ui::design::section_cap(), th::text3()).pl(12.0).pb(8.0)).child(used)
    } else {
        used
    };
    let mut out = vec![used_block];
    if super::is_desktop_ui() {
        let cur_path = s.settings.custom_cache_dir.clone().unwrap_or_else(|| S::DefaultFolder.get(lang).to_owned());
        let choose = kit::btn_small("cache-dir-pick", S::ChooseFolder.get(lang), Some(&icons::FOLDER)).on_press(|s: &mut State, tx: &mut Tx| {
            let mut opts = rune::FileDialogOptions { title: S::CacheFolder.get(s.lang).into(), ..Default::default() };
            if let Some(dir) = s.store.cache_root() {
                opts.directory = Some(dir.to_path_buf());
            }
            tx.open_folder(opts, |s: &mut State, res, _| {
                if let Ok(Some(path)) = res {
                    s.set_custom_cache_dir(Some(path.to_string_lossy().into_owned()));
                }
            });
        });
        let mut ctls = row().gap(8.0).items_center().child(choose);
        if s.settings.custom_cache_dir.is_some() {
            ctls = ctls.child(kit::btn_small("cache-dir-reset", S::ResetFolder.get(lang), None).on_press(|s: &mut State| s.set_custom_cache_dir(None)));
        }
        out.push(group("set-cache-dir", None, vec![item_responsive(S::CacheFolder.get(lang), Some(&cur_path), ctls)], None));
    }
    out.push(super::general::history(s));
    out
}

fn updates(s: &State, k: &rune_kit::Kit) -> El {
    use crate::update::Ui;
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let check = || kit::btn_small("update-check", S::CheckNow.get(lang), None).on_press(|s: &mut State| s.check_updates(true));
    let page = |url: String| {
        kit::btn_small("update-page", S::UpdateReleasePage.get(lang), Some(&icons::EXTERNAL)).on_press(move |_s: &mut State, tx: &mut Tx| {
            let _ = tx.open_url(&url);
        })
    };
    let installable = s.update_method.can_install();
    let mut progress_frac: Option<f32> = None;
    let mut notes_preview: Option<String> = None;
    let mut is_error = false;
    let (status, note, control): (String, Option<String>, El) = match &s.update {
        Ui::Idle => (S::UpdateIdleNote.get(lang).to_owned(), None, check()),
        Ui::Checking => (
            S::UpdateChecking.get(lang).to_owned(),
            None,
            row().h(crate::ui::design::btn_sm_h()).px(6.0).items_center().child(kit::spin(rune::icon(&icons::SPINNER, 17.0).color(th::text2()))),
        ),
        Ui::Latest => (S::UpToDate.get(lang).to_owned(), None, check()),
        Ui::Failed(why) => {
            is_error = true;
            let mut buttons = row()
                .gap(8.0)
                .items_center()
                .flex_wrap()
                .child(kit::btn_small_primary("update-retry", S::UpdateRetry.get(lang), Some(&icons::UPDATE_RING)).on_press(|s: &mut State| s.retry_update()));
            if let Some(url) = s.last_update_page_url() {
                buttons = buttons.child(page(url));
            }
            (why.get(lang).to_owned(), None, buttons)
        }
        Ui::Available(r) => {
            if !r.notes.is_empty() {
                notes_preview = Some(r.notes.clone());
            }
            let mut buttons = row().gap(8.0).items_center().flex_wrap();
            if cfg!(target_os = "android") && installable {
                buttons = buttons
                    .child(kit::btn_small_primary("update-install", S::UpdateDownload.get(lang), Some(&icons::DOWNLOAD)).on_press(|s: &mut State| s.install_update()))
                    .child(page(r.page_url.clone()));
            } else {
                buttons = buttons.child(page(r.page_url.clone()));
            }
            let note = (!cfg!(target_os = "android") || !installable).then(|| S::UpdateManual.get(lang).to_owned());
            (format!("{} {}", S::UpdateAvailable.get(lang), r.version), note, buttons)
        }
        Ui::NeedsPermission(r) => {
            let buttons = row()
                .gap(8.0)
                .items_center()
                .flex_wrap()
                .child(kit::btn_small_primary("update-perm", S::UpdateOpenSettings.get(lang), Some(&icons::EXTERNAL)).on_press(|s: &mut State| s.open_update_permission_settings()))
                .child(kit::btn_small("update-install", S::UpdateInstallApk.get(lang), Some(&icons::UPDATE_RING)).on_press(|s: &mut State| s.install_update()))
                .child(page(r.page_url.clone()));
            (S::UpdateNeedsPermTitle.get(lang).to_owned(), Some(S::UpdateNeedsPermSub.get(lang).to_owned()), buttons)
        }
        Ui::Ready(r) => {
            if !r.notes.is_empty() {
                notes_preview = Some(r.notes.clone());
            }
            let mut buttons = row().gap(8.0).items_center().flex_wrap();
            if cfg!(target_os = "android") && installable {
                buttons = buttons
                    .child(kit::btn_small_primary("update-install", S::UpdateInstallApk.get(lang), Some(&icons::UPDATE_RING)).on_press(|s: &mut State| s.install_update()))
                    .child(page(r.page_url.clone()));
                (format!("{} {}", S::UpdateDownloaded.get(lang), r.version), Some(S::UpdateDownloadedSub.get(lang).to_owned()), buttons)
            } else {
                buttons = buttons
                    .child(kit::btn_small_primary("update-install", S::UpdateRestart.get(lang), Some(&icons::UPDATE_RING)).on_press(|s: &mut State| s.install_update()))
                    .child(page(r.page_url.clone()));
                (format!("{} {}", S::UpdateReady.get(lang), r.version), Some(S::UpdateReadySub.get(lang).to_owned()), buttons)
            }
        }
        Ui::Downloading { release, done, total, verifying } => {
            let frac = if *verifying {
                1.0
            } else if *total > 0 {
                (*done as f32 / *total as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            progress_frac = Some(frac);
            let sub = if *verifying {
                S::UpdateVerifying.get(lang).to_owned()
            } else if *total > 0 {
                let pct = (frac * 100.0).round() as u32;
                format!("{} / {} · {pct}%", size(*done, lang), size(*total, lang))
            } else {
                size(*done, lang)
            };
            let title = format!("{} {}", S::UpdateDownloading.get(lang), release.version);
            let spin = row().h(crate::ui::design::btn_sm_h()).px(6.0).items_center().child(kit::spin(rune::icon(&icons::SPINNER, 17.0).color(th::text2())));
            (title, Some(sub), spin)
        }
        Ui::Installing => {
            let sub = cfg!(target_os = "android").then(|| S::UpdateConfirmAndroid.get(lang).to_owned());
            let spin = row().h(crate::ui::design::btn_sm_h()).px(6.0).items_center().child(kit::spin(rune::icon(&icons::SPINNER, 17.0).color(th::text2())));
            (S::UpdateInstalling.get(lang).to_owned(), sub, spin)
        }
    };
    let title_col = if is_error { th::rgb(if th::light() { 0xd93a2b } else { 0xff6b5e }) } else { th::text() };
    let mut says = col().min_w(0.0).gap(3.0).child(label(status, crate::ui::design::row_title(), title_col).wrap().align(Align::Start));
    if !mobile {
        says = says.grow(1.0);
    }
    if let Some(n) = note {
        says = says.child(label(n, crate::ui::design::row_sub(), th::text2()).wrap().align(Align::Start));
    }
    let progress_bar = progress_frac.map(|frac| {
        let pct = frac.clamp(0.03, 1.0);
        row()
            .key("update-progress-bar")
            .w_full()
            .h(6.0)
            .radius(3.0)
            .fill(veil(0.10))
            .child(el().h_full().grow(pct).radius(3.0).fill(th::solid()))
            .children((pct < 0.999).then(|| el().h_full().grow((1.0 - pct).max(0.001))))
    });
    let notes_box = notes_preview.and_then(|txt| {
        let parsed = glint_core::release_notes::parse(&txt);
        parsed.sections.iter().any(|s| !s.items.is_empty()).then(|| {
            col()
                .key("update-notes")
                .w_full()
                .max_h(190.0)
                .scroll(rune::ScrollSpec { stick_bottom: false })
                .px(12.0)
                .py(10.0)
                .radius(12.0)
                .continuous_corners()
                .fill(veil(0.045))
                .child(super::whats_new::notes_view(&parsed, lang, true))
        })
    });
    let pad_y = if crate::ui::design::is_touch() { 11.0 } else { 8.0 };
    let now = if mobile || progress_bar.is_some() || notes_box.is_some() {
        let mut block = col().key("set-version").w_full().px(2.0).py(pad_y).gap(10.0).children(found_mark("set-version"));
        if !mobile && progress_bar.is_some() {
            block = block.child(row().w_full().gap(16.0).items_center().child(says).child(control)).children(progress_bar);
        } else {
            block = block.child(says).children(progress_bar).children(notes_box).child(row().w_full().min_w(0.0).child(control));
        }
        block
    } else {
        row().key("set-version").w_full().min_h(48.0).px(2.0).py(pad_y).gap(16.0).items_center().children(found_mark("set-version")).child(says).child(control)
    };
    let auto = toggle(k, s.settings.auto_update, S::AutoUpdate.get(lang), |s| {
        s.set_auto_update(!s.settings.auto_update);
    });
    group("set-update", Some(S::Updates.get(lang)), vec![now, item(S::AutoUpdate.get(lang), None, auto)], None)
}

fn link_row(key: &str, ic: &'static Icon, name: &str, url: &'static str) -> El {
    row()
        .key(key.to_owned())
        .role("link")
        .label(name)
        .w_full()
        .min_h(46.0)
        .px(10.0)
        .ml(-8.0)
        .gap(12.0)
        .radius(12.0)
        .continuous_corners()
        .items_center()
        .cursor(Cursor::Pointer)
        .hov(th::glass_fill())
        .press(th::glass_hover())
        .hov_group()
        .on_press(move |_s: &mut State, tx: &mut Tx| {
            let _ = tx.open_url(url);
        })
        .children(found_mark(key))
        .child(rune::icon(ic, if crate::ui::design::is_touch() { 17.0 } else { 15.0 }).color(th::text2()))
        .child(label(name.to_owned(), crate::ui::design::row_title(), th::text()).grow(1.0).min_w(0.0))
        .child(rune::icon(&icons::EXTERNAL, 14.0).color(th::text3()).gcol(th::text2()))
}

pub(super) fn about(s: &State, k: &rune_kit::Kit) -> Vec<El> {
    let lang = s.lang;
    let version = row().h(20.0).px(8.0).radius(10.0).center().fill(veil(0.07)).child(label(format!("v{}", env!("CARGO_PKG_VERSION")), th::MONO, th::text2()));
    let whats_new_btn = kit::btn_small("set-whats-new", S::WhatsNew.get(lang), None).on_press(|s: &mut State| s.open_whats_new());
    let hero_main = row().gap(14.0).items_center().child(app_mark(48.0)).child(
        col()
            .grow(1.0)
            .min_w(0.0)
            .gap(3.0)
            .child(row().gap(8.0).items_center().child(label("Glint".to_owned(), crate::ui::design::row_title(), th::text())).child(version))
            .child(label(S::AboutText.get(lang).to_owned(), crate::ui::design::row_sub(), th::text2()).truncate()),
    );
    let hero = if kit::is_mobile() {
        col()
            .key("set-about")
            .w_full()
            .px(16.0)
            .py(16.0)
            .gap(12.0)
            .radius(crate::ui::design::card_r())
            .continuous_corners()
            .fill(th::glass_fill())
            .children(found_mark("set-about"))
            .child(hero_main.w_full())
            .child(row().w_full().child(whats_new_btn))
    } else {
        row()
            .key("set-about")
            .w_full()
            .px(16.0)
            .py(16.0)
            .gap(14.0)
            .radius(crate::ui::design::card_r())
            .continuous_corners()
            .fill(th::glass_fill())
            .items_center()
            .children(found_mark("set-about"))
            .child(hero_main.grow(1.0).min_w(0.0))
            .child(whats_new_btn)
    };
    let fps_toggle = toggle(k, s.settings.show_fps, S::ShowFps.get(lang), |s| {
        s.settings.show_fps = !s.settings.show_fps;
        if s.settings.show_fps {
            crate::fx::reset_fps();
            s.fps_avg = 0.0;
            s.fps_low1 = 0.0;
            s.fps_disp = (0, 0);
            s.lives.fps_hud.set("— FPS");
        }
        s.mark_settings_dirty();
    });
    let log_toggle = toggle(k, s.settings.logging, S::DiagLogs.get(lang), |s| {
        s.settings.logging = !s.settings.logging;
        crate::diag_log::set_enabled(s.settings.logging);
        if s.settings.logging {
            crate::diag_log::write_system(&s.settings, s.update_method, s.win_size.get());
        }
        s.mark_settings_dirty();
    });
    let log_bytes = crate::diag_log::total_bytes();
    let mut diag_rows = vec![item(S::ShowFps.get(lang), None, fps_toggle), item(S::DiagLogs.get(lang), None, log_toggle)];
    if s.settings.logging || log_bytes > 0 {
        let sz_txt = size(log_bytes, lang);
        let view_lbl = if s.log_viewer_open { S::HideLogs.get(lang) } else { S::ViewLogs.get(lang) };
        let view_btn = kit::btn_small("logs-view", view_lbl, Some(&icons::EYE)).on_press(|s: &mut State| {
            s.log_viewer_open = !s.log_viewer_open;
            if s.log_viewer_open {
                s.refresh_log_preview();
            }
        });
        let copy_btn = (log_bytes > 0).then(|| {
            kit::btn_small("logs-copy", S::CopyLogs.get(lang), Some(&icons::COPY)).on_press(|s: &mut State, tx: &mut Tx| {
                let text = crate::diag_log::read_full_export();
                if !text.is_empty() {
                    tx.copy(text);
                    let msg = s.tr(S::LogsCopied);
                    s.toast_in(crate::app::ToastGroup::Clipboard, msg);
                }
            })
        });
        let export_btn = (log_bytes > 0 && !cfg!(target_os = "android")).then(|| {
            kit::btn_small("logs-export", S::ExportLogs.get(lang), Some(&icons::DOWNLOAD)).on_press(|s: &mut State, tx: &mut Tx| {
                s.export_logs(tx);
            })
        });
        let open_btn = (!cfg!(target_os = "android"))
            .then(|| kit::btn_small("logs-open", S::OpenLogs.get(lang), Some(&icons::FOLDER)).on_press(|s: &mut State, tx: &mut Tx| s.open_logs_folder(tx)));
        let clear_btn = (log_bytes > 0).then(|| {
            kit::btn_small("logs-clear", S::ClearShort.get(lang), Some(&icons::TRASH)).on_press(|s: &mut State| {
                crate::diag_log::clear();
                s.log_preview.clear();
                let text = s.tr(S::LogsCleared);
                s.toast_in(crate::app::ToastGroup::Storage, text);
            })
        });
        let log_actions = row().w_full().gap(8.0).items_center().flex_wrap().child(view_btn).children(copy_btn).children(export_btn).children(open_btn).children(clear_btn);
        diag_rows.push(item_below(S::DiagLogFiles.get(lang), Some(&sz_txt), log_actions));
        if s.log_viewer_open {
            let preview_text = if s.log_preview.is_empty() { S::LogsEmpty.get(lang).to_owned() } else { s.log_preview.clone() };
            let refresh_btn = kit::btn_small("logs-refresh", S::RefreshLogs.get(lang), None).on_press(|s: &mut State| s.refresh_log_preview());
            let viewer = col()
                .key("logs-viewer")
                .w_full()
                .px(crate::ui::design::row_pad_x())
                .pb(12.0)
                .gap(8.0)
                .child(col().key("logs-viewer-scroll").w_full().max_h(220.0).padding(10.0).radius(10.0).fill(veil(0.05)).scroll(rune::ScrollSpec { stick_bottom: true }).child(
                    label(preview_text, rune::TextStyle::new(11.0, 450.0).family(th::SANS).tracking(0.2).lh(15.0).features("'tnum' 1"), th::text2()).wrap().align(Align::Start),
                ))
                .child(row().w_full().justify_end().child(refresh_btn));
            diag_rows.push(viewer);
        }
    }
    let diagnostics = group("set-diag", Some(S::Diagnostics.get(lang)), diag_rows, None);
    let links = group(
        "set-links",
        Some(S::Links.get(lang)),
        vec![
            link_row("set-source", &icons::CODE, S::SourceCode.get(lang), REPO),
            link_row("set-issues", &icons::BUG, S::ReportIssue.get(lang), "https://github.com/orphytype/glint/issues"),
            link_row("set-license", &icons::LICENSE, S::License.get(lang), "https://github.com/orphytype/glint/blob/main/LICENSE"),
        ],
        None,
    );
    let donate_btn = kit::btn_small("set-donate-open", S::SupportDevAction.get(lang), Some(&icons::EXTERNAL)).on_press(|_s: &mut State, tx: &mut Tx| {
        let _ = tx.open_url(DONATE_URL);
    });
    let qr_box = el()
        .key("set-donate-qr")
        .role("link")
        .label(S::SupportDevAction.get(lang))
        .w(88.0)
        .h(88.0)
        .padding(5.0)
        .radius(12.0)
        .continuous_corners()
        .fill(th::rgb(0xffffff))
        .cursor(Cursor::Pointer)
        .on_press(|_s: &mut State, tx: &mut Tx| {
            let _ = tx.open_url(DONATE_URL);
        })
        .child(el().w(78.0).h(78.0).pixels_fit(donate_qr_pixels(), rune::SurfaceFit::Fill));
    let donate_copy = col()
        .grow(1.0)
        .min_w(0.0)
        .gap(6.0)
        .child(row().gap(7.0).items_center().child(rune::icon(&icons::HEART, 15.0).color(th::text2())).child(label(
            S::SupportDev.get(lang).to_owned(),
            crate::ui::design::row_title(),
            th::text(),
        )))
        .child(label(S::SupportDevNote.get(lang).to_owned(), crate::ui::design::row_sub(), th::text2()).wrap())
        .child(row().pt(4.0).child(donate_btn));
    let support = row()
        .key("set-support")
        .w_full()
        .px(16.0)
        .py(14.0)
        .gap(if kit::is_mobile() { 14.0 } else { 16.0 })
        .radius(crate::ui::design::card_r())
        .continuous_corners()
        .fill(th::glass_fill())
        .items_center()
        .children(found_mark("set-support"))
        .child(donate_copy)
        .child(qr_box);
    vec![hero, updates(s, k), diagnostics, links, support]
}
