use rune::{Align, Cursor, El, Transition, Tx, col, el, icon, row};

use super::app_mark;
use crate::app::{APP_URL, Pop, State};
use crate::i18n::{Lang, S};
use crate::theme::{self as th, veil};
use crate::ui::{
    design as ds, icons,
    kit::{self, GlowPress as _, Hover as _, label},
};

pub struct ReleaseSection {
    pub kind: S,
    pub en: &'static [&'static str],
    pub ru: &'static [&'static str],
}

/// Short summary of the current release shown inside the app.
/// Keep this in sync with `packaging/release-notes.md` on every release.
pub const RELEASE_SECTIONS: &[ReleaseSection] = &[
    ReleaseSection {
        kind: S::WhatsNewNew,
        en: &[
            "In-app What's New dialog in Settings (About) with Russian and English summaries.",
            "Native Android FPS and 1% low counter overlay with a toggle in Settings.",
            "Desktop toggle to keep the collapsed bottom bar seek line always visible.",
            "Playlist rename, visibility toggle, delete, create-from-picker, and a cleaner empty state in native Android.",
        ],
        ru: &[
            "Окно «Что нового» в настройках («О приложении») на русском и английском.",
            "Счётчик FPS и 1% low в нативном Android с переключателем в настройках.",
            "На десктопе добавлен переключатель постоянного показа полоски трека в свёрнутом плеере.",
            "В нативном Android добавлены переименование, приватность, удаление плейлиста, создание из пикера и аккуратный пустой экран.",
        ],
    },
    ReleaseSection {
        kind: S::WhatsNewChanged,
        en: &[
            "Update notifications open Settings directly on the update block.",
            "Queue keeps the \"Now playing\" row anchored and headings visible during transitions.",
            "Track menus in native Android show playlist membership and toggle add/remove without closing.",
            "Desktop bottom bar seek line extends smoothly into the rounded corners.",
        ],
        ru: &[
            "Уведомление об обновлении открывает настройки сразу у блока обновлений.",
            "В очереди строка «Сейчас играет» закреплена, а заголовки не пропадают при анимации.",
            "Меню трека в нативном Android показывает, в каких плейлистах он уже есть, и добавляет/удаляет без закрытия окна.",
            "На десктопе полоска трека в свёрнутом плеере тянется до скруглений.",
        ],
    },
    ReleaseSection {
        kind: S::WhatsNewFixed,
        en: &[
            "My Wave source link opens the target page and updates its title when changing language.",
            "Clicking secondary artists now opens the right artist across RUNE and native Android.",
            "Fixed downloads getting stuck at 99%, queue gestures, lyrics jitter, Dynamic Island drag freeze, and double back haptic.",
        ],
        ru: &[
            "Источник «Моей волны» стал кликабельным и обновляет название после смены языка.",
            "Клик по второму и третьему артисту теперь открывает нужного артиста в RUNE и нативном Android.",
            "Исправлены зависание загрузок на 99%, жесты очереди, дёрганье текста, зависание Dynamic Island и двойное вибро при жесте «Назад».",
        ],
    },
];

impl State {
    pub fn open_whats_new(&mut self) {
        self.close_popover();
        self.whats_new_open = true;
        if self.settings.reduce_motion {
            self.whats_new_pop = Pop { t: 1.0, v: 0.0 };
        }
    }

    pub fn close_whats_new(&mut self) {
        self.whats_new_open = false;
        if self.settings.reduce_motion {
            self.whats_new_pop = Pop::default();
        }
    }
}

