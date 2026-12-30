use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex};

use glint_core::api::Track;

use crate::app::{DownloadActivity, DownloadFail, DownloadState, Load, Page, State};
use crate::i18n::S;
use crate::store::{DownloadedTrack, QualityPref};

const DOWNLOAD_PARALLEL: usize = 3;

impl State {
    pub fn ask_download(&mut self, tracks: Vec<Track>) {
        let tracks: Vec<Track> = tracks.into_iter().filter(|track| !matches!(self.downloads.get(&track.id), Some(DownloadState::Downloading | DownloadState::Done))).collect();
        if tracks.len() > 1 {
            self.download_quality = self.settings.quality;
            self.download_confirm = Some(tracks);
        } else {
            self.download_tracks(tracks, self.settings.quality);
        }
    }

    pub fn confirm_download(&mut self) {
        let quality = self.download_quality;
        if let Some(tracks) = self.download_confirm.take() {
            self.download_tracks(tracks, quality);
        }
    }

    pub fn cancel_download(&mut self) {
        self.download_confirm = None;
    }

    pub fn cancel_active_downloads(&mut self) {
        self.download_epoch.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.downloads.retain(|_, st| !matches!(st, DownloadState::Downloading));
        self.download_activity = None;
        self.download_source = None;
        crate::haptic::light();
        let msg = match self.lang {
            crate::i18n::Lang::Ru => "Загрузка отменена",
            crate::i18n::Lang::En => "Download cancelled",
        };
        self.toast_in(crate::app::ToastGroup::Downloads, msg);
    }

    pub fn cancel_single_download(&mut self, id: &str) {
        let prev = self.downloads.get(id).copied();
        if matches!(prev, Some(DownloadState::Downloading | DownloadState::Failed)) {
            self.downloads.remove(id);
            self.download_errors.remove(id);
            self.download_order.retain(|x| x != id);
            if matches!(prev, Some(DownloadState::Downloading))
                && let Some(activity) = &mut self.download_activity
            {
                activity.active = activity.active.saturating_sub(1);
                activity.total = activity.total.saturating_sub(1);
                activity.changed_at = self.now;
                if activity.active == 0 && activity.failed == 0 {
                    self.download_activity = None;
                }
            }
            if !self.downloads.values().any(|st| matches!(st, DownloadState::Downloading)) {
                self.download_epoch.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }
            crate::haptic::tick();
        }
    }

    pub fn retry_failed_downloads(&mut self) {
        let mut seen = HashSet::new();
        let mut to_retry = Vec::new();
        for id in self.download_order.iter().chain(self.downloads.keys()) {
            if !seen.insert(id.as_str()) {
                continue;
            }
            if matches!(self.downloads.get(id), Some(DownloadState::Failed))
                && let Some(track) = self.downloaded_tracks.get(id).cloned()
            {
                to_retry.push(track);
            }
        }
        if !to_retry.is_empty() {
            let quality = self.download_quality;
            self.download_tracks(to_retry, quality);
        }
    }

    pub fn download_progress_of(&self, tracks: &[Track]) -> (usize, usize, usize) {
        let mut done = 0usize;
        let mut active = 0usize;
        for t in tracks {
            match self.downloads.get(&t.id) {
                Some(DownloadState::Done) => done += 1,
                Some(DownloadState::Downloading) => active += 1,
                _ => {}
            }
        }
        (done, active, tracks.len())
    }

    pub fn ask_delete_download(&mut self, track: Track) {
        if matches!(self.downloads.get(&track.id), Some(DownloadState::Done)) {
            self.delete_download_confirm = Some(vec![track]);
        }
    }

    pub fn ask_delete_downloads(&mut self, tracks: Vec<Track>) {
        let tracks: Vec<Track> = tracks.into_iter().filter(|track| matches!(self.downloads.get(&track.id), Some(DownloadState::Done))).collect();
        if !tracks.is_empty() {
            self.delete_download_confirm = Some(tracks);
        }
    }

