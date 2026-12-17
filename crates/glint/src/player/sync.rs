//! Per-frame playback sync, session snapshot/restore, simulated spectrum and play reporting.

use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use ym_api::{Track, YnisonNow, YnisonState, YnisonTrack};
use ym_audio::Event;

use super::write_time;
use crate::app::{FromName, Load, Page, PlayingFrom, Session, Source, State};
use crate::i18n::S;
use crate::store::{PlaybackSnapshot, Repeat};

fn unix_millis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// The track playing now, as the play report will tell it: how long it really played and where it stopped.
pub struct Listen {
    track_id: String,
    album_id: Option<String>,
    play_id: String,
    length_secs: f64,
    played_secs: f64,
    end_secs: f64,
}

impl Listen {
    pub(super) fn of(track: &Track) -> Listen {
        use std::sync::atomic::{AtomicU64, Ordering};
        static N: AtomicU64 = AtomicU64::new(0);
        let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        Listen {
            track_id: track.id.clone(),
            album_id: track.albums.first().map(|a| a.id.clone()),
            play_id: format!("{now:x}-{:x}-{:x}", std::process::id(), N.fetch_add(1, Ordering::Relaxed)),
            length_secs: track.duration_ms.unwrap_or(0) as f64 / 1000.0,
            played_secs: 0.0,
            end_secs: 0.0,
        }
    }
}

impl State {
    pub fn sync_lives(&self) {
        let (pos, dur) = (self.player.pos_ms, self.player.dur_ms);
        let secs = pos / 1000;
        if self.clock_secs.replace(secs) != secs {
            let mut text = self.clock_text.borrow_mut();
            text.clear();
            write_time(&mut text, secs);
            self.lives.clock.set(text.as_str());
        }
        let left = dur.saturating_sub(pos) / 1000;
        if self.remaining_secs.replace(left) != left {
            let mut text = self.remaining_text.borrow_mut();
            text.clear();
            text.push('-');
            write_time(&mut text, left);
            self.lives.remaining.set(text.as_str());
        }
        let frac = if dur > 0 { (pos as f32 / dur as f32).clamp(0.0, 1.0) } else { 0.0 };
        let wd = self.seek_w_dock.get();
        if wd > 0.0 {
            self.update_seek_live(true, wd, frac);
        }
        let wn = self.seek_w_np.get();
        if wn > 0.0 {
            self.update_seek_live(false, wn, frac);
        }
        let wh = self.seek_w_home.get();
        if wh > 0.0 {
            self.update_home_seek_live(wh, frac);
        }
    }

    /// Updates Home's slim top-edge seek bar (or full-height pill fill wall on mobile) `Live`
    /// fill and thumb rects when its 0.5 pt quantized width changes.
    pub fn update_home_seek_live(&self, width: f32, frac: f32) -> (&rune::Live<[f32; 4]>, &rune::Live<[f32; 4]>) {
        let h = self.seek_h_home.get();
        let w = (width * frac).max(if frac > 0.002 { 3.0 } else { 0.0 });
        let q = (w * 2.0).round() as u32;
        let fill_w = q as f32 * 0.5;
        let thumb_x = (width * frac - 4.0).clamp(0.0, (width - 8.0).max(0.0));
        self.seek_w_home.set(width);
        if self.seek_px_home.replace(q) != q {
            self.lives.seek_home.set([0.0, 0.0, fill_w, h]);
            self.lives.seek_home_thumb.set([thumb_x, 0.0, 8.0, 8.0]);
        }
        (&self.lives.seek_home, &self.lives.seek_home_thumb)
    }

    /// Updates Home's mobile full-height title pill progress wall `Live` rect.
    pub fn update_home_wall_live(&self, width: f32, height: f32, frac: f32) -> &rune::Live<[f32; 4]> {
        let h_changed = (self.seek_h_home.replace(height) - height).abs() > 0.1;
        let w = if frac > 0.002 { (width * frac).max(2.0) } else { 0.0 };
        let q = (w * 2.0).round() as u32;
        let fill_w = q as f32 * 0.5;
        self.seek_w_home.set(width);
        if self.seek_px_home.replace(q) != q || h_changed {
            self.lives.seek_home.set([0.0, 0.0, fill_w, height]);
        }
        &self.lives.seek_home
    }

