use glint_core::api::{Album, Track};

use super::{DiscSort, LibTab, Load, Page, PinnedItem, Session, State, TrackSort, clear_scroll, page_scroll};
use crate::i18n::S;

impl State {
    pub(crate) fn current_scroll_key(&self) -> String {
        match &self.page {
            Page::Library => self.library.tab.scroll_key().to_owned(),
            Page::Artist(id) if self.detail.showing_all => format!("artist-{id}-all"),
            other => other.key(),
        }
    }

    fn scroll_key_for(&self, page: &Page) -> String {
        match page {
            Page::Library => self.library.tab.scroll_key().to_owned(),
            other => other.key(),
        }
    }

    pub fn open_downloads_manager(&mut self) {
        let has_queue = self.downloads.values().any(|st| matches!(st, super::DownloadState::Downloading | super::DownloadState::Failed));
        if !has_queue && self.library.dl_manager_tab == super::DownloadManagerTab::Queue {
            self.library.dl_manager_tab = super::DownloadManagerTab::Tracks;
        }
        self.go(Page::Downloads);
    }

    pub fn open_collection(&mut self) {
        if self.page == Page::Library && !self.np_open {
            if self.library.tab != LibTab::Overview {
                self.load_library_tab(LibTab::Overview);
            } else {
                self.reset_scroll_key(LibTab::Overview.scroll_key());
            }
            return;
        }
        self.library.tab = LibTab::Overview;
        self.go(Page::Library);
    }

    pub fn reset_scroll_key(&mut self, key: &str) {
        self.scroll_memory.remove(key);
        clear_scroll(key);
        self.page_scroll_y = 0.0;
        self.scroll_restore = Some((key.to_owned(), 0.0, self.now + 0.6));
    }

    pub(crate) fn save_scroll_key(&mut self, key: &str) {
        if let Some([offset, _]) = page_scroll(key) {
            self.scroll_memory.insert(key.to_owned(), offset);
        }
    }

    pub(crate) fn restore_scroll_key(&mut self, key: &str) {
        clear_scroll(key);
        let saved = self.scroll_memory.get(key).copied().unwrap_or(0.0);
        self.page_scroll_y = saved;
        self.scroll_restore = (saved > 1.0).then(|| (key.to_owned(), saved, self.now + 4.0));
    }

    pub(crate) fn kick_page_transition(&mut self, dir: f32) {
        if self.headless || self.settings.reduce_motion {
            self.page_pop = super::Pop { t: 1.0, v: 0.0 };
            self.page_dir = 0.0;
            return;
        }
        self.page_dir = dir;
        if self.page == Page::Home {
            let carry = self.page_pop.v.clamp(0.0, 2.0) * 0.25;
            self.page_pop = super::Pop { t: 0.0, v: carry };
        } else {
            self.page_pop = super::Pop { t: 1.0, v: 0.0 };
        }
    }

