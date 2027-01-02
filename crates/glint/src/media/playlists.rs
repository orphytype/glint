use glint_core::api::{Playlist, Track};
use rune::TextEdit;

use crate::app::{Load, Page, State};
use crate::i18n::S;

#[derive(Clone, Debug)]
pub enum NamePurpose {
    Create { add: Option<Box<Track>> },
    Edit { uid: i64, kind: i64, orig_title: String, orig_desc: String },
}

pub type Owned = (i64, i64);

impl State {
    pub fn uid(&self) -> i64 {
        self.account.as_ref().map_or(0, |a| a.uid)
    }

    pub fn owns(&self, uid: i64) -> bool {
        uid != 0 && uid == self.uid()
    }

    pub fn own_playlists(&self) -> Vec<Playlist> {
        let uid = self.uid();
        match &self.library.playlists {
            Load::Ready(v) => v.iter().filter(|p| p.owner_uid() == uid && p.generated_playlist_type.is_none()).cloned().collect(),
            _ => Vec::new(),
        }
    }

    pub fn want_playlists(&mut self) {
        if !self.library.playlists_fresh && !self.library.playlists.is_loading() {
            self.refresh_playlists();
        }
    }

    pub fn ask_new_playlist(&mut self, add: Option<Track>) {
        self.close_track_menu();
        self.close_popover();
        self.name_edit = TextEdit::new("");
        self.desc_edit = TextEdit::new("");
        self.name_dialog = Some(NamePurpose::Create { add: add.map(Box::new) });
    }

    pub fn ask_edit_playlist(&mut self, uid: i64, kind: i64) {
        let (title, desc) = if self.page == Page::Playlist(uid, kind) {
            (self.detail.title.clone(), self.detail.playlist_description.clone())
        } else if let Load::Ready(v) = &self.library.playlists
            && let Some(p) = v.iter().find(|p| p.owner_uid() == uid && p.kind == kind)
        {
            (p.title.clone(), p.description.as_deref().map(str::trim).unwrap_or_default().to_owned())
        } else {
            (self.detail.title.clone(), self.detail.playlist_description.clone())
        };
        self.close_popover();
        self.name_edit = TextEdit::new(&title);
        self.desc_edit = TextEdit::new(&desc);
        self.name_dialog = Some(NamePurpose::Edit { uid, kind, orig_title: title, orig_desc: desc });
    }

    pub fn close_name_dialog(&mut self) {
        self.name_dialog = None;
    }

    pub fn submit_name(&mut self) {
        let name = self.name_edit.text.trim().to_owned();
        if name.is_empty() {
            return;
        }
        let desc = self.desc_edit.text.trim().to_owned();
        match self.name_dialog.take() {
            Some(NamePurpose::Create { add }) => self.create_playlist(name, add.map(|t| *t)),
            Some(NamePurpose::Edit { uid, kind, orig_title, orig_desc }) => self.edit_playlist(uid, kind, name, desc, orig_title, orig_desc),
            None => {}
        }
    }

    pub fn create_playlist(&mut self, title: String, add: Option<Track>) {
        let (b, uid) = (self.backend.clone(), self.uid());
        self.job(async move { b.playlist_create(uid, &title).await }, move |s, _, res| match res {
            Ok(p) => {
                let (pu, pk, title) = (p.owner_uid(), p.kind, p.title.clone());
                if let Load::Ready(v) = &mut s.library.playlists {
                    v.insert(0, p);
                } else {
                    s.library.playlists = Load::Ready(vec![p]);
                }
                s.save_library_snapshot();
                match &add {
                    Some(t) => s.add_to_playlist(pu, pk, &title, t),
                    None => {
                        let text = s.tr(S::PlaylistCreated);
                        s.toast_success_in(crate::app::ToastGroup::Playlist, text);
                    }
                }
            }
            Err(e) => s.error_toast(&e),
        });
    }

