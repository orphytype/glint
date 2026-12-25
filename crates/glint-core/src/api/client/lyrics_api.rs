use std::sync::PoisonError;
use std::time::{Duration, Instant};

use reqwest::header::{AUTHORIZATION, COOKIE, USER_AGENT};
use serde_json::Value;

use super::lyrics_parse::{
    LrclibItem, TrackNorm, accept_lyrics, best_lrclib_match, best_lrcred_hit, lyrics_from_item, parse_musixmatch_richsync, parse_spicy_payload, pick_spicy_track_id,
};
use super::parse::{https, seg, unix_millis};
use super::{APP_UA, Client, LRCRED_SEEN_MAX, MAX_TEXT_BYTES, read_limited};
use crate::api::lrc::{Lyrics, LyricsSource};
use crate::api::models::{Track, lossy_vec, strip_nulls};
use crate::api::{Result, cover, lrcred, sign};

const LRCLIB: &str = "https://lrclib.net/api";
const LRCRED: &str = lrcred::HOME;
const SPICY_API: &str = "https://api.spicylyrics.org";
const MXM_API: &str = "https://apic-desktop.musixmatch.com/ws/1.1";
const MXM_APP_ID: &str = "web-desktop-app-v1.0";
const MXM_COOKIE: &str = "x-mxm-token-guid=";
const FOREIGN_TIMEOUT: Duration = Duration::from_secs(3);
const BLOCK_COOLDOWN: Duration = Duration::from_secs(10 * 60);

impl Client {
    fn provider_blocked(&self, name: &'static str) -> bool {
        let now = Instant::now();
        let guard = self.inner.blocked_until.lock().unwrap_or_else(PoisonError::into_inner);
        guard.get(name).is_some_and(|&until| now < until)
    }

    fn mark_provider_blocked(&self, name: &'static str) {
        let mut guard = self.inner.blocked_until.lock().unwrap_or_else(PoisonError::into_inner);
        guard.insert(name, Instant::now() + BLOCK_COOLDOWN);
    }