    /// Updates the mobile mini-player full-height progress wall `Live` rect.
    pub fn update_dock_wall_live(&self, width: f32, height: f32, frac: f32) -> &rune::Live<[f32; 4]> {
        let h_changed = (self.seek_h_dock.replace(height) - height).abs() > 0.1;
        let w = if frac > 0.002 { (width * frac).max(2.0) } else { 0.0 };
        let q = (w * 2.0).round() as u32;
        let fill_w = q as f32 * 0.5;
        self.seek_w_dock.set(width);
        if self.seek_px_dock.replace(q) != q || h_changed {
            self.lives.seek_dock.set([0.0, 0.0, fill_w, height]);
        }
        &self.lives.seek_dock
    }

    /// Updates a native seek bar's `Live` fill and hover-thumb rects only when its 0.5 pt
    /// quantized pixel width changes.
    pub fn update_seek_live(&self, dock: bool, width: f32, frac: f32) -> (&rune::Live<[f32; 4]>, &rune::Live<[f32; 4]>) {
        let w = (width * frac).max(if frac > 0.002 { 4.0 } else { 0.0 });
        let q = (w * 2.0).round() as u32;
        let fill_w = q as f32 * 0.5;
        let thumb_x = (width * frac - 6.0).clamp(0.0, (width - 12.0).max(0.0));
        if dock {
            let h = self.seek_h_dock.get();
            let thumb_x = (width * frac - 4.0).clamp(0.0, (width - 8.0).max(0.0));
            self.seek_w_dock.set(width);
            if self.seek_px_dock.replace(q) != q {
                self.lives.seek_dock.set([0.0, 0.0, fill_w, h]);
                self.lives.seek_dock_thumb.set([thumb_x, 0.0, 8.0, 8.0]);
            }
            (&self.lives.seek_dock, &self.lives.seek_dock_thumb)
        } else {
            let h = self.seek_h_np.get();
            self.seek_w_np.set(width);
            if self.seek_px_np.replace(q) != q {
                self.lives.seek_np.set([0.0, 0.0, fill_w, h]);
                self.lives.seek_np_thumb.set([thumb_x, 0.0, 12.0, 12.0]);
            }
            (&self.lives.seek_np, &self.lives.seek_np_thumb)
        }
    }

    pub fn playback_snapshot(&self) -> Option<PlaybackSnapshot> {
        let index = self.player.index?;
        let queue = &self.player.queue;
        if index >= queue.len() {
            return None;
        }
        let from = index.saturating_sub(100);
        let to = (index + 200).min(queue.len());
        let wave = match &self.player.source {
            Source::Wave { preset, .. } => Some(preset.clone()),
            Source::Manual => None,
        };
        Some(PlaybackSnapshot {
            queue: queue[from..to].to_vec(),
            index: index - from,
            pos_ms: self.player.pos_ms,
            wave,
            saved_at_ms: unix_millis(),
        })
    }

    pub fn save_playback_now(&mut self) {
        self.playback_dirty = false;
        self.playback_saved_at = self.now;
        if self.headless {
            return;
        }
        let snap = self.playback_snapshot().unwrap_or_default();
        self.store.save_playback(&snap);
    }

    pub fn save_playback_async(&mut self) {
        self.playback_dirty = false;
        self.playback_saved_at = self.now;
        if self.headless {
            return;
        }
        let snap = self.playback_snapshot().unwrap_or_default();
        self.store.save_playback_async(snap);
    }

    /// Puts last time's track back in the player, paused where it was: nothing is fetched until play.
    pub fn restore_playback(&mut self, snap: PlaybackSnapshot) {
        if snap.index >= snap.queue.len() || self.player.index.is_some() {
            return;
        }
        let track = snap.queue[snap.index].clone();
        let dur = track.duration_ms.unwrap_or(0);
        let pos = if dur > 0 { snap.pos_ms.min(dur.saturating_sub(1000)) } else { snap.pos_ms };
        self.player.original = snap.queue.clone();
        self.player.queue = snap.queue;
        self.player.index = Some(snap.index);
        let restored_wave = snap.wave.as_deref().and_then(|preset| preset.strip_prefix("track:"))
            .and_then(|id| self.player.queue.iter().find(|t| t.id == id))
            .map(Track::full_title);
        self.player.source = match snap.wave {
            Some(preset) => Source::Wave { preset, batch: None, session: None, round: 0 },
            None => Source::Manual,
        };
        if let Some(name) = restored_wave {
            self.playing_from = Some(PlayingFrom { wave: true, kind: S::WaveByTrack, name: FromName::Text(name), page: None });
        }
        self.player.playing = false;
        self.player.loading = false;
        self.player.pos_ms = pos;
        self.player.dur_ms = dur;
        self.player.resume_ms = Some(pos);
        self.player.current_audio = None;
        self.player.next_audio = None;
        self.ynison_seen_ms = self.ynison_seen_ms.max(snap.saved_at_ms);
        self.load_lyrics_for_current();
        self.probe_max_quality(&track);
        if let Some(key) = State::cover_key(track.cover_template()) {
            self.art.pixels(&key);
        }
        self.sync_lives();
    }