    pub fn confirm_delete_download(&mut self) {
        let Some(tracks) = self.delete_download_confirm.take() else { return };
        let Some(store) = &self.download_store else { return };
        let mut failed = false;
        let mut removed = HashSet::with_capacity(tracks.len());
        for track in tracks {
            if store.remove(&track.id).is_err() {
                failed = true;
                continue;
            }
            self.downloads.remove(&track.id);
            self.download_errors.remove(&track.id);
            self.deleted_downloads.insert(track.id.clone());
            self.download_titles.remove(&track.id);
            self.downloaded_tracks.remove(&track.id);
            removed.insert(track.id);
        }
        if !removed.is_empty() {
            self.download_order.retain(|id| !removed.contains(id));
        }
        if failed {
            self.toast_error_in(crate::app::ToastGroup::Downloads, self.tr(S::DownloadDeleteFailed));
        } else {
            self.toast_in(crate::app::ToastGroup::Downloads, self.tr(S::DownloadDeleted));
        }
    }

    pub fn cancel_delete_download(&mut self) {
        self.delete_download_confirm = None;
    }

    pub fn download_detail(&mut self) {
        let Some(page) = self.detail.page.clone() else { return };
        if self.detail.is_artist {
            if let Load::Ready(tracks) = &self.detail.all_tracks {
                self.ask_download(tracks.clone());
                return;
            }
            if self.detail.all_tracks.is_loading() {
                return;
            }
            let generation = self.detail.generation;
            let Page::Artist(id) = page else { return };
            self.detail.all_tracks = Load::Loading;
            let (backend, fc, fc_on) = (self.backend.clone(), self.fkcensor.clone(), self.settings.fkcensor);
            self.job(async move { backend.artist_tracks(&id, &fc, fc_on).await }, move |s, _, result| {
                if s.detail.generation != generation {
                    return;
                }
                match result {
                    Ok(tracks) => {
                        s.detail.all_tracks = Load::Ready(tracks.clone());
                        s.ask_download(tracks);
                    }
                    Err(error) => {
                        s.detail.all_tracks = Load::Failed(error.to_string());
                        s.error_toast(&error);
                    }
                }
            });
            return;
        }
        self.ask_download(self.detail.tracks.clone());
    }

    pub fn delete_detail_downloads(&mut self) {
        let tracks = if self.detail.is_artist {
            match &self.detail.all_tracks {
                Load::Ready(tracks) => tracks.clone(),
                _ => return,
            }
        } else {
            self.detail.tracks.clone()
        };
        self.ask_delete_downloads(tracks);
    }