    pub async fn lyrics(&self, track: &Track) -> Result<Lyrics> {
        let mut best_synced: Option<Lyrics> = None;
        let mut best_plain: Option<Lyrics> = None;
        let want_word = self.inner.lrcred_ua.read().unwrap_or_else(PoisonError::into_inner).is_some();

        let ym_lrc_fut = async { if self.has_token() && !track.id.is_empty() { self.yandex_lyrics(&track.id, "LRC").await.ok().flatten() } else { None } };

        let any_foreign_word = want_word && (!self.provider_blocked("lrcred") || !self.provider_blocked("spicy") || !self.provider_blocked("mxm"));

        if any_foreign_word {
            let word_fut = async {
                let (lrcred, spicy, mxm) = tokio::join!(self.lrcred_lyrics(track), self.spicy_lyrics(track), self.musixmatch_lyrics(track),);
                (lrcred, spicy, mxm)
            };
            tokio::pin!(ym_lrc_fut);
            tokio::pin!(word_fut);

            let (ym_res, ext_res) = tokio::select! {
                ym = &mut ym_lrc_fut => {
                    let grace = if ym.as_ref().is_some_and(|l| l.synced || l.instrumental) {
                        Duration::from_millis(1200)
                    } else {
                        Duration::from_millis(2500)
                    };
                    let ext = tokio::time::timeout(grace, &mut word_fut).await.ok();
                    (ym, ext)
                }
                ext = &mut word_fut => {
                    if ext.0.as_ref().is_some_and(|l| l.word_synced)
                        || ext.1.as_ref().is_some_and(|l| l.word_synced)
                        || ext.2.as_ref().is_some_and(|l| l.word_synced)
                    {
                        // Give Yandex a brief window to supply official writers metadata without stalling sync.
                        let ym = tokio::time::timeout(Duration::from_millis(350), &mut ym_lrc_fut).await.ok().flatten();
                        (ym, Some(ext))
                    } else {
                        let ym = ym_lrc_fut.await;
                        (ym, Some(ext))
                    }
                }
            };

            let ym_writers = ym_res.as_ref().map(|l| l.writers.clone()).unwrap_or_default();
            let merge_writers = |mut l: Lyrics| -> Lyrics {
                if l.writers.is_empty() && !ym_writers.is_empty() {
                    l.writers = ym_writers.clone();
                }
                l
            };

            if let Some((lrcred, spicy, mxm)) = ext_res {
                for found in [lrcred, spicy, mxm].into_iter().flatten() {
                    if let Some(done) = accept_lyrics(merge_writers(found), &mut best_synced, &mut best_plain) {
                        return Ok(done);
                    }
                }
            }
            if let Some(found) = ym_res
                && let Some(done) = accept_lyrics(found, &mut best_synced, &mut best_plain)
            {
                return Ok(done);
            }
        } else if let Some(found) = ym_lrc_fut.await
            && let Some(done) = accept_lyrics(found, &mut best_synced, &mut best_plain)
        {
            return Ok(done);
        }

        if let Some(synced) = best_synced {
            return Ok(synced);
        }

        let ym_text_fut = async { if self.has_token() && !track.id.is_empty() { self.yandex_lyrics(&track.id, "TEXT").await.ok().flatten() } else { None } };
        let lrclib_fut =
            async { if !self.provider_blocked("lrclib") { tokio::time::timeout(FOREIGN_TIMEOUT, self.lrclib(track)).await.ok().and_then(Result::ok).flatten() } else { None } };

        let (ym_text, lrc_res) = tokio::join!(ym_text_fut, lrclib_fut);
        let ym_text_writers = ym_text.as_ref().map(|l| l.writers.clone()).unwrap_or_default();
        if let Some(mut found) = lrc_res {
            if found.writers.is_empty() && !ym_text_writers.is_empty() {
                found.writers = ym_text_writers;
            }
            if let Some(done) = accept_lyrics(found, &mut best_synced, &mut best_plain) {
                return Ok(done);
            }
            if let Some(synced) = best_synced {
                return Ok(synced);
            }
        }
        if let Some(found) = ym_text {
            let _ = accept_lyrics(found, &mut best_synced, &mut best_plain);
        }

        Ok(best_synced.or(best_plain).unwrap_or_default())
    }

    async fn lrcred_lyrics(&self, track: &Track) -> Option<Lyrics> {
        if self.provider_blocked("lrcred") {
            return None;
        }
        let ua = self.inner.lrcred_ua.read().unwrap_or_else(PoisonError::into_inner).clone()?;
        if track.title.is_empty() || track.id.is_empty() {
            return None;
        }
        if let Some(seen) = self.inner.lrcred_seen.lock().unwrap_or_else(PoisonError::into_inner).get(track.id.as_str()) {
            return seen.clone();
        }
        let found = self.lrcred_lookup(track, &ua).await;
        match &found {
            Ok(found) => {
                let mut seen = self.inner.lrcred_seen.lock().unwrap_or_else(PoisonError::into_inner);
                if seen.len() >= LRCRED_SEEN_MAX {
                    seen.clear();
                }
                seen.insert(track.id.clone(), found.clone());
            }
            Err(_) => {
                self.mark_provider_blocked("lrcred");
            }
        }
        found.ok().flatten()
    }

    async fn lrcred_lookup(&self, track: &Track, ua: &str) -> Result<Option<Lyrics>> {
        let q = format!("{} {}", track.title, track.primary_artist()).trim().to_owned();
        let Some(body) = self.lrcred_get(ua, "/search.json", &[("q", q.as_str())]).await? else { return Ok(None) };
        let hits: Vec<lrcred::Hit> = serde_json::from_slice::<Value>(&body)
            .ok()
            .and_then(|mut v| {
                strip_nulls(&mut v);
                v.get_mut("hits").map(Value::take)
            })
            .map(lossy_vec)
            .unwrap_or_default();
        let Some(hit) = best_lrcred_hit(&hits, track) else { return Ok(None) };
        let Some(ttml) = self.lrcred_get(ua, &format!("/s/{}.ttml", hit.isrc), &[]).await? else { return Ok(None) };
        Ok(lrcred::parse_ttml(&String::from_utf8_lossy(&ttml)).map(|l| Lyrics { link: Some(lrcred::page_url(&hit.isrc)), ..l }))
    }