    /// Builds a Ynison snapshot of the current queue window and playback position.
    pub fn ynison_now(&self) -> Option<YnisonNow> {
        let idx = self.player.index?;
        let cur = self.player.queue.get(idx)?;
        if cur.id.is_empty() || cur.id.starts_with("local:") {
            return None;
        }
        let win_start = idx.saturating_sub(20);
        let win_end = (idx + 41).min(self.player.queue.len());
        let mut tracks = Vec::with_capacity(win_end - win_start);
        let mut mapped_idx = None;
        for (i, t) in self.player.queue[win_start..win_end].iter().enumerate() {
            if t.id.is_empty() || t.id.starts_with("local:") {
                continue;
            }
            if win_start + i == idx {
                mapped_idx = Some(tracks.len());
            }
            tracks.push(YnisonTrack {
                id: t.id.clone(),
                album_id: t.albums.first().map(|a| a.id.clone()).unwrap_or_default(),
                title: t.full_title(),
            });
        }
        let mapped_idx = mapped_idx?;
        let plat = if cfg!(target_os = "android") { "android" } else { "desktop_win" };
        let (entity_type, entity_id, from, session) = match &self.player.source {
            Source::Wave { preset, session, .. } => {
                let station_id = if preset.contains(':') { preset.clone() } else { format!("user:{preset}") };
                ("RADIO", station_id, format!("{plat}-radio-default"), session.clone().unwrap_or_default())
            }
            Source::Manual => match self.playing_from.as_ref() {
                Some(pf) if pf.kind == S::Liked => {
                    let uid = self.account.as_ref().map_or(0, |a| a.uid);
                    if uid != 0 {
                        ("PLAYLIST", format!("{uid}:3"), format!("{plat}-own_tracks-track-default"), String::new())
                    } else {
                        ("VARIOUS", String::new(), format!("{plat}-own_tracks-track-default"), String::new())
                    }
                }
                Some(pf) => match &pf.page {
                    Some(Page::Album(id)) => ("ALBUM", id.clone(), format!("{plat}-album-default"), String::new()),
                    Some(Page::Playlist(uid, kind)) => ("PLAYLIST", format!("{uid}:{kind}"), format!("{plat}-playlist-default"), String::new()),
                    Some(Page::Artist(id)) => ("ARTIST", id.clone(), format!("{plat}-artist-default"), String::new()),
                    _ => ("VARIOUS", String::new(), format!("{plat}-default"), String::new()),
                },
                None => ("VARIOUS", String::new(), format!("{plat}-default"), String::new()),
            },
        };
        let repeat_mode = match self.player.repeat {
            Repeat::Off => "NONE",
            Repeat::All => "ALL",
            Repeat::One => "ONE",
        };
        let duration_ms = self.player.dur_ms.max(cur.duration_ms.unwrap_or(0));
        let progress_ms = if duration_ms > 0 { self.player.pos_ms.min(duration_ms) } else { self.player.pos_ms };
        Some(YnisonNow {
            entity_type,
            entity_id,
            from,
            tracks,
            index: mapped_idx,
            progress_ms,
            duration_ms,
            repeat_mode,
            session,
        })
    }

    /// Marks playback as changed so the next debounced tick publishes it to Ynison.
    pub fn mark_ynison_dirty(&mut self) {
        self.ynison_dirty = true;
        self.ynison_local_touched = true;
    }