    pub fn edit_playlist(&mut self, uid: i64, kind: i64, title: String, desc: String, orig_title: String, orig_desc: String) {
        let title_changed = title != orig_title.trim();
        let desc_changed = desc != orig_desc.trim();
        if !title_changed && !desc_changed {
            return;
        }
        let b = self.backend.clone();
        let t2 = title.clone();
        let d2 = desc.clone();
        self.job(
            async move {
                if title_changed {
                    b.playlist_rename(uid, kind, &t2).await?;
                }
                if desc_changed {
                    b.playlist_set_description(uid, kind, &d2).await?;
                }
                Ok(())
            },
            move |s, _, res| match res {
                Ok(()) => {
                    if let Load::Ready(v) = &mut s.library.playlists
                        && let Some(p) = v.iter_mut().find(|p| p.owner_uid() == uid && p.kind == kind)
                    {
                        if title_changed {
                            p.title = title.clone();
                        }
                        if desc_changed {
                            p.description = if desc.is_empty() { None } else { Some(desc.clone()) };
                        }
                    }
                    if s.page == Page::Playlist(uid, kind) {
                        if title_changed {
                            s.detail.title = title;
                        }
                        if desc_changed {
                            s.detail.facts.retain(|(k, _)| *k != S::Description);
                            if !desc.is_empty() {
                                s.detail.facts.push((S::Description, desc.clone()));
                            }
                            s.detail.playlist_description = desc;
                        }
                    }
                    s.save_library_snapshot();
                    let text = s.tr(if desc_changed { S::PlaylistSaved } else { S::PlaylistRenamed });
                    s.toast_success_in(crate::app::ToastGroup::Playlist, text);
                }
                Err(e) => s.error_toast(&e),
            },
        );
    }

    pub fn set_playlist_cover_handle(&mut self, uid: i64, kind: i64, handle: rune::FileHandle) {
        if !self.owns(uid) || kind == 3 {
            return;
        }
        let b = self.backend.clone();
        self.job(
            async move {
                let ext = handle.extension().map(str::to_ascii_lowercase).unwrap_or_else(|| "jpg".to_owned());
                let filename = format!("cover.{ext}");
                let raw = tokio::task::spawn_blocking(move || handle.read_bytes()).await.ok()?.ok()?;
                if raw.is_empty() {
                    return None;
                }
                let check = raw.clone();
                let valid = tokio::task::spawn_blocking(move || crate::art::decode(&check, 64).is_some()).await.ok()?;
                if !valid {
                    return None;
                }
                Some(b.playlist_upload_cover(uid, kind, &filename, &raw).await)
            },
            move |s, _, res| match res {
                Some(Ok(pl)) => {
                    let cover = pl.cover_template().map(str::to_owned);
                    let custom = pl.cover.as_ref().is_some_and(|c| c.custom);
                    if let Load::Ready(v) = &mut s.library.playlists
                        && let Some(p) = v.iter_mut().find(|p| p.owner_uid() == uid && p.kind == kind)
                    {
                        p.cover = pl.cover;
                        p.og_image = pl.og_image;
                    }
                    if s.page == Page::Playlist(uid, kind) {
                        s.detail.cover = cover;
                        s.detail.playlist_cover_custom = custom;
                    }
                    s.save_library_snapshot();
                    let text = s.tr(S::CoverSaved);
                    s.toast_success_in(crate::app::ToastGroup::Playlist, text);
                }
                Some(Err(e)) => s.error_toast(&e),
                None => {
                    let text = s.tr(S::CoverFailed);
                    s.toast_error_in(crate::app::ToastGroup::Playlist, text);
                }
            },
        );
    }

    pub fn clear_playlist_cover(&mut self, uid: i64, kind: i64) {
        if !self.owns(uid) || kind == 3 {
            return;
        }
        let b = self.backend.clone();
        self.job(async move { b.playlist_clear_cover(uid, kind).await }, move |s, _, res| match res {
            Ok(pl) => {
                let cover = pl.cover_template().map(str::to_owned);
                let custom = pl.cover.as_ref().is_some_and(|c| c.custom);
                if let Load::Ready(v) = &mut s.library.playlists
                    && let Some(p) = v.iter_mut().find(|p| p.owner_uid() == uid && p.kind == kind)
                {
                    p.cover = pl.cover;
                    p.og_image = pl.og_image;
                }
                if s.page == Page::Playlist(uid, kind) {
                    s.detail.cover = cover;
                    s.detail.playlist_cover_custom = custom;
                }
                s.save_library_snapshot();
                let text = s.tr(S::CoverRemoved);
                s.toast_in(crate::app::ToastGroup::Playlist, text);
            }
            Err(e) => s.error_toast(&e),
        });
    }