    async fn lrcred_get(&self, ua: &str, path: &str, query: &[(&str, &str)]) -> Result<Option<Vec<u8>>> {
        let resp = self.inner.http.get(format!("{LRCRED}{path}")).query(query).header(USER_AGENT, ua).timeout(FOREIGN_TIMEOUT).send().await?;
        if !resp.status().is_success() {
            return Ok(None);
        }
        Ok(Some(read_limited(resp, MAX_TEXT_BYTES, |_, _| {}).await?))
    }

    async fn spicy_lyrics(&self, track: &Track) -> Option<Lyrics> {
        if self.provider_blocked("spicy") {
            return None;
        }
        let title = track.title.trim();
        let artist = track.primary_artist().trim();
        if title.is_empty() {
            return None;
        }
        let target = TrackNorm::of(track);
        let key = self.inner.spicy_key.read().unwrap_or_else(PoisonError::into_inner).clone();

        let mut query = vec![("title", title)];
        if !artist.is_empty() {
            query.push(("artist", artist));
        }
        let search_val = self.spicy_get("/v1/tracks/search", &query, key.as_deref()).await?;
        let track_id = pick_spicy_track_id(&search_val, &target)?;

        if let Some(body) = self.spicy_get(&format!("/v1/lyrics/{track_id}"), &[], key.as_deref()).await
            && let Some(parsed) = parse_spicy_payload(&body)
        {
            return Some(parsed);
        }

        let batch = self.spicy_query_id(&track_id, key.as_deref()).await?;
        parse_spicy_payload(&batch)
    }

    async fn spicy_get(&self, path: &str, query: &[(&str, &str)], key: Option<&str>) -> Option<Value> {
        let mut rb = self.inner.http.get(format!("{SPICY_API}{path}")).query(query).header(USER_AGENT, APP_UA).timeout(FOREIGN_TIMEOUT);
        if let Some(k) = key {
            rb = rb.header(AUTHORIZATION, format!("Bearer {k}"));
        }
        let Ok(resp) = rb.send().await else {
            self.mark_provider_blocked("spicy");
            return None;
        };
        if !resp.status().is_success() {
            return None;
        }
        let body = read_limited(resp, MAX_TEXT_BYTES, |_, _| {}).await.ok()?;
        serde_json::from_slice::<Value>(&body).ok()
    }

    async fn spicy_query_id(&self, track_id: &str, key: Option<&str>) -> Option<Value> {
        let payload = serde_json::json!({
            "queries": [{ "operation": "lyrics", "variables": { "id": track_id } }],
            "client": { "version": env!("CARGO_PKG_VERSION") }
        });
        let mut rb = self.inner.http.post(format!("{SPICY_API}/query")).header(USER_AGENT, APP_UA).header("X-mode", "2").json(&payload).timeout(FOREIGN_TIMEOUT);
        if let Some(k) = key {
            rb = rb.header(AUTHORIZATION, format!("Bearer {k}"));
        }
        let Ok(resp) = rb.send().await else {
            self.mark_provider_blocked("spicy");
            return None;
        };
        if !resp.status().is_success() {
            return None;
        }
        let body = read_limited(resp, MAX_TEXT_BYTES, |_, _| {}).await.ok()?;
        let val = serde_json::from_slice::<Value>(&body).ok()?;
        val.pointer("/queries/0/result/responseData").cloned().or(Some(val))
    }