    /// Fetches the latest cross-device playback state from Ynison and restores it if newer.
    pub fn pull_ynison(&mut self, boot: bool) {
        if self.headless || self.session != Session::Live || !self.network.online || self.ynison_pull_in_flight {
            return;
        }
        self.ynison_pull_in_flight = true;
        self.ynison_pulled_at = self.now;
        let b = self.backend.clone();
        let dev = self.ynison_device_id.clone();
        let boot_gen = self.boot_gen;
        self.job(
            async move {
                let state = b.ynison_playing(&dev).await.ok().flatten()?;
                if state.track_ids.is_empty() || state.index >= state.track_ids.len() {
                    return None;
                }
                let start = state.index.saturating_sub(20);
                let end = (state.index + 41).min(state.track_ids.len());
                let window_ids: Vec<String> = state.track_ids[start..end].to_vec();
                let target_id = state.track_ids[state.index].clone();
                let fetched = b.tracks(&window_ids).await.ok()?;
                if fetched.is_empty() {
                    return None;
                }
                let by_id: HashMap<String, Track> = fetched.into_iter().map(|t| (t.id.clone(), t)).collect();
                let mut ordered = Vec::with_capacity(window_ids.len());
                let mut target_idx = None;
                for id in window_ids {
                    if let Some(track) = by_id.get(&id) {
                        if id == target_id && target_idx.is_none() {
                            target_idx = Some(ordered.len());
                        }
                        ordered.push(track.clone());
                    }
                }
                let idx = target_idx?;
                Some((state, ordered, idx))
            },
            move |s, _, res| {
                s.ynison_pull_in_flight = false;
                if s.boot_gen != boot_gen || s.session != Session::Live {
                    return;
                }
                let Some((remote, tracks, idx)) = res else { return };
                s.apply_ynison_state(remote, tracks, idx, boot);
            },
        );
    }

    fn apply_ynison_state(&mut self, remote: YnisonState, tracks: Vec<Track>, idx: usize, boot: bool) {
        if idx >= tracks.len() || self.player.playing || self.player.loading {
            return;
        }
        if boot && self.ynison_local_touched {
            return;
        }
        let remote_id = tracks[idx].id.as_str();
        let local_id = self.current().map(|t| t.id.as_str());
        let from_other = !remote.device_id.is_empty() && remote.device_id != self.ynison_device_id;
        let newer = remote.timestamp_ms > self.ynison_seen_ms;
        let should_apply = if local_id.is_none() {
            true
        } else if (!from_other && !boot) || (!newer && self.ynison_seen_ms > 0) {
            false
        } else {
            local_id != Some(remote_id) || self.player.pos_ms.abs_diff(remote.progress_ms) > 5_000
        };
        self.ynison_seen_ms = self.ynison_seen_ms.max(remote.timestamp_ms);
        if !should_apply {
            return;
        }
        let track = tracks[idx].clone();
        let dur = track.duration_ms.unwrap_or(0);
        let pos = if dur > 0 { remote.progress_ms.min(dur.saturating_sub(1000)) } else { remote.progress_ms };
        self.player.original = tracks.clone();
        self.player.queue = tracks;
        self.player.index = Some(idx);
        self.player.source = if remote.entity_type == "RADIO" && !remote.entity_id.is_empty() {
            let preset = remote.entity_id.strip_prefix("user:").unwrap_or(&remote.entity_id).to_owned();
            Source::Wave { preset, batch: None, session: None, round: 0 }
        } else {
            Source::Manual
        };
        self.playing_from = None;
        self.player.playing = false;
        self.player.loading = false;
        self.player.pos_ms = pos;
        self.player.dur_ms = dur;
        self.player.resume_ms = Some(pos);
        self.player.current_audio = None;
        self.player.next_audio = None;
        self.load_lyrics_for_current();
        self.probe_max_quality(&track);
        if let Some(key) = State::cover_key(track.cover_template()) {
            self.art.pixels(&key);
        }
        self.sync_lives();
        self.save_playback_async();
        crate::diag_log::event("ynison", &format!("restored track={} pos_ms={pos}", track.id));
    }