    pub fn toggle_playlist_visibility(&mut self, uid: i64, kind: i64) {
        let next_private = !self.detail.playlist_private;
        self.detail.playlist_private = next_private;
        let next_vis = if next_private { "private" } else { "public" };
        if let Load::Ready(v) = &mut self.library.playlists
            && let Some(p) = v.iter_mut().find(|p| p.owner_uid() == uid && p.kind == kind)
        {
            p.visibility = Some(next_vis.to_owned());
        }
        let b = self.backend.clone();
        self.job(async move { b.playlist_set_visibility(uid, kind, next_private).await }, move |s, _, res| match res {
            Ok(()) => {
                s.save_library_snapshot();
                let text = s.tr(if next_private { S::PlaylistMadePrivate } else { S::PlaylistMadePublic });
                s.toast_in(crate::app::ToastGroup::Playlist, text);
            }
            Err(e) => {
                if s.page == Page::Playlist(uid, kind) {
                    s.detail.playlist_private = !next_private;
                }
                let prev_vis = if next_private { "public" } else { "private" };
                if let Load::Ready(v) = &mut s.library.playlists
                    && let Some(p) = v.iter_mut().find(|p| p.owner_uid() == uid && p.kind == kind)
                {
                    p.visibility = Some(prev_vis.to_owned());
                }
                s.error_toast(&e);
            }
        });
    }

    pub fn ask_delete_playlist(&mut self, uid: i64, kind: i64, title: String) {
        self.close_popover();
        self.delete_playlist_confirm = Some((uid, kind, title));
    }

    pub fn delete_playlist(&mut self) {
        let Some((uid, kind, _)) = self.delete_playlist_confirm.take() else { return };
        let b = self.backend.clone();
        self.job(async move { b.playlist_delete(uid, kind).await }, move |s, _, res| match res {
            Ok(()) => {
                if let Load::Ready(v) = &mut s.library.playlists {
                    v.retain(|p| !(p.owner_uid() == uid && p.kind == kind));
                }
                let key = format!("{uid}:{kind}");
                if s.local_playlists.remove(&key).is_some() {
                    s.store.save_local_playlists(&s.local_playlists);
                }
                s.save_library_snapshot();
                if s.page == Page::Playlist(uid, kind) {
                    s.back();
                }
                let text = s.tr(S::PlaylistDeleted);
                s.toast_in(crate::app::ToastGroup::Playlist, text);
            }
            Err(e) => s.error_toast(&e),
        });
    }

    pub fn playlist_has_track(&self, uid: i64, kind: i64, track_id: &str) -> bool {
        if self.playlist_track_ids.get(&(uid, kind)).is_some_and(|ids| ids.contains(track_id)) {
            return true;
        }
        let key = format!("{uid}:{kind}");
        if self.local_playlists.get(&key).is_some_and(|e| e.local_tracks.iter().any(|t| t.id == track_id)) {
            return true;
        }
        self.page == Page::Playlist(uid, kind) && self.detail.tracks.iter().any(|t| t.id == track_id)
    }

    pub fn prefetch_own_playlist_tracks(&mut self) {
        let targets: Vec<(i64, i64)> = self
            .own_playlists()
            .into_iter()
            .take(20)
            .map(|p| (p.owner_uid(), p.kind))
            .filter(|k| !self.playlist_track_ids.contains_key(k) && !self.playlist_membership_loading.contains(k))
            .collect();
        for (uid, kind) in targets {
            self.playlist_membership_loading.insert((uid, kind));
            let (b, fc, fc_on) = (self.backend.clone(), self.fkcensor.clone(), self.settings.fkcensor);
            self.job(async move { b.playlist(uid, kind, &fc, fc_on).await }, move |s, _, res| {
                s.playlist_membership_loading.remove(&(uid, kind));
                if let Ok(p) = res {
                    let ids: std::collections::HashSet<String> = p.resolved_tracks().map(|t| t.id.clone()).collect();
                    s.playlist_track_ids.insert((uid, kind), ids);
                }
            });
        }
    }