    pub fn download_tracks(&mut self, tracks: Vec<Track>, quality: QualityPref) {
        if tracks.is_empty() {
            return;
        }
        let mut incoming = HashSet::with_capacity(tracks.len());
        let mut front = Vec::with_capacity(tracks.len());
        for track in &tracks {
            self.deleted_downloads.remove(&track.id);
            self.download_errors.remove(&track.id);
            self.downloads.insert(track.id.clone(), DownloadState::Downloading);
            self.download_titles.insert(track.id.clone(), track.full_title());
            self.downloaded_tracks.insert(track.id.clone(), track.clone());
            if incoming.insert(track.id.clone()) {
                front.push(track.id.clone());
            }
        }
        front.reverse();
        self.download_order.retain(|id| !incoming.contains(id));
        front.append(&mut self.download_order);
        self.download_order = front;

        let Some(downloads) = self.download_store.clone() else {
            for track in &tracks {
                self.downloads.insert(track.id.clone(), DownloadState::Failed);
                self.download_errors.insert(track.id.clone(), DownloadFail::Storage);
            }
            self.toast(self.tr(S::PlaybackFailed));
            return;
        };
        let backend = self.backend.clone();
        let cache = self.cache.clone();
        let quality = quality.api();
        let fkcensor = self.fkcensor.clone();
        let fkcensor_on = self.settings.fkcensor;
        let source_page = match &self.page {
            Page::Library | Page::Album(_) | Page::Playlist(..) | Page::Artist(_) => Some(self.page.clone()),
            _ => tracks.first().and_then(|t| t.albums.first()).map(|a| Page::Album(a.id.clone())),
        };
        if source_page.is_some() {
            self.download_source = source_page;
        }
        if let Some(activity) = &mut self.download_activity
            && activity.active > 0
        {
            activity.total += tracks.len();
            activity.active += tracks.len();
            activity.changed_at = self.now;
        } else {
            self.download_activity = Some(DownloadActivity { total: tracks.len(), active: tracks.len(), done: 0, failed: 0, changed_at: self.now });
        }
        let Some(app) = self.app.clone() else { return };
        let epoch_arc = self.download_epoch.clone();
        let my_epoch = epoch_arc.load(std::sync::atomic::Ordering::SeqCst);
        let queue = Arc::new(Mutex::new(VecDeque::from(tracks)));
        let workers = DOWNLOAD_PARALLEL.min(queue.lock().map_or(1, |q| q.len()).max(1));
        for _ in 0..workers {
            let queue = queue.clone();
            let app = app.clone();
            let epoch_arc = epoch_arc.clone();
            let job_backend = backend.clone();
            let job_downloads = downloads.clone();
            let job_cache = cache.clone();
            let job_art = self.art.clone();
            let job_fkcensor = fkcensor.clone();
            crate::net::spawn(async move {
                if fkcensor_on && let crate::net::Backend::Live(client) = &job_backend {
                    job_fkcensor.ensure_loaded(client).await;
                }
                loop {
                    if epoch_arc.load(std::sync::atomic::Ordering::SeqCst) != my_epoch {
                        break;
                    }
                    let track = {
                        let mut g = queue.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
                        g.pop_front()
                    };
                    let Some(track) = track else { break };
                    let id = track.id.clone();
                    let result = if !track.is_available() && !(fkcensor_on && job_fkcensor.has_track(&track.id)) {
                        Err(DownloadFail::Unavailable)
                    } else {
                        download_one_track(&track, quality, &job_backend, &job_downloads, job_cache.as_ref(), &job_art, &job_fkcensor, fkcensor_on).await
                    };
                    if epoch_arc.load(std::sync::atomic::Ordering::SeqCst) != my_epoch {
                        break;
                    }
                    app.update(move |s, _tx| {
                        if s.download_epoch.load(std::sync::atomic::Ordering::SeqCst) != my_epoch {
                            return;
                        }
                        let ok = result.is_ok();
                        if result == Ok(true) {
                            s.clean_tracks.insert(id.clone());
                        }
                        match result {
                            Ok(_) => {
                                s.download_errors.remove(&id);
                            }
                            Err(why) => {
                                s.download_errors.insert(id.clone(), why);
                            }
                        }
                        s.downloads.insert(id, if ok { DownloadState::Done } else { DownloadState::Failed });
                        if let Some(activity) = &mut s.download_activity {
                            activity.active = activity.active.saturating_sub(1);
                            if ok {
                                activity.done += 1;
                            } else {
                                activity.failed += 1;
                            }
                            activity.changed_at = s.now;
                        }
                    });
                }
            });
        }
    }
}