    /// Publishes current playback state to Ynison in the background.
    pub fn publish_ynison_async(&mut self) {
        if self.headless || self.session != Session::Live || !self.network.online || self.ynison_in_flight {
            return;
        }
        let Some(now) = self.ynison_now() else {
            self.ynison_dirty = false;
            return;
        };
        self.ynison_dirty = false;
        self.ynison_in_flight = true;
        self.ynison_published_at = self.now;
        let b = self.backend.clone();
        let dev = self.ynison_device_id.clone();
        let boot_gen = self.boot_gen;
        self.job(
            async move { b.ynison_publish(&dev, now, Duration::from_secs(8)).await },
            move |s, _, res| {
                s.ynison_in_flight = false;
                if s.boot_gen != boot_gen {
                    return;
                }
                match res {
                    Ok(ts) => {
                        s.ynison_seen_ms = s.ynison_seen_ms.max(ts);
                    }
                    Err(e) => {
                        crate::diag_log::event("ynison", &format!("publish err: {e}"));
                    }
                }
            },
        );
    }

    /// Best-effort bounded publish used when quitting the app so other devices get the final spot.
    pub fn publish_ynison_blocking(&mut self) {
        if self.headless || self.session != Session::Live || !self.network.online {
            return;
        }
        let Some(now) = self.ynison_now() else { return };
        self.ynison_dirty = false;
        let b = self.backend.clone();
        let dev = self.ynison_device_id.clone();
        crate::net::runtime().block_on(async move {
            let _ = tokio::time::timeout(Duration::from_millis(1800), b.ynison_publish(&dev, now, Duration::from_millis(1500))).await;
        });
    }

    /// Pulls the live mixer position into `player.pos_ms` and `dur_ms`. The frame tick runs this
    /// every frame, and `sync_desktop` also runs it when it pushes state with no frame coming
    /// (the app at rest, or the screen locked on Android), so a pause from the notification
    /// player reports where the track really is, not where the last frame left it.
    pub fn sync_engine_position(&mut self) {
        let Some(e) = self.player.engine.as_ref() else { return };
        let st = e.state();
        if st.token != Some(self.player.token) || self.scrubbing {
            return;
        }
        let pos = st.position.as_millis() as u64;
        if let Some((to, at)) = self.player.seek_hold {
            // A seek is settling: keep showing the target. The seek has landed once the engine
            // is within 1.5 s of the target, or has played 1.5 s past it while playing, since
            // no frame may come to notice the timeout below, e.g. on a locked Android phone.
            let off = pos.abs_diff(to);
            if off < 1500 || (self.player.playing && pos > to + 1500) || self.now - at > 0.5 {
                self.player.seek_hold = None;
            } else {
                return;
            }
        }
        self.player.pos_ms = pos;
        if let Some(d) = st.duration {
            self.player.dur_ms = d.as_millis() as u64;
        }
    }

    /// Returns true when something the view shows (not a live value) changed.
    pub fn tick_player(&mut self, dt: f32) -> bool {
        let mut changed = false;
        let playing = self.player.playing && !self.player.loading;
        let pos = self.player.pos_ms;
        let current_id = self.player.index.and_then(|i| self.player.queue.get(i)).map(|t| t.id.as_str());
        if let Some(l) = self.listen.as_mut()
            && current_id == Some(l.track_id.as_str())
        {
            if playing {
                l.played_secs += f64::from(dt);
            }
            l.end_secs = pos as f64 / 1000.0;
        }
        self.sync_engine_position();
        if let Some(e) = self.player.engine.as_ref() {
            if self.needs_audio_analysis() {
                if self.now - self.last_fft_at >= 1.0 / 32.0 || self.last_fft_at > self.now {
                    self.last_fft_at = self.now;
                    e.spectrum(&mut self.spectrum);
                    self.level = e.level();
                    self.tone = e.tone();
                    self.drive = e.drive();
                }
            } else if self.level > 0.0 || self.spectrum.iter().any(|&v| v > 0.0) {
                self.spectrum = [0.0; 32];
                self.level = 0.0;
                self.tone = ym_audio::Tone::default();
                self.drive = ym_audio::Drive::default();
            }
            // Defer prefetching the next track until the final 18 s so two live streams never
            // compete for bandwidth or hold extra temporary files for the whole track.
            if playing
                && self.player.next.is_none()
                && self.player.next_loading.is_none()
                && (self.player.dur_ms == 0 || self.player.dur_ms.saturating_sub(self.player.pos_ms) <= 18_000)
            {
                self.prefetch_next();
            }
        } else {
            let running = self.player.index.is_some() && self.player.playing && !self.player.loading;
            if (running && self.player.sim_started) || (running && self.headless) {
                self.player.pos_ms += (dt * 1000.0) as u64;
                if self.player.dur_ms > 0 && self.player.pos_ms >= self.player.dur_ms {
                    self.player.pos_ms = 0;
                    let token = self.player.token;
                    self.on_audio_event(Event::Ended { token });
                    changed = true;
                }
            }
            if self.active_screen() {
                self.simulate_spectrum(running, dt);
            }
        }
        if let Some(data) = &self.player.stream_data {
            let b = data.buffered_frac();
            if (b - self.player.buffered_frac).abs() >= 0.005 || (b >= 1.0 && self.player.buffered_frac < 1.0) {
                self.player.buffered_frac = b;
                changed = true;
            }
        }
        if self.active_screen() || self.mini_open {
            self.sync_lives();
        }

        if self.active_screen()
            && self.np_open
            && let Load::Ready(l) = &self.lyrics.lyrics
        {
            let active = l.active(self.lyric_ms());
            if active != self.lyrics.active {
                self.lyrics.active = active;
                self.scroll_lyrics = true;
                changed = true;
            }
        }
        changed
    }