    pub fn add_to_playlist(&mut self, uid: i64, kind: i64, title: &str, track: &Track) {
        self.close_track_menu();
        let pending = (uid, kind, track.id.clone());
        if self.playlist_add_jobs.contains(&pending) || (self.page == Page::Playlist(uid, kind) && self.detail.tracks.iter().any(|x| x.same_track(track))) {
            let text = format!("{} «{title}»", self.tr(S::AlreadyInPlaylist));
            self.toast_in(crate::app::ToastGroup::Playlist, text);
            return;
        }
        self.playlist_add_jobs.insert(pending.clone());
        let (b, t) = (self.backend.clone(), track.clone());
        let title = title.to_owned();
        self.job(async move { b.playlist_add(uid, kind, &t).await.map(|added| (added, t)) }, move |s, _, res| {
            s.playlist_add_jobs.remove(&pending);
            match res {
                Ok((true, t)) => {
                    s.playlist_track_ids.entry((uid, kind)).or_default().insert(t.id.clone());
                    if let Load::Ready(v) = &mut s.library.playlists
                        && let Some(p) = v.iter_mut().find(|p| p.owner_uid() == uid && p.kind == kind)
                    {
                        p.track_count = Some(p.track_count.unwrap_or(0) + 1);
                    }
                    if s.page == Page::Playlist(uid, kind) && !s.detail.tracks.iter().any(|x| x.same_track(&t)) {
                        s.push_detail_track(t);
                    }
                    let text = format!("{} «{title}»", s.tr(S::AddedToPlaylist));
                    s.toast_success_in(crate::app::ToastGroup::Playlist, text);
                }
                Ok((false, t)) => {
                    s.playlist_track_ids.entry((uid, kind)).or_default().insert(t.id);
                    let text = format!("{} «{title}»", s.tr(S::AlreadyInPlaylist));
                    s.toast_in(crate::app::ToastGroup::Playlist, text);
                }
                Err(e) => s.error_toast(&e),
            }
        });
    }

    pub fn remove_from_playlist(&mut self, uid: i64, kind: i64, track: &Track) {
        self.close_track_menu();
        let (b, id) = (self.backend.clone(), track.id.clone());
        if let Some(ids) = self.playlist_track_ids.get_mut(&(uid, kind)) {
            ids.remove(&id);
        }
        if self.page == Page::Playlist(uid, kind)
            && let Some(at) = self.detail.tracks.iter().position(|t| t.id == id)
        {
            self.detail.tracks.remove(at);
        }
        let key = format!("{uid}:{kind}");
        let mut had_local = false;
        if let Some(entry) = self.local_playlists.get_mut(&key) {
            let before = entry.local_tracks.len();
            entry.local_tracks.retain(|t| t.id != id);
            had_local = entry.local_tracks.len() != before;
            entry.order.retain(|oid| *oid != id);
            self.store.save_local_playlists(&self.local_playlists);
        }
        if id.starts_with("local-") && had_local {
            let text = self.tr(S::RemovedFromPlaylist);
            self.toast_in(crate::app::ToastGroup::Playlist, text);
            return;
        }
        self.job(async move { b.playlist_remove(uid, kind, &id).await }, move |s, _, res| match res {
            Ok(()) => {
                if let Load::Ready(v) = &mut s.library.playlists
                    && let Some(p) = v.iter_mut().find(|p| p.owner_uid() == uid && p.kind == kind)
                {
                    p.track_count = p.track_count.map(|n| n.saturating_sub(1));
                }
                let text = s.tr(S::RemovedFromPlaylist);
                s.toast_in(crate::app::ToastGroup::Playlist, text);
            }
            Err(e) => {
                s.error_toast(&e);
                if s.page == Page::Playlist(uid, kind) {
                    s.open_playlist(uid, kind);
                }
            }
        });
    }

    pub fn open_own_playlist(&self) -> Option<Owned> {
        match self.page {
            Page::Playlist(uid, kind)
                if self.owns(uid) && kind != 3 && !self.detail.yandex_playlist && self.detail.page.as_ref() == Some(&self.page) && matches!(self.detail.state, Load::Ready(_)) =>
            {
                Some((uid, kind))
            }
            _ => None,
        }
    }

    pub(crate) fn apply_local_playlist(&mut self, uid: i64, kind: i64, tracks: &mut Vec<Track>) {
        if !self.owns(uid) || kind == 3 {
            return;
        }
        let key = format!("{uid}:{kind}");
        let Some(data) = self.local_playlists.get(&key) else { return };
        for lt in data.local_tracks.iter().rev() {
            if !tracks.iter().any(|t| t.id == lt.id) {
                tracks.insert(0, lt.clone());
            }
            if let Some(ds) = &self.download_store
                && ds.find_audio(&lt.id, "Best", "original").is_some()
            {
                self.downloads.insert(lt.id.clone(), crate::app::DownloadState::Done);
            }
        }
        if !data.order.is_empty() {
            let mut ordered = Vec::with_capacity(tracks.len());
            for id in &data.order {
                if let Some(pos) = tracks.iter().position(|t| &t.id == id) {
                    ordered.push(tracks.remove(pos));
                }
            }
            ordered.append(tracks);
            *tracks = ordered;
        }
    }

