use std::time::Duration;

use glint_core::api::{Track, WaveEvent};

use super::taper;
use crate::app::{FromName, Page, PlayingFrom, Source, State, Station};
use crate::i18n::S;
use crate::store::{Repeat, WaveTune};

const WAVE_AHEAD: usize = 10;

impl State {
    pub fn start_wave(&mut self, preset: &str) {
        self.wave_choice = preset.to_owned();
        self.mark_settings_dirty();
        let seeds = self.wave_seeds(preset);
        let picked_name = if preset == "onyourwave" { None } else { self.wheel_wave(preset).map(|w| w.name.clone()) };
        self.wave_name = picked_name.clone();
        let label = match picked_name {
            Some(name) => FromName::Text(name),
            None => FromName::Word(crate::ui::wave_title(preset)),
        };
        let page = self.wave_target_page(preset).or(Some(Page::Home));
        self.wave_label = Some((S::WaveTitle, label, page));
        self.run_wave(preset);
        self.refresh_wheel_waves_for(&seeds, true);
    }

    pub fn start_station(&mut self, station: &Station, name: &str) {
        crate::haptic::medium();
        glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Tap);
        let id = station.id();
        let (kind, page) = match station {
            Station::Track(tid) => (S::WaveByTrack, self.track_album_page(tid)),
            Station::Artist(a) => (S::WaveByArtist, Some(Page::Artist(a.clone()))),
            Station::Album(a) => (S::WaveByRelease, Some(Page::Album(a.clone()))),
            Station::Collection => (S::WaveByCollection, Some(Page::Library)),
        };
        if !self.network.online && matches!(station, Station::Collection) && self.play_offline_collection_fallback() {
            return;
        }
        self.wave_label = Some((kind, FromName::Text(name.to_owned()), page));
        self.run_wave(&id);
    }

    pub(super) fn play_offline_collection_fallback(&mut self) -> bool {
        let mut tracks: Vec<Track> = self.download_order.iter().filter_map(|id| self.downloaded_tracks.get(id).cloned()).collect();
        if tracks.is_empty() {
            tracks.extend(self.downloaded_tracks.values().cloned());
        }
        if tracks.is_empty() {
            return false;
        }
        self.wave_label = None;
        self.playing_from = Some(PlayingFrom { wave: false, kind: S::DownloadedTracks, name: FromName::Word(S::DownloadedTracks), page: Some(Page::Downloads) });
        self.play_all(tracks, true);
        let msg = match self.lang {
            crate::i18n::Lang::Ru => "Нет интернета — включены скачанные треки в случайном порядке",
            crate::i18n::Lang::En => "No internet: playing downloaded tracks on shuffle",
        };
        self.toast(msg);
        true
    }

    pub fn wave_tune(&self, id: &str) -> WaveTune {
        self.settings.wave_tunes.get(id).copied().unwrap_or_else(|| WaveTune::of(id))
    }

    fn wave_knobs(&self, id: &str) -> Option<glint_core::api::WaveSettings> {
        WaveTune::applies(id).then(|| self.wave_tune(id).knobs())
    }

    pub(crate) fn wave_seeds(&self, id: &str) -> Vec<String> {
        self.wheel_wave(id).map(|w| w.seeds.clone()).unwrap_or_default()
    }

    pub(crate) fn wave_target_page(&self, preset: &str) -> Option<Page> {
        let preset = preset.trim();
        if preset.is_empty() || preset == "onyourwave" || preset == "user:onyourwave" {
            return None;
        }
        if preset == "collection" || preset == "user:collection" {
            return Some(Page::Library);
        }
        if let Some(id) = preset.strip_prefix("artist:").or_else(|| preset.strip_prefix("artist-tracks:")).filter(|id| !id.is_empty()) {
            return Some(Page::Artist(id.to_owned()));
        }
        if let Some(id) = preset.strip_prefix("album:").filter(|id| !id.is_empty()) {
            return Some(Page::Album(id.to_owned()));
        }
        if let Some(rest) = preset.strip_prefix("playlist:") {
            let mut parts = rest.split(':');
            let uid = parts.next()?.parse::<i64>().ok()?;
            let kind = parts.next()?.parse::<i64>().ok()?;
            return (uid > 0 && kind > 0).then_some(Page::Playlist(uid, kind));
        }
        if let Some(id) = preset.strip_prefix("track:").filter(|id| !id.is_empty()) {
            return self.track_album_page(id);
        }
        None
    }

    pub(crate) fn wave_source_page(&self) -> Option<Page> {
        if let Source::Wave { preset, .. } = &self.player.source
            && let Some(page) = self.wave_target_page(preset)
        {
            return Some(page);
        }
        if self.wave_choice != "onyourwave" {
            return self.wave_target_page(&self.wave_choice);
        }
        None
    }

    fn track_album_page(&self, track_id: &str) -> Option<Page> {
        let from_track = |t: &Track| t.albums.first().filter(|a| !a.id.is_empty()).map(|a| Page::Album(a.id.clone()));
        self.current()
            .filter(|t| t.id == track_id)
            .and_then(from_track)
            .or_else(|| self.player.queue.iter().find(|t| t.id == track_id).and_then(from_track))
            .or_else(|| self.detail.tracks.iter().find(|t| t.id == track_id).and_then(from_track))
            .or_else(|| self.library.tracks.get().and_then(|v| v.iter().find(|t| t.id == track_id)).and_then(from_track))
            .or_else(|| self.search.results.get().and_then(|r| r.tracks.results.iter().find(|t| t.id == track_id)).and_then(from_track))
            .or_else(|| self.downloaded_tracks.get(track_id).and_then(from_track))
    }

    pub(crate) fn sync_wave_name_for_lang(&mut self) {
        let set_wave_text = |s: &mut Self, name: FromName| {
            if let Some(pf) = s.playing_from.as_mut()
                && pf.wave
                && pf.kind == S::WaveTitle
            {
                pf.name = name.clone();
            }
            if let Some((kind, label, _)) = s.wave_label.as_mut()
                && *kind == S::WaveTitle
            {
                *label = name;
            }
        };
        if self.wave_choice == "onyourwave" {
            self.wave_name = None;
            set_wave_text(self, FromName::Word(S::WaveTitle));
            return;
        }
        let preset_word = crate::ui::wave_title(&self.wave_choice);
        if preset_word != S::WaveOnYour && self.wave_name.as_deref().is_none_or(|n| crate::app::matches_word(n, preset_word)) {
            self.wave_name = None;
            set_wave_text(self, FromName::Word(preset_word));
            return;
        }
        let stale_default = self.wave_name.as_deref().is_some_and(|n| crate::app::matches_word(n, S::WaveTitle) || crate::app::matches_word(n, S::WaveOnYour));
        if stale_default {
            self.wave_name = None;
            set_wave_text(self, FromName::Word(S::WaveTitle));
        }
    }

    pub(crate) fn sync_wave_name_from_wheel(&mut self) {
        if self.wave_choice == "onyourwave" {
            return;
        }
        let Some(name) = self.wheel_wave(&self.wave_choice).map(|w| w.name.clone()) else {
            return;
        };
        self.wave_name = Some(name.clone());
        if let Some(pf) = self.playing_from.as_mut()
            && pf.wave
            && pf.kind == S::WaveTitle
        {
            pf.name = FromName::Text(name.clone());
        }
        if let Some((kind, label, _)) = self.wave_label.as_mut()
            && *kind == S::WaveTitle
        {
            *label = FromName::Text(name);
        }
    }

    fn run_wave(&mut self, preset: &str) {
        self.player.wave_gen += 1;
        let wave = self.player.wave_gen;
        self.player.wave_fetching = true;
        let (b, p) = (self.backend.clone(), preset.to_owned());
        let p2 = p.clone();
        let knobs = self.wave_knobs(preset);
        let seeds = self.wave_seeds(preset);
        self.job(async move { b.wave(&p2, &seeds, knobs, None, &[], None, 0).await }, move |s, _, res| {
            if s.player.wave_gen != wave {
                return;
            }
            s.player.wave_fetching = false;
            match res {
                Ok(wb) if !wb.batch.tracks.is_empty() => {
                    s.play_queue_skip_disliked(wb.batch.tracks, 0, Source::Wave { preset: p, batch: wb.batch.batch_id, session: wb.session, round: 1 });
                    if let Some((kind, name, page)) = s.wave_label.take() {
                        s.playing_from = Some(PlayingFrom { wave: true, kind, name, page });
                    }
                    s.wave_event(WaveEvent::RadioStarted, 0.0);
                }
                Ok(_) => {
                    let text = s.tr(S::Nothing);
                    s.toast(text);
                }
                Err(e) => {
                    s.wave_label = None;
                    if (matches!(e, glint_core::api::Error::Network(_)) || !s.network.online) && s.play_offline_collection_fallback() {
                        return;
                    }
                    s.error_toast(&e);
                }
            }
        });
    }

    pub(super) fn top_up_queue(&mut self) {
        if self.player.queue_cleared || self.player.wave_fetching || self.now < self.player.queue_retry_at {
            return;
        }
        let remaining = self.player.queue.len().saturating_sub(self.player.index.map_or(0, |i| i + 1));
        if remaining > WAVE_AHEAD {
            return;
        }
        let (preset, session, round) = match self.player.source.clone() {
            Source::Wave { preset, session, round, .. } => (preset, session, round),
            Source::Manual => {
                let Some(cur) = self.current() else { return };
                (Station::Track(cur.id.clone()).id(), None, 0)
            }
        };
        let was_manual = matches!(self.player.source, Source::Manual);
        if self.player.queue.is_empty() {
            return;
        }
        self.player.wave_fetching = true;
        crate::diag_log::event("wave", &format!("topup start kind={} remaining={remaining} session={}", if was_manual { "manual" } else { "wave" }, session.is_some()));
        let wave = self.player.wave_gen;
        let after = self.player.queue.last().map(|t| t.id.clone());
        let played_end = self.player.index.unwrap_or(0).min(self.player.queue.len() - 1);
        let played_start = played_end.saturating_sub(9);
        let recent: Vec<String> = self.player.queue[played_start..=played_end].iter().map(|t| t.id.clone()).collect();
        let b = self.backend.clone();
        let knobs = self.wave_knobs(&preset);
        let seeds = self.wave_seeds(&preset);
        let asked = preset.clone();
        self.job(async move { b.wave(&preset, &seeds, knobs, session.as_deref(), &recent, after.as_deref(), round).await }, move |s, _, res| {
            if s.player.wave_gen != wave {
                crate::diag_log::event("wave", "topup discarded gen");
                return;
            }
            s.player.wave_fetching = false;
            let advance_pending = std::mem::take(&mut s.player.wave_advance_pending);
            if s.player.queue_cleared {
                return;
            }
            let is_asked_wave = matches!(&s.player.source, Source::Wave { preset, .. } if *preset == asked);
            if !is_asked_wave && !(was_manual && matches!(s.player.source, Source::Manual)) {
                return;
            }
            let wb = match res {
                Ok(wb) => wb,
                Err(e) => {
                    crate::diag_log::event("wave", &format!("topup err: {e}"));
                    s.player.queue_retry_at = s.now + 2.0;
                    let at_end = s.player.index.is_some_and(|i| i + 1 >= s.player.queue.len());
                    if (advance_pending || (!s.player.playing && at_end))
                        && (matches!(e, glint_core::api::Error::Network(_)) || !s.network.online)
                        && s.play_offline_collection_fallback()
                    {
                        return;
                    }
                    return;
                }
            };
            let got_count = wb.batch.tracks.len();
            let from = s.player.index.unwrap_or(0).min(s.player.queue.len());
            let mut known: std::collections::HashSet<String> = s.player.queue[from..].iter().map(|t| t.id.clone()).collect();
            let mut fresh: Vec<Track> = Vec::new();
            for t in wb.batch.tracks {
                if s.track_playable(&t) && !s.is_disliked(&t.id) && known.insert(t.id.clone()) {
                    fresh.push(t);
                }
            }
            let fresh_count = fresh.len();
            if was_manual && matches!(s.player.source, Source::Manual) {
                if fresh_count > 0 {
                    let seed_info = s
                        .player
                        .queue
                        .iter()
                        .find(|t| asked == Station::Track(t.id.clone()).id())
                        .map(|t| (t.full_title(), t.albums.first().filter(|a| !a.id.is_empty()).map(|a| Page::Album(a.id.clone()))));
                    s.player.source = Source::Wave { preset: asked, batch: wb.batch.batch_id, session: wb.session, round: 1 };
                    if s.playing_from.is_none()
                        && let Some((name, page)) = seed_info
                    {
                        s.playing_from = Some(PlayingFrom { wave: true, kind: S::WaveByTrack, name: FromName::Text(name), page });
                    }
                }
            } else if let Source::Wave { batch: b, session: sid, round, .. } = &mut s.player.source {
                *b = wb.batch.batch_id;
                if wb.session.is_some() {
                    *sid = wb.session;
                }
                *round += 1;
            }
            crate::diag_log::event("wave", &format!("topup got={got_count} fresh={fresh_count}"));
            let was_idle = !s.player.playing && s.player.index.is_some_and(|i| i + 1 >= s.player.queue.len());
            s.player.queue.extend(fresh.iter().cloned());
            s.player.original.extend(fresh);
            let cur_idx = s.player.index.unwrap_or(0);
            let next_idx = s.next_playable_index(cur_idx, false);
            let remaining_after = s.player.queue.len().saturating_sub(s.player.index.map_or(0, |i| i + 1));
            if (was_idle || advance_pending)
                && let Some(ni) = next_idx
            {
                s.player.queue_empty_streak = 0;
                s.play_index(ni);
                if was_idle && ni != cur_idx {
                    s.trigger_auto_swipe_next();
                }
            } else if remaining_after <= WAVE_AHEAD && fresh_count > 0 {
                s.player.queue_empty_streak = 0;
                s.top_up_queue();
            } else if remaining_after <= WAVE_AHEAD && s.player.queue_empty_streak < 2 {
                s.player.queue_empty_streak += 1;
                crate::diag_log::event("wave", &format!("topup empty streak={}", s.player.queue_empty_streak));
                s.top_up_queue();
            } else if fresh_count > 0 {
                s.player.queue_empty_streak = 0;
                s.player.queue_retry_at = 0.0;
                s.prefetch_next();
            } else {
                s.player.queue_retry_at = s.now + 2.0;
                s.prefetch_next_inner();
            }
        });
    }

    pub(super) fn wave_event(&mut self, event: WaveEvent, played_secs: f64) {
        let Source::Wave { preset, batch, session, .. } = self.player.source.clone() else { return };
        let Some(id) = self.current().map(|t| t.id.clone()) else { return };
        let b = self.backend.clone();
        self.job(async move { b.wave_feedback(&preset, session.as_deref(), event, &id, batch.as_deref(), played_secs).await }, |_, _, _| {});
    }

    pub fn toggle_pause(&mut self) {
        crate::haptic::light();
        if self.current().is_none() {
            if !self.player.queue.is_empty() {
                self.play_index(0);
            }
            return;
        }
        self.player.playing = !self.player.playing;
        self.playback_dirty = true;
        self.mark_ynison_dirty();
        if self.player.playing && self.player.resume_ms.is_some() && !self.player.loading {
            self.load_current();
            return;
        }
        if let Some(e) = &self.player.engine {
            e.set_paused(!self.player.playing);
        }
        if self.player.playing && !self.player.loading && self.player.engine.as_ref().is_some_and(|e| e.state().token.is_none()) {
            if self.player.pos_ms > 0 {
                self.player.resume_ms = Some(self.player.pos_ms);
            }
            self.load_current();
        }
    }

    pub fn can_next(&self) -> bool {
        let p = &self.player;
        p.index.is_some_and(|i| i + 1 < p.queue.len() || p.repeat != Repeat::Off || !p.queue_cleared)
    }

    pub fn can_prev(&self) -> bool {
        let p = &self.player;
        p.index.is_some_and(|i| i > 0 || (p.repeat != Repeat::Off && !p.queue.is_empty()))
    }

    pub fn next(&mut self) {
        if !self.can_next() {
            return;
        }
        crate::haptic::medium();
        glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Tap);
        let skipped = self.player.pos_ms as f64 / 1000.0;
        self.wave_event(WaveEvent::Skip, skipped);
        let Some(i) = self.player.index else { return };
        if let Some(ni) = self.next_playable_index(i, false) {
            self.play_index(ni);
        } else if !self.player.queue_cleared {
            self.player.wave_advance_pending = true;
            self.top_up_queue();
        } else if let Some(ni) = self.next_playable_index(i, true) {
            self.play_index(ni);
        }
    }

    #[allow(dead_code)]
    pub fn skip_current(&mut self) {
        let Some(i) = self.player.index else { return };
        let skipped = self.player.pos_ms as f64 / 1000.0;
        self.wave_event(WaveEvent::Skip, skipped);
        if let Some(ni) = self.next_playable_index(i, false) {
            self.play_index(ni);
        } else if !self.player.queue_cleared {
            self.player.wave_advance_pending = true;
            self.top_up_queue();
        } else if self.player.repeat == Repeat::All
            && let Some(ni) = self.next_playable_index(i, true)
        {
            self.play_index(ni);
        } else {
            self.player.token_seed += 1;
            self.player.token = self.player.token_seed;
            self.player.playing = false;
            self.player.loading = false;
            self.player.pos_ms = 0;
            self.player.next = None;
            self.player.next_audio = None;
            self.player.next_stream_data = None;
            self.player.next_loading = None;
            if let Some(e) = &self.player.engine {
                e.unqueue();
                e.stop();
            }
            self.playback_dirty = true;
        }
    }

    pub fn adjacent_tracks(&self) -> (Option<&Track>, Option<&Track>) {
        let p = &self.player;
        let Some(i) = p.index else { return (None, None) };
        let wrap = p.repeat != Repeat::Off;
        let prev = self.prev_playable_index(i, wrap).and_then(|j| p.queue.get(j));
        let next = self.next_playable_index(i, wrap).and_then(|j| p.queue.get(j));
        (prev, next)
    }

    pub fn prev_track_forced(&mut self) {
        if !self.can_prev() {
            return;
        }
        crate::haptic::medium();
        glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Tap);
        let Some(i) = self.player.index else { return };
        let wrap = self.player.repeat != Repeat::Off;
        if let Some(pi) = self.prev_playable_index(i, wrap) {
            self.play_index(pi);
        } else {
            self.seek_ms(0);
        }
    }

    pub fn prev(&mut self) {
        if !self.can_prev() {
            return;
        }
        crate::haptic::medium();
        glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Tap);
        let Some(i) = self.player.index else { return };
        if self.player.pos_ms > 3500 && !self.player.loading {
            self.seek_ms(0);
        } else if let Some(pi) = self.prev_playable_index(i, self.player.repeat != Repeat::Off) {
            self.play_index(pi);
        } else {
            self.seek_ms(0);
        }
    }

    pub fn seek_frac(&mut self, f: f32) {
        let dur = self.player.dur_ms;
        self.seek_ms((f.clamp(0.0, 1.0) as f64 * dur as f64) as u64);
    }

    pub fn seek_ms(&mut self, ms: u64) {
        if self.player.loading {
            return;
        }
        self.player.pos_ms = ms;
        self.playback_dirty = true;
        self.mark_ynison_dirty();
        if self.player.resume_ms.is_some() {
            self.player.resume_ms = Some(ms);
        } else if let Some(e) = &self.player.engine {
            e.seek(Duration::from_millis(ms));
            self.player.seek_hold = Some((ms, self.now));
        }
        self.lyrics.active = None;
        self.scroll_lyrics = true;
        self.sync_lives();
    }

    pub fn set_volume(&mut self, v: f32) {
        let v = v.clamp(0.0, 1.0);
        if v > 0.01 {
            self.player.unmuted_volume = v;
        }
        self.player.volume = v;
        if let Some(e) = &self.player.engine {
            e.set_volume(taper(v));
        }
        self.sync_lives();
        self.mark_settings_dirty();
    }

    pub fn toggle_mute(&mut self) {
        if self.player.volume > 0.001 {
            self.player.unmuted_volume = self.player.volume;
            self.set_volume(0.0);
        } else {
            let v = if self.player.unmuted_volume > 0.01 { self.player.unmuted_volume } else { 0.8 };
            self.set_volume(v);
        }
    }

    pub fn toggle_shuffle(&mut self) {
        crate::haptic::tick();
        self.player.shuffle = !self.player.shuffle;
        self.mark_settings_dirty();
        let Some(cur) = self.current().cloned() else { return };
        if self.player.shuffle {
            let rest: Vec<Track> = self.player.queue.iter().enumerate().filter(|(i, _)| Some(*i) != self.player.index).map(|(_, t)| t.clone()).collect();
            let mut q = vec![cur];
            q.extend(self.shuffled(rest));
            self.player.queue = q;
            self.player.index = Some(0);
        } else {
            let original = std::mem::take(&mut self.player.original);
            if let Some(i) = original.iter().position(|t| t.id == cur.id) {
                self.player.queue = original.clone();
                self.player.index = Some(i);
            }
            self.player.original = original;
        }
        self.invalidate_next();
    }

    pub fn cycle_repeat(&mut self) {
        crate::haptic::tick();
        self.player.repeat = self.player.repeat.next();
        self.mark_settings_dirty();
        self.mark_ynison_dirty();
        self.invalidate_next();
    }

    pub fn queue_next(&mut self, track: Track) {
        if self.player.queue.is_empty() {
            self.play_queue(vec![track], 0, Source::Manual);
            return;
        }
        glint_core::playback::queue::insert_next(&mut self.player.queue, &mut self.player.original, self.player.index, track);
        self.player.queue_cleared = false;
        self.mark_ynison_dirty();
        crate::haptic::medium();
        glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Tap);
        let text = self.tr(S::PlayNextToast);
        self.toast_in(crate::app::ToastGroup::Queue, text);
        self.invalidate_next();
    }

    pub fn move_in_queue_next(&mut self, idx: usize) {
        let Some(cur) = self.player.index else { return };
        if idx >= self.player.queue.len() || idx == cur {
            return;
        }
        if idx == cur + 1 {
            crate::haptic::tick();
            let text = self.tr(S::PlayNextToast);
            self.toast(text);
            return;
        }
        if !glint_core::playback::queue::move_to_next(&mut self.player.queue, &mut self.player.original, &mut self.player.index, idx) {
            return;
        }
        self.player.queue_cleared = false;
        self.mark_ynison_dirty();
        crate::haptic::medium();
        glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Tap);
        let text = self.tr(S::PlayNextToast);
        self.toast_in(crate::app::ToastGroup::Queue, text);
        self.invalidate_next();
    }

    pub fn queue_many(&mut self, tracks: Vec<Track>, next: bool) {
        if tracks.is_empty() {
            return;
        }
        if self.player.queue.is_empty() {
            self.play_queue_skip_disliked(tracks, 0, Source::Manual);
            return;
        }
        glint_core::playback::queue::insert_many(&mut self.player.queue, &mut self.player.original, self.player.index, tracks, next);
        self.player.queue_cleared = false;
        self.mark_ynison_dirty();
        crate::haptic::medium();
        glint_core::audio::ui_sfx::play(glint_core::audio::ui_sfx::Cue::Tap);
        let text = self.tr(if next { S::PlayNextToast } else { S::QueuedToast });
        self.toast_in(crate::app::ToastGroup::Queue, text);
        if next {
            self.invalidate_next();
        } else {
            self.prefetch_next();
        }
    }

    pub fn queue_last(&mut self, track: Track) {
        if self.player.queue.is_empty() {
            self.play_queue(vec![track], 0, Source::Manual);
            return;
        }
        glint_core::playback::queue::push_last(&mut self.player.queue, &mut self.player.original, self.player.index, track);
        self.player.queue_cleared = false;
        self.mark_ynison_dirty();
        crate::haptic::light();
        let text = self.tr(S::QueuedToast);
        self.toast_in(crate::app::ToastGroup::Queue, text);
        self.prefetch_next();
    }

    pub fn remove_from_queue(&mut self, i: usize) {
        let Some(gone) = glint_core::playback::queue::remove_at(&mut self.player.queue, &mut self.player.original, &mut self.player.index, i) else {
            return;
        };
        self.mark_ynison_dirty();
        self.invalidate_next();
        crate::haptic::heavy();
        let text = self.tr(S::RemovedFromQueue);
        self.toast_with_action_in(crate::app::ToastGroup::Queue, text, crate::app::ToastKind::Info, crate::app::ToastAction::UndoRemoveQueue { track: Box::new(gone), index: i });
    }

    pub fn restore_to_queue(&mut self, track: Track, index: usize) {
        glint_core::playback::queue::restore_at(&mut self.player.queue, &mut self.player.original, &mut self.player.index, track, index);
        self.player.queue_cleared = false;
        self.mark_ynison_dirty();
        self.invalidate_next();
        crate::haptic::success();
    }

    pub fn clear_up_next(&mut self) {
        if !glint_core::playback::queue::clear_up_next(&mut self.player.queue, &mut self.player.original, self.player.index) {
            return;
        }
        self.player.queue_cleared = true;
        self.mark_ynison_dirty();
        self.invalidate_next();
        crate::haptic::heavy();
        let text = self.tr(S::QueueCleared);
        self.toast_in(crate::app::ToastGroup::Queue, text);
    }

    pub fn stop_all(&mut self) {
        self.finish_listen();
        if let Some(e) = &self.player.engine {
            e.stop();
        }
        self.player.queue.clear();
        self.player.original.clear();
        self.player.index = None;
        self.player.playing = false;
        self.player.loading = false;
        self.player.wave_advance_pending = false;
        self.player.wave_gen += 1;
        self.player.wave_fetching = false;
        self.player.queue_cleared = false;
        self.player.pos_ms = 0;
        self.player.dur_ms = 0;
        self.player.next = None;
        self.player.next_audio = None;
        self.player.next_loading = None;
        self.player.current_audio = None;
        self.player.resume_ms = None;
        self.player.seek_hold = None;
        self.playback_dirty = true;
        self.player.token = self.player.token_seed + 1;
        self.player.token_seed += 1;
        self.lyrics = Default::default();
        self.lyrics_gen = self.lyrics_gen.wrapping_add(1);
        self.palette_key = None;
        self.palette_tpl = None;
    }

    pub fn apply_eq(&mut self) {
        if let Some(e) = &self.player.engine {
            e.set_eq(&self.player.eq);
        }
        self.mark_settings_dirty();
    }
}