#[expect(clippy::too_many_arguments, reason = "isolated async download helper per track")]
async fn download_one_track(
    track: &Track,
    quality: glint_core::api::Quality,
    backend: &crate::net::Backend,
    downloads: &Arc<crate::store::DownloadStore>,
    cache: Option<&Arc<glint_core::audio::DiskCache>>,
    art: &crate::art::ArtCache,
    fkcensor: &crate::fkcensor::FkCensor,
    fkcensor_on: bool,
) -> Result<bool, DownloadFail> {
    let cover_tpl = track.cover_template().map(str::to_owned);
    let cover_url = cover_tpl.as_deref().map(|t| glint_core::api::cover::url(t, crate::art::COVER_LG));
    let mut dep_templates: Vec<String> = Vec::new();
    for alb in &track.albums {
        if let Some(tpl) = alb.cover_template()
            && cover_tpl.as_deref() != Some(tpl)
            && !dep_templates.iter().any(|s| s == tpl)
        {
            dep_templates.push(tpl.to_owned());
        }
    }
    for artist in &track.artists {
        if let Some(tpl) = artist.cover_template()
            && !dep_templates.iter().any(|s| s == tpl)
        {
            dep_templates.push(tpl.to_owned());
        }
    }
    let raw_tmp = downloads.temp_path(&format!("raw-{}", track.id));
    let extras = async {
        let lyrics = tokio::time::timeout(std::time::Duration::from_secs(8), backend.lyrics(track, fkcensor, fkcensor_on)).await.ok().and_then(Result::ok).unwrap_or_default();
        let (cover_png, cover_raw) = match cover_tpl.as_deref() {
            None => (None, None),
            Some(tpl) => {
                let raw = fetch_and_store_offline_art(tpl, backend, downloads, cache, Some(art)).await;
                let png = match &raw {
                    Some(bytes) => {
                        let bytes = bytes.clone();
                        tokio::task::spawn_blocking(move || {
                            let img = crate::art::decode(&bytes, crate::art::COVER_LG)?;
                            crate::art::encode_png(&img)
                        })
                        .await
                        .ok()
                        .flatten()
                    }
                    None => match cover_url.as_deref() {
                        Some(url) => match crate::net::decode_image(backend, url, crate::art::COVER_LG).await {
                            Some(image) => tokio::task::spawn_blocking(move || crate::art::encode_png(&image)).await.ok().flatten(),
                            None => None,
                        },
                        None => None,
                    },
                };
                (png, raw)
            }
        };
        for tpl in &dep_templates {
            let _ = fetch_and_store_offline_art(tpl, backend, downloads, cache, Some(art)).await;
        }
        (lyrics, cover_png, cover_raw)
    };
    let file = async {
        let mut attempt = 0u32;
        loop {
            match backend.download_audio_to_file(track, quality, Some(downloads.clone()), fkcensor, fkcensor_on, true, &raw_tmp).await {
                Err(e) if e.is_transient() && attempt < 2 => {
                    let _ = std::fs::remove_file(&raw_tmp);
                    attempt += 1;
                    tokio::time::sleep(std::time::Duration::from_millis(1000 * u64::from(attempt))).await;
                }
                other => break other,
            }
        }
    };
    let (audio, (lyrics, cover, cover_raw)) = tokio::join!(file, extras);
    let audio = match audio {
        Ok(audio) => audio,
        Err(e) => {
            let _ = std::fs::remove_file(&raw_tmp);
            return Err(DownloadFail::of(&e));
        }
    };
    let put_track = track.clone();
    let put_downloads = downloads.clone();
    let put_cache = cache.cloned();
    let stored = tokio::task::spawn_blocking(move || {
        let variant = if audio.clean { "replacement" } else { "original" };
        let audio_key = format!("{}-{:?}-{variant}", put_track.id, quality);
        let tagged_tmp = put_downloads.temp_path(&format!("tag-{}", put_track.id));
        let (final_path, final_ext, remove_final_on_err) =
            if audio.is_mp4_flac && crate::audio_tags::remux_flac_from_mp4_file(&audio.path, &tagged_tmp, &put_track, cover.as_deref()) {
                if audio.is_temp {
                    let _ = std::fs::remove_file(&audio.path);
                }
                (tagged_tmp, "flac", true)
            } else if crate::audio_tags::embed_file(&audio.path, &tagged_tmp, audio.ext, &put_track, cover.as_deref()) {
                if audio.is_temp {
                    let _ = std::fs::remove_file(&audio.path);
                }
                (tagged_tmp, audio.ext, true)
            } else {
                let _ = std::fs::remove_file(&tagged_tmp);
                (audio.path.clone(), audio.ext, audio.is_temp)
            };
        let audio_ok = if !remove_final_on_err && !audio.is_temp { true } else { put_downloads.put_audio_file(&audio_key, &final_path, final_ext).is_ok() };
        if !audio_ok && remove_final_on_err {
            let _ = std::fs::remove_file(&final_path);
        }
        let item = DownloadedTrack { track: put_track, lyrics, ext: final_ext.to_owned() };
        let metadata_ok = audio_ok && put_downloads.put(&item).is_ok();
        if let (Some(url), Some(bytes), Some(cache)) = (cover_url.as_ref(), cover_raw.as_deref(), put_cache.as_ref()) {
            let _ = cache.put(url, bytes);
        }
        metadata_ok.then_some(audio.clean)
    })
    .await
    .ok()
    .flatten();
    stored.ok_or(DownloadFail::Storage)
}