pub fn modal(s: &State, w: f32, h: f32) -> El {
    let lang = s.lang;
    let mobile = kit::is_mobile();
    let t = if s.headless && s.whats_new_open && s.whats_new_pop.t == 0.0 { 1.0 } else { s.whats_new_pop.t.clamp(0.0, 1.0) };
    let e = t * t * (3.0 - 2.0 * t);
    let (sh_y, sh_blur, shell_shadow) = th::surface_shadow(3, e);
    let modal_r = if mobile { 0.0 } else { 20.0 };

    let cw = if mobile { w } else { (w - 48.0).clamp(320.0, 520.0) };
    let ch = if mobile { h } else { (h - 72.0).clamp(280.0, 560.0) };
    let pad_x = if mobile { 16.0 } else { 24.0 };

    let ver_badge = row()
        .h(20.0)
        .px(8.0)
        .radius(10.0)
        .center()
        .fill(veil(0.07))
        .child(label(format!("v{}", env!("CARGO_PKG_VERSION")), th::MONO, th::text2()));

    let close_sz = if mobile { ds::btn_sm_h() } else { 34.0 };
    let close_btn = row()
        .key("wn-close")
        .role("button")
        .label(S::Close.get(lang))
        .help(S::Close.get(lang))
        .w(close_sz)
        .h(close_sz)
        .radius(close_sz * 0.5)
        .continuous_corners()
        .center()
        .fill(th::glass_fill())
        .hov(th::glass_hover())
        .press(th::glass_press())
        .cursor(Cursor::Pointer)
        .glow_press(close_sz * 0.5)
        .on_press(|s: &mut State| s.close_whats_new())
        .child(icon(&icons::CLOSE, 15.0).color(th::text2()));

    let head = row()
        .key("wn-head")
        .w_full()
        .px(pad_x)
        .pt(if mobile { 12.0 } else { 20.0 })
        .pb(14.0)
        .gap(12.0)
        .items_center()
        .child(app_mark(36.0))
        .child(
            col()
                .grow(1.0)
                .min_w(0.0)
                .gap(3.0)
                .child(row().gap(8.0).items_center().child(label(S::WhatsNew.get(lang).to_owned(), th::H2, th::text()).truncate().min_w(0.0)).child(ver_badge)),
        )
        .child(close_btn);

    let line_style = ds::row_title();
    let dot_mt = ((line_style.line_height - 5.0) * 0.5).max(0.0);
    let mut sections_col = col().key("wn-sections").w_full().gap(18.0);
    for section in RELEASE_SECTIONS {
        let items = match lang {
            Lang::Ru => section.ru,
            Lang::En => section.en,
        };
        if items.is_empty() {
            continue;
        }
        let mut list = col().w_full().gap(10.0);
        for &entry in items {
            list = list.child(
                row()
                    .w_full()
                    .gap(10.0)
                    .items_start()
                    .child(el().w(5.0).h(5.0).radius(2.5).mt(dot_mt).fill(th::text3()))
                    .child(label(entry.to_owned(), line_style, th::text2()).grow(1.0).min_w(0.0).wrap().align(Align::Start)),
            );
        }
        sections_col = sections_col.child(
            col()
                .w_full()
                .gap(8.0)
                .child(label(section.kind.get(lang).to_owned(), ds::section_cap(), th::text3()).pl(2.0))
                .child(list),
        );
    }

    let scroll = col()
        .key("wn-scroll")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(rune::ScrollSpec { stick_bottom: false })
        .child(col().w_full().px(pad_x).pt(2.0).pb(18.0).child(sections_col));

    let tag_url = format!("{APP_URL}/releases/tag/v{}", env!("CARGO_PKG_VERSION"));
    let release_btn = kit::btn_small("wn-release-page", S::UpdateReleasePage.get(lang), Some(&icons::EXTERNAL)).on_press(move |_s: &mut State, tx: &mut Tx| {
        let _ = tx.open_url(&tag_url);
    });
    let ok_btn = kit::btn_small_primary("wn-ok", S::Close.get(lang), None).on_press(|s: &mut State| s.close_whats_new());
    let foot = row()
        .key("wn-foot")
        .w_full()
        .px(pad_x)
        .pt(12.0)
        .pb(if mobile { 16.0 } else { 18.0 })
        .gap(10.0)
        .items_center()
        .child(release_btn)
        .child(el().grow(1.0))
        .child(ok_btn);

    let mut card = if mobile {
        col()
            .key("wn-card")
            .role("dialog")
            .label(S::WhatsNew.get(lang))
            .w(cw)
            .h(ch)
            .pt(kit::safe_top())
            .pb(kit::safe_bottom().max(kit::keyboard_inset()))
            .fill(super::surface_shell())
            .offset(0.0, (1.0 - e) * 20.0)
            .transition(Transition::none())
            .animated_changes()
            .on_press(|_s: &mut State| {})
            .child(head)
            .child(scroll)
            .child(foot)
    } else {
        ds::sheet_surface(col().key("wn-card").role("dialog").label(S::WhatsNew.get(lang)).w(cw).h(ch).offset(0.0, (1.0 - e) * 14.0), modal_r, 1.0)
            .shadow(sh_y, sh_blur, shell_shadow)
            .transition(Transition::none())
            .animated_changes()
            .on_press(|_s: &mut State| {})
            .child(head)
            .child(scroll)
            .child(foot)
    };
    if e < 0.999 {
        card = card.opacity(e);
    }
    if s.whats_new_open {
        card = card.modal(true, |s: &mut State| s.close_whats_new());
    }
    let mut backdrop = el().key("whats-new-modal").absolute(0.0, 0.0).w_full().h_full().center().fill(th::scrim(e)).transition(Transition::none()).instant_changes();
    if s.whats_new_open {
        backdrop = backdrop.on_press(|s: &mut State| s.close_whats_new());
    }
    backdrop.child(card)
}