    async fn yandex_lyrics(&self, track_id: &str, format: &str) -> Result<Option<Lyrics>> {
        let ts = unix_millis() / 1000;
        let signature = sign::lyrics_sign(track_id, ts);
        let ts = ts.to_string();
        let v = self.get(&format!("/tracks/{}/lyrics", seg(track_id)?), &[("format", format), ("timeStamp", &ts), ("sign", &signature)]).await?;
        let Some(url) = v.get("downloadUrl").and_then(Value::as_str).map(https) else { return Ok(None) };
        if !cover::is_trusted_host(&url) {
            return Ok(None);
        }
        let raw = self.fetch_text(&url).await?;
        let mut parsed = Lyrics::from_lrc(&raw, LyricsSource::Yandex);
        if let Some(arr) = v.get("writers").and_then(Value::as_array) {
            parsed.writers = arr.iter().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned).collect();
        }
        parsed.provider = v.pointer("/major/prettyName").or_else(|| v.pointer("/major/name")).and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
        Ok((!parsed.is_empty()).then_some(parsed))
    }

    async fn musixmatch_token(&self) -> Option<String> {
        if self.provider_blocked("mxm") {
            return None;
        }
        {
            let guard = self.inner.mxm_token.lock().unwrap_or_else(PoisonError::into_inner);
            if let Some((tok, exp)) = guard.as_ref()
                && Instant::now() < *exp
            {
                return Some(tok.clone());
            }
        }
        let Ok(resp) = self
            .inner
            .http
            .get(format!("{MXM_API}/token.get"))
            .query(&[("app_id", MXM_APP_ID), ("format", "json")])
            .header(USER_AGENT, APP_UA)
            .header(COOKIE, MXM_COOKIE)
            .timeout(FOREIGN_TIMEOUT)
            .send()
            .await
        else {
            self.mark_provider_blocked("mxm");
            return None;
        };
        if !resp.status().is_success() {
            return None;
        }
        let bytes = read_limited(resp, MAX_TEXT_BYTES, |_, _| {}).await.ok()?;
        let val: Value = serde_json::from_slice(&bytes).ok()?;
        if val.pointer("/message/header/status_code").and_then(Value::as_i64) != Some(200) {
            return None;
        }
        let tok = val.pointer("/message/body/user_token").and_then(Value::as_str)?.trim().to_owned();
        if tok.is_empty() || tok.contains("UpgradeOnly") {
            return None;
        }
        *self.inner.mxm_token.lock().unwrap_or_else(PoisonError::into_inner) = Some((tok.clone(), Instant::now() + Duration::from_secs(12 * 60)));
        Some(tok)
    }

    async fn musixmatch_lyrics(&self, track: &Track) -> Option<Lyrics> {
        let title = track.title.trim();
        let artist = track.primary_artist().trim();
        if title.is_empty() {
            return None;
        }
        let token = self.musixmatch_token().await?;
        let secs = track.duration_ms.filter(|&ms| ms > 0).map(|ms| (ms / 1000).to_string());
        let album = track.album().map(|a| a.title.trim()).unwrap_or("");
        let mut query =
            vec![("format", "json"), ("namespace", "lyrics_richsynched"), ("subtitle_format", "lrc"), ("app_id", MXM_APP_ID), ("usertoken", token.as_str()), ("q_track", title)];
        if !artist.is_empty() {
            query.push(("q_artist", artist));
        }
        if !album.is_empty() {
            query.push(("q_album", album));
        }
        if let Some(s) = secs.as_deref() {
            query.push(("q_duration", s));
            query.push(("f_subtitle_length", s));
            query.push(("f_subtitle_length_max_deviation", "6"));
        }
        let Ok(resp) =
            self.inner.http.get(format!("{MXM_API}/macro.subtitles.get")).query(&query).header(USER_AGENT, APP_UA).header(COOKIE, MXM_COOKIE).timeout(FOREIGN_TIMEOUT).send().await
        else {
            self.mark_provider_blocked("mxm");
            return None;
        };
        if !resp.status().is_success() {
            return None;
        }
        let bytes = read_limited(resp, MAX_TEXT_BYTES, |_, _| {}).await.ok()?;
        let val: Value = serde_json::from_slice(&bytes).ok()?;
        let code = val.pointer("/message/header/status_code").and_then(Value::as_i64).unwrap_or(0);
        if code == 401 {
            *self.inner.mxm_token.lock().unwrap_or_else(PoisonError::into_inner) = None;
            return None;
        }
        if code != 200 {
            return None;
        }
        let calls = val.pointer("/message/body/macro_calls")?;
        let target = TrackNorm::of(track);
        if let Some(tr) = calls.pointer("/matcher.track.get/message/body/track") {
            let m_title = tr.get("track_name").and_then(Value::as_str).unwrap_or("");
            let m_artist = tr.get("artist_name").and_then(Value::as_str).unwrap_or("");
            let m_dur = tr.get("track_length").and_then(Value::as_f64).filter(|&d| d > 0.0);
            if !target.matches_title(m_title) || !target.matches_artist(m_artist) {
                return None;
            }
            if let (Some(theirs), Some(ours)) = (m_dur, target.duration_secs)
                && (theirs - ours).abs() > 6.5
            {
                return None;
            }
            if tr.get("instrumental").and_then(Value::as_i64) == Some(1) {
                return Some(Lyrics { source: LyricsSource::Musixmatch, ..Lyrics::instrumental() });
            }
        }
        if let Some(rich_str) = calls.pointer("/track.richsync.get/message/body/richsync/richsync_body").and_then(Value::as_str)
            && let Some(parsed) = parse_musixmatch_richsync(rich_str)
        {
            return Some(parsed);
        }
        if let Some(lrc_str) = calls.pointer("/track.subtitles.get/message/body/subtitle_list/0/subtitle/subtitle_body").and_then(Value::as_str) {
            let parsed = Lyrics::from_lrc(lrc_str, LyricsSource::Musixmatch);
            if parsed.synced && !parsed.is_empty() {
                return Some(parsed);
            }
        }
        if let Some(plain_str) = calls.pointer("/track.lyrics.get/message/body/lyrics/lyrics_body").and_then(Value::as_str) {
            let cleaned: String = plain_str.lines().take_while(|l| !l.contains("******* This Lyrics is NOT for Commercial use")).collect::<Vec<_>>().join("\n");
            let parsed = Lyrics::from_lrc(&cleaned, LyricsSource::Musixmatch);
            if !parsed.is_empty() {
                return Some(parsed);
            }
        }
        None
    }

    async fn lrclib(&self, track: &Track) -> Result<Option<Lyrics>> {
        let title = track.title.as_str();
        let artist = track.primary_artist();
        if title.is_empty() {
            return Ok(None);
        }
        let secs = track.duration_ms.map(|ms| (ms / 1000).to_string());
        let album = track.album().map(|a| a.title.as_str()).unwrap_or("");
        let target = TrackNorm::of(track);

        let mut query: Vec<(&str, &str)> = vec![("track_name", title)];
        if !artist.is_empty() {
            query.push(("artist_name", artist));
        }
        if !album.is_empty() {
            query.push(("album_name", album));
        }
        if let Some(s) = secs.as_deref() {
            query.push(("duration", s));
        }
        if let Some(item) = self.lrclib_get("/get", &query).await?.and_then(|v| serde_json::from_value::<LrclibItem>(v).ok())
            && target.matches_lrclib(&item)
            && let Some(found) = lyrics_from_item(&item)
        {
            return Ok(Some(found));
        }

        let mut query = vec![("track_name", title)];
        if !artist.is_empty() {
            query.push(("artist_name", artist));
        }
        let items = self.lrclib_get("/search", &query).await?.map(lossy_vec::<LrclibItem>).unwrap_or_default();
        Ok(best_lrclib_match(&items, &target))
    }

    async fn lrclib_get(&self, path: &str, query: &[(&str, &str)]) -> Result<Option<Value>> {
        let resp = match self.inner.http.get(format!("{LRCLIB}{path}")).query(query).header(USER_AGENT, APP_UA).timeout(FOREIGN_TIMEOUT).send().await {
            Ok(r) => r,
            Err(e) => {
                self.mark_provider_blocked("lrclib");
                return Err(e.into());
            }
        };
        if !resp.status().is_success() {
            return Ok(None);
        }
        let body = read_limited(resp, MAX_TEXT_BYTES, |_, _| {}).await?;
        Ok(serde_json::from_slice::<Value>(&body).ok().map(|mut v| {
            strip_nulls(&mut v);
            v
        }))
    }
}