    pub fn persist_playlist_move(&mut self, uid: i64, kind: i64, from: usize, to: usize) {
        if !self.owns(uid) || kind == 3 || from == to || to >= self.detail.tracks.len() {
            return;
        }
        let key = format!("{uid}:{kind}");
        let entry = self.local_playlists.entry(key).or_default();
        entry.order = self.detail.tracks.iter().map(|t| t.id.clone()).collect();
        self.store.save_local_playlists(&self.local_playlists);

        let moved = self.detail.tracks[to].clone();
        if self.owns(uid) && kind != 3 && !moved.id.starts_with("local-") {
            let b = self.backend.clone();
            self.job(async move { b.playlist_move(uid, kind, from, to, &moved).await }, |s, _, res| {
                if let Err(e) = res {
                    s.error_toast(&e);
                }
            });
        }
    }

    pub fn drag_row(&mut self, queue: bool, row_idx: usize, d: &mut rune::Drag, tx: &mut rune::Tx) {
        const ROW_DRAG_SLOP: f32 = 4.0;
        match d.phase {
            rune::Phase::Down => {
                self.row_drag = None;
            }
            rune::Phase::Move | rune::Phase::Up => {
                if self.row_drag.is_none() {
                    if d.phase != rune::Phase::Move || d.dy.abs() < ROW_DRAG_SLOP {
                        return;
                    }
                    self.row_drag = Some(crate::app::RowDrag { queue, start: row_idx, cur: row_idx, dy: 0.0 });
                    crate::haptic::light();
                }
                let Some(mut drag) = self.row_drag.clone() else { return };
                if drag.queue != queue {
                    return;
                }
                drag.dy = d.dy;
                let len = if queue { self.player.queue.len() } else { self.detail.tracks.len() };
                if len > 1 && drag.cur < len {
                    let row_h = if queue { crate::ui::kit::queue_row_h() } else { crate::ui::kit::ROW_H };
                    let min_idx = if queue && self.player.index.is_some_and(|c| drag.start > c) { self.player.index.map_or(0, |c| c + 1) } else { 0 };
                    let max_idx = len - 1;
                    let mut residual = drag.dy - (drag.cur as f32 - drag.start as f32) * row_h;
                    let threshold = row_h * 0.52;
                    let mut moved = false;
                    while residual > threshold && drag.cur < max_idx {
                        let next_idx = drag.cur + 1;
                        if queue {
                            if glint_core::playback::queue::reorder(&mut self.player.queue, &mut self.player.index, drag.cur, next_idx) {
                                self.invalidate_next();
                                self.playback_dirty = true;
                            }
                        } else {
                            let item = self.detail.tracks.remove(drag.cur);
                            self.detail.tracks.insert(next_idx, item);
                            self.detail.unsorted = None;
                        }
                        drag.cur = next_idx;
                        residual -= row_h;
                        moved = true;
                    }
                    while residual < -threshold && drag.cur > min_idx {
                        let prev_idx = drag.cur - 1;
                        if queue {
                            if glint_core::playback::queue::reorder(&mut self.player.queue, &mut self.player.index, drag.cur, prev_idx) {
                                self.invalidate_next();
                                self.playback_dirty = true;
                            }
                        } else {
                            let item = self.detail.tracks.remove(drag.cur);
                            self.detail.tracks.insert(prev_idx, item);
                            self.detail.unsorted = None;
                        }
                        drag.cur = prev_idx;
                        residual += row_h;
                        moved = true;
                    }
                    if moved {
                        crate::haptic::tick();
                        tx.animated();
                    }
                }
                if d.phase == rune::Phase::Up {
                    self.row_drag = None;
                    if d.cancelled() && drag.cur != drag.start && drag.cur < len && drag.start < len {
                        if queue {
                            if glint_core::playback::queue::reorder(&mut self.player.queue, &mut self.player.index, drag.cur, drag.start) {
                                self.invalidate_next();
                                self.playback_dirty = true;
                            }
                        } else {
                            let item = self.detail.tracks.remove(drag.cur);
                            self.detail.tracks.insert(drag.start, item);
                            self.detail.unsorted = None;
                        }
                    } else if drag.start != drag.cur {
                        crate::haptic::light();
                        if !queue && let Page::Playlist(uid, kind) = self.page {
                            self.persist_playlist_move(uid, kind, drag.start, drag.cur);
                        }
                    }
                } else {
                    self.row_drag = Some(drag);
                }
            }
        }
    }