    fn simulate_spectrum(&mut self, running: bool, dt: f32) {
        let t = self.now as f32;
        let kick = (-(t * 2.0).fract() * 6.0).exp();
        let mut level = 0.0;
        for (i, b) in self.spectrum.iter_mut().enumerate() {
            let f = i as f32 / 31.0;
            let target = if running {
                let base = (1.0 - f).powf(1.6) * 0.55;
                let wob = 0.5 + 0.5 * (t * (1.3 + f * 3.1) + f * 9.0).sin();
                (base * (0.35 + 0.65 * wob) + kick * (1.0 - f) * 0.35).clamp(0.0, 1.0)
            } else {
                0.0
            };
            *b += (target - *b) * (1.0 - (-dt * 14.0).exp());
            level += *b / 32.0;
        }
        self.level = level;
        self.drive = if running {
            let snare = (-((t * 2.0 + 0.5).fract()) * 7.0).exp();
            let voice = if (t / 3.6).fract() < 0.5 { 0.8 } else { 0.1 };
            ym_audio::Drive {
                kick,
                snare,
                hats: (-((t * 4.0).fract()) * 12.0).exp() * 0.6,
                vocal: voice,
                syllable: if voice > 0.5 { (-((t / 0.45).fract()) * 5.0).exp() } else { 0.0 },
                energy: level,
                onset: 0.0,
            }
        } else {
            ym_audio::Drive::default()
        };
        self.tone = if running {
            const TUNE: [f32; 16] = [60.0, 64.0, 67.0, 72.0, 71.0, 67.0, 64.0, 62.0, 60.0, 62.0, 64.0, 65.0, 67.0, 69.0, 67.0, 64.0];
            const CHORDS: [[usize; 3]; 4] = [[0, 4, 7], [7, 11, 2], [9, 0, 4], [5, 9, 0]];
            let note = TUNE[(t / 0.45) as usize % TUNE.len()];
            let mut chroma = [0.12f32; 12];
            for pc in CHORDS[(t / 1.8) as usize % CHORDS.len()] {
                chroma[pc] = 1.0;
            }
            chroma[note as usize % 12] = chroma[note as usize % 12].max(0.7);
            ym_audio::Tone { chroma, pitch: note, clarity: 0.7, centroid: 0.45 + 0.1 * (t * 0.3).sin() }
        } else {
            ym_audio::Tone::default()
        };
    }

    /// Reports the track that was playing (a second or more of it).
    pub fn finish_listen(&mut self) {
        let Some(l) = self.listen.take() else { return };
        let Some(uid) = self.account.as_ref().map(|a| a.uid).filter(|uid| *uid != 0) else { return };
        if l.played_secs < 1.0 {
            return;
        }
        let report = ym_api::PlayReport {
            track_id: l.track_id,
            album_id: l.album_id,
            playlist_id: None,
            from: "desktop_win-glint".into(),
            play_id: l.play_id,
            track_length_secs: l.length_secs,
            total_played_secs: l.played_secs,
            end_position_secs: l.end_secs,
        };
        let b = self.backend.clone();
        self.job(async move { b.report_play(uid, report).await }, |_, _, _| {});
    }
}