    pub fn go(&mut self, page: Page) {
        if self.page == Page::Search && page != Page::Search {
            self.remember_search();
        }
        self.menu_open = false;
        self.tmenu_open = false;
        self.popover_open = false;
        self.np_settings_open = false;
        self.close_volume();
        self.blur_edits();
        self.sheet_open = false;
        if self.page == page && !self.np_open {
            let key = self.current_scroll_key();
            self.reset_scroll_key(&key);
            return;
        }
        self.history.push((self.page.clone(), self.np_open));
        if self.history.len() > 40 {
            self.history.remove(0);
        }
        self.forward.clear();
        self.np_open = false;
        if self.settings.reduce_motion {
            self.np = super::Pop::default();
        }
        if self.page != page {
            if !matches!(page, Page::Explore | Page::Search) {
                self.mix_view = None;
            }
            if self.page == Page::Library {
                self.flush_unliked_kept();
            }
            let dir = if matches!(page, Page::Album(_) | Page::Playlist(..) | Page::Artist(_) | Page::Downloads) { 1.0 } else { 0.0 };
            self.reset_scroll(&page);
            self.page = page.clone();
            glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Select);
            self.kick_page_transition(dir);
            self.art_trim_at = Some(self.now + 0.25);
            self.enter(page);
        }
    }

    fn reset_scroll(&mut self, to: &Page) {
        let from = self.current_scroll_key();
        self.save_scroll_key(&from);
        let key = self.scroll_key_for(to);
        self.scroll_memory.remove(&key);
        clear_scroll(&key);
        self.page_scroll_y = 0.0;
        self.scroll_restore = Some((key, 0.0, self.now + 0.6));
    }

    pub(crate) fn save_current_scroll(&mut self) {
        let key = self.current_scroll_key();
        self.save_scroll_key(&key);
    }

    pub(crate) fn restore_current_scroll(&mut self) {
        let key = self.current_scroll_key();
        if self.np.t >= 0.999 {
            clear_scroll(&key);
        }
        self.scroll_restore = self.scroll_memory.get(&key).copied().filter(|y| *y > 1.0).map(|y| (key, y, self.now + 4.0));
    }

    fn keep_scroll(&mut self, to: &Page) {
        self.save_current_scroll();
        let key = self.scroll_key_for(to);
        self.restore_scroll_key(&key);
    }

    pub fn can_back(&self) -> bool {
        !self.history.is_empty()
            || (!self.np_open && self.mix_view.is_some() && matches!(self.page, Page::Explore | Page::Search))
            || (!self.np_open && self.detail.showing_all && matches!(self.page, Page::Artist(_)))
            || (!self.np_open && self.page == Page::Library && self.library.tab != LibTab::Overview)
    }

    pub fn can_forward(&self) -> bool {
        !self.forward.is_empty()
    }

    pub fn can_step_back(&self) -> bool {
        self.new_year_open
            || self.download_confirm.is_some()
            || self.delete_download_confirm.is_some()
            || self.name_dialog.is_some()
            || self.delete_playlist_confirm.is_some()
            || self.lightbox_open
            || self.whats_new_open
            || self.settings_open
            || self.sheet_open
            || self.popover_open
            || self.vol_open
            || self.tmenu_open
            || self.menu_open
            || self.np_settings_open
            || (self.np_open && self.current().is_some())
            || self.can_back()
            || (cfg!(target_os = "android") && self.session != Session::LoggedOut && self.page != Page::Home)
    }

    pub fn step_back(&mut self, typing: bool) -> bool {
        if self.new_year_open {
            self.dismiss_new_year_greeting();
            return true;
        }
        if self.download_confirm.is_some() {
            self.download_confirm = None;
            return true;
        }
        if self.delete_download_confirm.is_some() {
            self.delete_download_confirm = None;
            return true;
        }
        if self.name_dialog.is_some() {
            self.close_name_dialog();
            return true;
        }
        if self.delete_playlist_confirm.is_some() {
            self.delete_playlist_confirm = None;
            return true;
        }
        if self.lightbox_open {
            self.close_lightbox();
            return true;
        }
        if self.whats_new_open {
            self.close_whats_new();
            return true;
        }
        if self.popover_open && self.settings_open {
            self.close_popover();
            return true;
        }
        if self.settings_open {
            self.close_settings();
            return true;
        }
        if self.sheet_open {
            self.sheet_open = false;
            return true;
        }
        if self.popover_open {
            self.close_popover();
            return true;
        }
        if self.vol_open {
            self.close_volume();
            return true;
        }
        if self.tmenu_open {
            self.close_track_menu();
            return true;
        }
        if self.menu_open {
            self.menu_open = false;
            return true;
        }
        if self.np_settings_open {
            self.np_settings_open = false;
            return true;
        }
        if self.np_open {
            if self.np_panel() != super::NpTab::Closed {
                self.set_np_tab(super::NpTab::Closed);
                return true;
            }
            self.set_np(false);
            return true;
        }
        if !typing {
            if self.can_back() {
                self.back();
                return true;
            }
            if cfg!(target_os = "android") && self.session != Session::LoggedOut && self.page != Page::Home {
                self.leave_to(Page::Home, false, -1.0);
                return true;
            }
        }
        false
    }

    pub fn back(&mut self) {
        if !self.np_open && self.mix_view.is_some() && matches!(self.page, Page::Explore | Page::Search) {
            self.close_mix();
            return;
        }
        if !self.np_open && self.detail.showing_all && matches!(self.page, Page::Artist(_)) {
            self.show_all_artist_tracks(false);
            return;
        }
        if !self.np_open && self.page == Page::Library && self.library.tab != LibTab::Overview {
            self.load_library_tab(LibTab::Overview);
            return;
        }
        while let Some((p, np)) = self.history.pop() {
            let want_np = np && self.current().is_some();
            if p == self.page && want_np == self.np_open {
                continue;
            }
            self.forward.push((self.page.clone(), self.np_open));
            self.leave_to(p, want_np, -1.0);
            break;
        }
    }

    pub fn go_forward(&mut self) {
        while let Some((p, np)) = self.forward.pop() {
            let want_np = np && self.current().is_some();
            if p == self.page && want_np == self.np_open {
                continue;
            }
            self.history.push((self.page.clone(), self.np_open));
            self.leave_to(p, want_np, 1.0);
            break;
        }
    }

    fn leave_to(&mut self, p: Page, np: bool, dir: f32) {
        if self.page == Page::Search && p != Page::Search {
            self.remember_search();
        }
        self.menu_open = false;
        self.tmenu_open = false;
        self.popover_open = false;
        self.np_settings_open = false;
        self.close_volume();
        self.blur_edits();
        let was_np = self.np_open;
        let same = self.page == p;
        if was_np != np {
            if np {
                self.save_current_scroll();
            }
            crate::diag_log::event("ui", if np { "np open" } else { "np close" });
            self.log_mem(if np { "np:open" } else { "np:close" });
            self.np_open = np;
            if self.settings.reduce_motion {
                self.np = super::Pop { t: if np { 1.0 } else { 0.0 }, v: 0.0 };
            }
        }
        if !same {
            if !matches!(p, Page::Explore | Page::Search) {
                self.mix_view = None;
            }
            if self.page == Page::Library {
                self.flush_unliked_kept();
            }
            self.keep_scroll(&p);
        } else if was_np && !np {
            self.restore_current_scroll();
        }
        self.page = p.clone();
        if !same {
            self.kick_page_transition(dir);
            self.enter(p);
        }
    }

    fn enter(&mut self, page: Page) {
        let kind = match &page {
            Page::Home => "Home",
            Page::Explore => "Explore",
            Page::Library => "Library",
            Page::Downloads => "Downloads",
            Page::DesignBoard => "DesignBoard",
            Page::Search => "Search",
            Page::Album(_) => "Album",
            Page::Playlist(_, _) => "Playlist",
            Page::Artist(_) => "Artist",
        };
        crate::diag_log::event("nav", &format!("page={kind}"));
        self.log_mem(&format!("nav:{kind}"));
        self.art.bump_page();
        self.art_trim_at = Some(self.now + 0.25);
        match page {
            Page::Library => self.load_library_tab(self.library.tab),
            Page::Album(id) => self.open_album(&id),
            Page::Playlist(uid, kind) => self.open_playlist(uid, kind),
            Page::Artist(id) => self.open_artist(&id),
            _ => {}
        }
        self.ensure_likes();
    }

    pub fn ensure_likes(&mut self) {
        if self.likes_loaded || self.session == Session::LoggedOut {
            return;
        }
        self.likes_loaded = true;
        let (b, uid) = (self.backend.clone(), self.account.as_ref().map_or(0, |a| a.uid));
        self.job(async move { b.liked_items(uid).await }, |s, _, res| match res {
            Ok(keys) => s.liked_items.extend(keys),
            Err(_) => s.likes_loaded = false,
        });
    }

    pub fn is_item_liked(&self, key: &str) -> bool {
        self.liked_items.contains(key)
    }

    pub fn toggle_item_like(&mut self, key: &str) {
        let key = key.to_owned();
        let like = !self.liked_items.contains(&key);
        let (what, id) = match key.split_once(':') {
            Some(("album", id)) => (glint_core::api::Likeable::Album, id.to_owned()),
            Some(("artist", id)) => (glint_core::api::Likeable::Artist, id.to_owned()),
            Some(("playlist", id)) => (glint_core::api::Likeable::Playlist, id.to_owned()),
            _ => return,
        };
        if like {
            self.liked_items.insert(key.clone());
        } else {
            self.liked_items.remove(&key);
        }
        match what {
            glint_core::api::Likeable::Album => self.library.albums = Load::Idle,
            glint_core::api::Likeable::Artist => self.library.artists = Load::Idle,
            glint_core::api::Likeable::Playlist => self.library.playlists = Load::Idle,
        }
        let text = self.tr(if like { S::AddedToCollection } else { S::RemovedFromCollection });
        self.toast(text);
        let (b, uid) = (self.backend.clone(), self.account.as_ref().map_or(0, |a| a.uid));
        self.job(async move { b.set_item_like(uid, what, &id, like).await }, move |s, _, res| {
            if let Err(e) = res {
                if like {
                    s.liked_items.remove(&key);
                } else {
                    s.liked_items.insert(key);
                }
                s.error_toast(&e);
            }
        });
    }

    pub fn toggle_detail_like(&mut self) {
        let Some(key) = self.detail.like_key.clone() else { return };
        self.toggle_item_like(&key);
    }

    pub fn is_page_pinned(&self, page: &Page) -> bool {
        self.pinned_items.iter().any(|item| item.page == *page)
    }

    pub fn detail_is_pinned(&self) -> bool {
        self.detail.page.as_ref().is_some_and(|page| self.is_page_pinned(page))
    }

    pub fn set_track_sort(&mut self, sort: TrackSort) {
        let d = &mut self.detail;
        d.sort = sort;
        if sort == TrackSort::Original {
            if let Some(base) = d.unsorted.take() {
                d.tracks = base;
            }
            return;
        }
        let base = d.unsorted.get_or_insert_with(|| d.tracks.clone());
        d.tracks = sort.apply(base);
    }

    pub fn set_library_sort(&mut self, sort: TrackSort) {
        self.library.sort = sort;
    }

    pub(crate) fn detail_tracks_changed(&mut self) {
        self.detail.unsorted = None;
        let sort = self.detail.sort;
        if sort != TrackSort::Original {
            self.set_track_sort(sort);
        }
    }

    pub(crate) fn push_detail_track(&mut self, t: Track) {
        if let Some(base) = &mut self.detail.unsorted {
            base.insert(0, t);
            let sort = self.detail.sort;
            self.set_track_sort(sort);
        } else {
            self.detail.tracks.insert(0, t);
        }
    }

    pub fn shown_albums(&self) -> Vec<&Album> {
        let d = &self.detail;
        let mut v: Vec<&Album> = d.albums.iter().filter(|a| d.disc_kind.holds(a.kind.as_deref())).collect();
        match d.disc_sort {
            DiscSort::Newest => {
                v.sort_by(|a, b| (b.year.unwrap_or(0), b.release_date.as_deref().unwrap_or("")).cmp(&(a.year.unwrap_or(0), a.release_date.as_deref().unwrap_or(""))))
            }
            DiscSort::Oldest => {
                v.sort_by(|a, b| (a.year.unwrap_or(i32::MAX), a.release_date.as_deref().unwrap_or("")).cmp(&(b.year.unwrap_or(i32::MAX), b.release_date.as_deref().unwrap_or(""))))
            }
            DiscSort::Title => v.sort_by_cached_key(|a| a.title.to_lowercase()),
        }
        v
    }

    pub fn toggle_pin_item(&mut self, item: PinnedItem) {
        let key = item.key();
        if let Some(i) = self.pinned_items.iter().position(|it| it.key() == key) {
            self.pinned_items.remove(i);
            let text = self.tr(S::Unpinned);
            self.toast_in(super::ToastGroup::Pin, text);
            self.mark_settings_dirty();
            return;
        }
        self.pinned_items.push(item);
        let text = self.tr(S::Pinned);
        self.toast_in(super::ToastGroup::Pin, text);
        self.mark_settings_dirty();
    }

    pub fn toggle_detail_pin(&mut self) {
        let Some(page) = self.detail.page.clone() else { return };
        if self.is_page_pinned(&page) {
            self.toggle_pin_item(PinnedItem { page, title: String::new(), cover: None, artist: false });
            return;
        }
        if self.detail.title.is_empty() || self.detail.state.is_loading() {
            return;
        }
        self.toggle_pin_item(PinnedItem { page, title: self.detail.title.clone(), cover: self.detail.cover.clone(), artist: self.detail.is_artist });
    }

    pub fn remove_pinned(&mut self, key: &str) {
        let before = self.pinned_items.len();
        self.pinned_items.retain(|item| item.key() != key);
        if self.pinned_items.len() != before {
            self.close_popover();
            let text = self.tr(S::Unpinned);
            self.toast_in(super::ToastGroup::Pin, text);
            self.mark_settings_dirty();
        }
    }
}