    pub fn upload_playlist_files(&mut self, uid: i64, kind: i64, paths: Vec<std::path::PathBuf>) {
        let handles = paths.into_iter().map(rune::FileHandle::from_path).collect();
        self.upload_playlist_handles(uid, kind, handles);
    }

    pub fn upload_playlist_handles(&mut self, uid: i64, kind: i64, handles: Vec<rune::FileHandle>) {
        if handles.is_empty() || !self.owns(uid) || kind == 3 {
            return;
        }
        let store = self.download_store.clone();
        let backend = self.backend.clone();
        self.job(
            async move {
                let mut loaded = Vec::new();
                for handle in handles {
                    let filename = if handle.name().is_empty() { "track.mp3".to_owned() } else { handle.name().to_owned() };
                    let ext = handle
                        .extension()
                        .map(str::to_ascii_lowercase)
                        .filter(|e| matches!(e.as_str(), "mp3" | "flac" | "m4a" | "wav" | "ogg" | "aac"))
                        .unwrap_or_else(|| "mp3".to_owned());
                    let stem = std::path::Path::new(&filename).file_stem().and_then(|s| s.to_str()).unwrap_or("Track").to_owned();
                    let Ok(Ok(raw)) = tokio::task::spawn_blocking(move || handle.read_bytes()).await else { continue };
                    if raw.is_empty() {
                        continue;
                    }
                    let (title, artist, album_title) = crate::audio_tags::read_tags(&raw, &stem);
                    let arc_bytes: std::sync::Arc<[u8]> = raw.into();
                    let dur_ms = glint_core::audio::probe_duration_ms(arc_bytes.clone(), &ext);
                    let mut hash = 0xcbf2_9ce4_8422_2325u64;
                    for b in filename.as_bytes().iter().chain(arc_bytes.iter().take(4096)) {
                        hash = (hash ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3);
                    }
                    hash ^= arc_bytes.len() as u64;
                    let mut track_id = format!("local-{hash:016x}");
                    if let Ok(ugc_id) = backend.playlist_upload_ugc(uid, kind, &filename, &arc_bytes).await
                        && !ugc_id.trim().is_empty()
                    {
                        track_id = ugc_id;
                    }
                    let artists = if artist.trim().is_empty() { Vec::new() } else { vec![glint_core::api::Artist { id: String::new(), name: artist, ..Default::default() }] };
                    let albums = match album_title {
                        Some(al) => vec![glint_core::api::Album { id: String::new(), title: al, ..Default::default() }],
                        None => Vec::new(),
                    };
                    let track = Track { id: track_id.clone(), title, artists, albums, duration_ms: dur_ms, available: Some(true), ..Default::default() };
                    if let Some(ds) = &store {
                        let _ = ds.put_audio_with_ext(&format!("{track_id}-Best-original"), &arc_bytes, &ext);
                        let _ = ds.put(&crate::store::DownloadedTrack { track: track.clone(), lyrics: glint_core::api::Lyrics::default(), ext: ext.clone() });
                    }
                    loaded.push(track);
                }
                loaded
            },
            move |s, _, loaded| {
                if loaded.is_empty() {
                    let msg = s.tr(S::TrackUploadFailed);
                    s.toast_error_in(crate::app::ToastGroup::Playlist, msg);
                    return;
                }
                let key = format!("{uid}:{kind}");
                for t in loaded.into_iter().rev() {
                    s.downloads.insert(t.id.clone(), crate::app::DownloadState::Done);
                    s.download_titles.insert(t.id.clone(), t.full_title());
                    s.downloaded_tracks.insert(t.id.clone(), t.clone());
                    if !s.download_order.contains(&t.id) {
                        s.download_order.insert(0, t.id.clone());
                    }
                    {
                        let entry = s.local_playlists.entry(key.clone()).or_default();
                        entry.local_tracks.retain(|x| x.id != t.id);
                        entry.local_tracks.insert(0, t.clone());
                        if !entry.order.is_empty() {
                            entry.order.retain(|x| *x != t.id);
                            entry.order.insert(0, t.id.clone());
                        }
                    }
                    if s.page == Page::Playlist(uid, kind) {
                        s.detail.tracks.retain(|x| x.id != t.id);
                        s.push_detail_track(t);
                    }
                }
                s.store.save_local_playlists(&s.local_playlists);
                let msg = s.tr(S::TrackUploaded);
                s.toast_success_in(crate::app::ToastGroup::Playlist, msg);
            },
        );
    }
}