async fn fetch_and_store_offline_art(
    tpl: &str,
    backend: &crate::net::Backend,
    downloads: &Arc<crate::store::DownloadStore>,
    cache: Option<&Arc<glint_core::audio::DiskCache>>,
    art: Option<&crate::art::ArtCache>,
) -> Option<Arc<[u8]>> {
    let url_lg = glint_core::api::cover::url(tpl, crate::art::COVER_LG);
    let dl_check = downloads.clone();
    let k_check = url_lg.clone();
    if let Some(existing) = tokio::task::spawn_blocking(move || dl_check.get_art(&k_check)).await.ok().flatten() {
        return Some(existing);
    }
    let from_ram = art.and_then(|a| a.encoded(&url_lg));
    let disk_cache = cache.cloned();
    let k_disk = url_lg.clone();
    let local = tokio::task::spawn_blocking(move || from_ram.or_else(|| disk_cache.as_ref().and_then(|d| d.get(&k_disk)))).await.ok().flatten();
    let raw = match local {
        Some(bytes) => Some(bytes),
        None => match backend.image_bytes(&url_lg).await {
            Some(bytes) => Some(bytes),
            None => {
                let url_card = glint_core::api::cover::url(tpl, crate::art::COVER_CARD);
                backend.image_bytes(&url_card).await
            }
        },
    };
    if let Some(bytes) = raw {
        let dl_put = downloads.clone();
        let cache_put = cache.cloned();
        let k_put = url_lg;
        let b_put = bytes.clone();
        let _ = tokio::task::spawn_blocking(move || {
            let _ = dl_put.put_art(&k_put, &b_put);
            if let Some(c) = cache_put {
                let _ = c.put(&k_put, &b_put);
            }
        })
        .await;
        return Some(bytes);
    }
    None
}

static OFFLINE_ART_BACKFILL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

impl State {
    pub fn backfill_offline_art(&self) {
        if !self.network.online || self.downloaded_tracks.is_empty() {
            return;
        }
        let Some(downloads) = self.download_store.clone() else { return };
        let mut missing: Vec<String> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();
        for track in self.downloaded_tracks.values() {
            if let Some(tpl) = track.cover_template()
                && seen.insert(tpl.to_owned())
            {
                let url = glint_core::api::cover::url(tpl, crate::art::COVER_LG);
                if !downloads.has_art(&url) {
                    missing.push(tpl.to_owned());
                }
            }
            for alb in &track.albums {
                if let Some(tpl) = alb.cover_template()
                    && seen.insert(tpl.to_owned())
                {
                    let url = glint_core::api::cover::url(tpl, crate::art::COVER_LG);
                    if !downloads.has_art(&url) {
                        missing.push(tpl.to_owned());
                    }
                }
            }
            for artist in &track.artists {
                if let Some(tpl) = artist.cover_template()
                    && seen.insert(tpl.to_owned())
                {
                    let url = glint_core::api::cover::url(tpl, crate::art::COVER_LG);
                    if !downloads.has_art(&url) {
                        missing.push(tpl.to_owned());
                    }
                }
            }
        }
        if missing.is_empty() {
            return;
        }
        if OFFLINE_ART_BACKFILL.swap(true, std::sync::atomic::Ordering::SeqCst) {
            return;
        }
        let backend = self.backend.clone();
        let cache = self.cache.clone();
        let queue = Arc::new(Mutex::new(VecDeque::from(missing)));
        crate::net::spawn(async move {
            let mut handles = Vec::new();
            for _ in 0..DOWNLOAD_PARALLEL {
                let q = queue.clone();
                let b = backend.clone();
                let dl = downloads.clone();
                let c = cache.clone();
                handles.push(tokio::spawn(async move {
                    loop {
                        let next = q.lock().ok().and_then(|mut g| g.pop_front());
                        let Some(tpl) = next else { break };
                        let _ = fetch_and_store_offline_art(&tpl, &b, &dl, c.as_ref(), None).await;
                    }
                }));
            }
            for h in handles {
                let _ = h.await;
            }
            OFFLINE_ART_BACKFILL.store(false, std::sync::atomic::Ordering::SeqCst);
        });
    }
}
