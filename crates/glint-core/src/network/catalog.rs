use crate::api::{Account, Album, Artist, ArtistPage, Lyrics, PlayReport, Playlist, RotorBatch, SearchKind, SearchResult, Shelf, Track, Visibility, WaveEvent};

use super::{Backend, Result, WaveBatch, no_session, parse_hex_rgb, station_of};
#[cfg(feature = "tooling")]
use crate::fixtures;

impl Backend {
    pub async fn account(&self) -> Result<Account> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.account()),
            Backend::Live(c) => c.account().await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn home(&self) -> Result<Vec<Shelf>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.home()),
            Backend::Live(c) => c.home().await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn mix_collection(&self, target: &str) -> Result<Vec<Shelf>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.home()),
            Backend::Live(c) => c.mix_collection(target).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn wheel(&self, seeds: &[String]) -> Result<Vec<crate::api::WheelItem>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => {
                let mut items = c.wheel();
                if !seeds.is_empty() && items.len() > 2 {
                    items.rotate_left(2);
                }
                Ok(items)
            }
            Backend::Live(c) => {
                if let Ok(items) = c.wheel_with_seeds(seeds).await
                    && !items.is_empty()
                {
                    return Ok(items);
                }
                let stations = c.stations_dashboard().await?;
                Ok(stations
                    .into_iter()
                    .filter(|st| !st.id.is_empty() && !st.name.is_empty())
                    .map(|st| crate::api::WheelItem {
                        name: st.name,
                        description: String::new(),
                        cover: st.icon,
                        round: st.id.starts_with("artist:"),
                        control_accent: st.id == "user:onyourwave",
                        color: st.color.as_deref().and_then(parse_hex_rgb),
                        seeds: vec![st.id],
                    })
                    .collect())
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn liked_tracks(&self, uid: i64, fkcensor: &crate::censor::FkCensor, fkcensor_on: bool) -> Result<Vec<Track>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.liked_tracks()),
            Backend::Live(c) => {
                let refs = c.liked_track_refs(uid).await?;
                let ids: Vec<String> = refs.iter().map(|r| r.id.clone()).collect();
                let mut tracks = c.tracks(&ids).await?;
                if fkcensor_on {
                    fkcensor.ensure_loaded(c).await;
                    fkcensor.patch_tracks(&mut tracks);
                }
                Ok(tracks)
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn liked_cover(&self, uid: i64) -> Result<Option<String>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(None),
            Backend::Live(c) => {
                let list = c.playlists_by_key(&[format!("{uid}:3")]).await?;
                Ok(list.into_iter().next().and_then(|p| {
                    let own = p.cover.as_ref().filter(|c| c.kind.as_deref() != Some("mosaic")).and_then(|c| c.uri.clone());
                    own.or(p.og_image).filter(|t| !t.trim().is_empty())
                }))
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlists(&self, uid: i64) -> Result<Vec<Playlist>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c
                .playlists
                .clone()
                .into_iter()
                .map(|mut p| {
                    p.tracks.clear();
                    p
                })
                .collect()),
            Backend::Live(c) => c.playlists(uid).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn presaves(&self, uid: i64) -> Result<Vec<Album>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(Vec::new()),
            Backend::Live(c) => c.presaves(uid).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn set_presave(&self, uid: i64, album_id: &str, add: bool) -> Result<()> {
        match self {
            Backend::Live(c) => c.set_presave(uid, album_id, add).await,
            _ => Ok(()),
        }
    }

    pub async fn liked_albums(&self, uid: i64) -> Result<Vec<Album>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c
                .albums
                .iter()
                .step_by(3)
                .cloned()
                .map(|mut a| {
                    a.volumes.clear();
                    a
                })
                .collect()),
            Backend::Live(c) => c.liked_albums(uid).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn liked_artists(&self, uid: i64) -> Result<Vec<Artist>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.artists.clone()),
            Backend::Live(c) => c.liked_artists(uid).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn top_artists(&self, count: u32) -> Result<Vec<crate::api::TopArtist>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.top_artists()),
            Backend::Live(c) => c.top_artists(count).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn liked_playlists(&self, uid: i64) -> Result<Vec<Playlist>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.liked_playlists()),
            Backend::Live(c) => c.liked_playlists(uid).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn disliked_tracks(&self, uid: i64) -> Result<Vec<Track>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.disliked_tracks()),
            Backend::Live(c) => {
                let refs = c.disliked_track_refs(uid).await?;
                if refs.is_empty() {
                    return Ok(Vec::new());
                }
                let ids: Vec<String> = refs.iter().map(|r| r.id.clone()).collect();
                c.tracks(&ids).await
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn undislike_track(&self, uid: i64, track: &Track) -> Result<()> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(()),
            Backend::Live(c) => c.undislike_tracks(uid, &[track.compound_id()]).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn disliked_artists(&self, uid: i64) -> Result<Vec<Artist>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.disliked_artists()),
            Backend::Live(c) => c.disliked_artists(uid).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn dislike_artist(&self, uid: i64, id: &str) -> Result<()> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(()),
            Backend::Live(c) => c.dislike_artist(uid, id).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn undislike_artist(&self, uid: i64, id: &str) -> Result<()> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(()),
            Backend::Live(c) => c.undislike_artist(uid, id).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn tracks(&self, ids: &[String]) -> Result<Vec<Track>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(Vec::new()),
            Backend::Live(c) => c.tracks(ids).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn ynison_playing(&self, device_id: &str) -> Result<Option<crate::api::YnisonState>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(None),
            Backend::Live(c) => c.ynison_playing(device_id).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn ynison_publish(&self, device_id: &str, now: crate::api::YnisonNow, timeout: std::time::Duration) -> Result<u64> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(0),
            Backend::Live(c) => c.ynison_publish(device_id, now, timeout).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_set_description(&self, uid: i64, kind: i64, text: &str) -> Result<()> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(()),
            Backend::Live(c) => c.playlist_set_description(uid, kind, text).await.map(drop),
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_upload_cover(&self, uid: i64, kind: i64, filename: &str, image: &[u8]) -> Result<Playlist> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => c.playlist(kind).ok_or(crate::api::Error::Api("playlist not found".into())),
            Backend::Live(c) => c.playlist_upload_cover(uid, kind, filename, image).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_clear_cover(&self, uid: i64, kind: i64) -> Result<Playlist> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => c.playlist(kind).ok_or(crate::api::Error::Api("playlist not found".into())),
            Backend::Live(c) => c.playlist_clear_cover(uid, kind).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_set_visibility(&self, uid: i64, kind: i64, private: bool) -> Result<()> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(()),
            Backend::Live(c) => {
                let vis = if private { Visibility::Private } else { Visibility::Public };
                c.playlist_set_visibility(uid, kind, vis).await.map(drop)
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn album(&self, id: &str, fkcensor: &crate::censor::FkCensor, fkcensor_on: bool) -> Result<Album> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => c.album(id).ok_or(crate::api::Error::Api("album not found".into())),
            Backend::Live(c) => {
                let res = c.album(id).await;
                if !fkcensor_on {
                    return res;
                }
                match res {
                    Ok(album) => Ok(fkcensor.merge_album(c, id, Some(album)).await.unwrap_or_default()),
                    Err(e) => match fkcensor.merge_album(c, id, None).await {
                        Some(album) => Ok(album),
                        None => Err(e),
                    },
                }
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist(&self, uid: i64, kind: i64, fkcensor: &crate::censor::FkCensor, fkcensor_on: bool) -> Result<Playlist> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => c.playlist(kind).ok_or(crate::api::Error::Api("playlist not found".into())),
            Backend::Live(c) => {
                let mut pl = c.playlist(uid, kind).await?;
                if fkcensor_on {
                    fkcensor.ensure_loaded(c).await;
                    for entry in &mut pl.tracks {
                        if let Some(track) = entry.track.as_mut() {
                            fkcensor.patch_tracks(std::slice::from_mut(track));
                        }
                    }
                }
                Ok(pl)
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn artist_tracks(&self, id: &str, fkcensor: &crate::censor::FkCensor, fkcensor_on: bool) -> Result<Vec<Track>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.artist_tracks(id)),
            Backend::Live(c) => {
                let mut tracks = c.artist_tracks(id, 500).await?;
                if fkcensor_on {
                    fkcensor.merge_artist_tracks(c, id, &mut tracks).await;
                }
                Ok(tracks)
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn avatar(&self) -> Option<String> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Some(crate::api::cover::url(&fixtures::avatar_template(), 200)),
            Backend::Live(c) => c.avatar().await.ok().flatten(),
            Backend::None => None,
        }
    }

    pub async fn artist(&self, id: &str, fkcensor: &crate::censor::FkCensor, fkcensor_on: bool) -> Result<ArtistPage> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => c.artist(id).ok_or(crate::api::Error::Api("artist not found".into())),
            Backend::Live(c) => {
                let mut page = c.artist(id).await?;
                if fkcensor_on {
                    fkcensor.merge_artist(c, id, &mut page).await;
                }
                Ok(page)
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn search(&self, text: &str, kind: SearchKind, fkcensor: &crate::censor::FkCensor, fkcensor_on: bool) -> Result<SearchResult> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.search(text)),
            Backend::Live(c) => {
                let mut res = c.search(text, kind, 0).await?;
                if fkcensor_on {
                    fkcensor.ensure_loaded(c).await;
                    fkcensor.merge_search(text, &mut res);
                }
                Ok(res)
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn set_item_like(&self, uid: i64, what: crate::api::Likeable, id: &str, like: bool) -> Result<()> {
        match self {
            Backend::Live(c) => c.set_item_like(uid, what, id, like).await,
            _ => Ok(()),
        }
    }

    pub async fn liked_items(&self, uid: i64) -> Result<Vec<String>> {
        let (albums, artists) = (self.liked_albums(uid).await?, self.liked_artists(uid).await?);
        let mut out: Vec<String> = albums.iter().map(|a| format!("album:{}", a.id)).chain(artists.iter().map(|a| format!("artist:{}", a.id))).collect();
        if let Backend::Live(c) = self {
            out.extend(c.liked_playlist_ids(uid).await.unwrap_or_default().into_iter().map(|id| format!("playlist:{id}")));
        }
        Ok(out)
    }

    #[expect(clippy::too_many_arguments, reason = "wave session parameters for new/next batch resolution")]
    #[cfg_attr(not(feature = "tooling"), allow(unused_variables))]
    pub async fn wave(
        &self,
        preset: &str,
        extra_seeds: &[String],
        knobs: Option<crate::api::WaveSettings>,
        session: Option<&str>,
        queue: &[String],
        after: Option<&str>,
        round: u64,
    ) -> Result<WaveBatch> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(WaveBatch { session: None, batch: RotorBatch { batch_id: Some(format!("fixture-{round}")), tracks: c.wave(preset, round) } }),
            Backend::Live(c) => {
                if let Some(sid) = session.filter(|s| !s.is_empty())
                    && !queue.is_empty()
                {
                    match c.rotor_session_tracks(sid, queue).await {
                        Ok(rs) if !rs.tracks.is_empty() => {
                            let next_sid = if rs.id.is_empty() { Some(sid.to_owned()) } else { Some(rs.id) };
                            crate::diagnostics::event("wave", &format!("session_tracks ok={}", rs.tracks.len()));
                            return Ok(WaveBatch { session: next_sid, batch: RotorBatch { batch_id: rs.batch_id, tracks: rs.tracks } });
                        }
                        Ok(_) => crate::diagnostics::event("wave", "session_tracks empty"),
                        Err(e) => crate::diagnostics::event("wave", &format!("session_tracks err: {e}")),
                    }
                }

                let seeds: Vec<String> = if let Some(k) = knobs {
                    if after.is_none() {
                        let _ = c.set_wave_settings(k).await;
                    }
                    k.seeds()
                } else if !extra_seeds.is_empty() {
                    extra_seeds.to_vec()
                } else {
                    let (station, st_seeds) = station_of(preset);
                    std::iter::once(station.to_owned()).chain(st_seeds.iter().map(|s| (*s).to_owned())).collect()
                };

                if let Ok(rs) = c.rotor_session_new(&seeds, queue).await
                    && !rs.tracks.is_empty()
                {
                    crate::diagnostics::event("wave", &format!("session_new ok={}", rs.tracks.len()));
                    return Ok(WaveBatch { session: (!rs.id.is_empty()).then_some(rs.id), batch: RotorBatch { batch_id: rs.batch_id, tracks: rs.tracks } });
                }

                if let Some(k) = knobs {
                    let tail: Vec<String> = k.seeds().into_iter().skip(1).collect();
                    let tail_ref: Vec<&str> = tail.iter().map(String::as_str).collect();
                    let batch = c.wave_tracks("user:onyourwave", &tail_ref, after).await?;
                    return Ok(WaveBatch { session: None, batch });
                }
                let (station, st_seeds) = station_of(preset);
                let batch = c.wave_tracks(station, st_seeds, after).await?;
                Ok(WaveBatch { session: None, batch })
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn wave_feedback(&self, preset: &str, session: Option<&str>, event: WaveEvent, track_id: &str, batch_id: Option<&str>, played_secs: f64) {
        if let Backend::Live(c) = self {
            if let Some(sid) = session.filter(|s| !s.is_empty()) {
                let _ = c.rotor_session_feedback(sid, batch_id, event, Some(track_id), Some(played_secs)).await;
                return;
            }
            let (station, _) = station_of(preset);
            let _ = c.wave_feedback(station, event, Some(track_id), batch_id, Some(played_secs)).await;
        }
    }

    pub async fn playlist_create(&self, uid: i64, title: &str) -> Result<Playlist> {
        match self {
            Backend::Live(c) => c.playlist_create(uid, title, Visibility::Private).await,
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(Playlist { uid, kind: 9000 + i64::from(title.len() as u32), title: title.into(), track_count: Some(0), ..Default::default() }),
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_rename(&self, uid: i64, kind: i64, title: &str) -> Result<()> {
        match self {
            Backend::Live(c) => c.playlist_rename(uid, kind, title).await.map(drop),
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(()),
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_delete(&self, uid: i64, kind: i64) -> Result<()> {
        match self {
            Backend::Live(c) => c.playlist_delete(uid, kind).await,
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(()),
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_add(&self, uid: i64, kind: i64, track: &Track) -> Result<bool> {
        match self {
            Backend::Live(c) => {
                let album = track.albums.first().map(|a| a.id.clone()).unwrap_or_default();
                for attempt in 0..2 {
                    let list = c.playlist(uid, kind).await?;
                    if list.tracks.iter().any(|item| item.matches(track)) {
                        return Ok(false);
                    }
                    match c.playlist_insert(uid, kind, list.revision, 0, &[(track.id.clone(), album.clone())]).await {
                        Ok(_) => return Ok(true),
                        Err(_) if attempt == 0 => continue,
                        Err(e) => return Err(e),
                    }
                }
                Ok(false)
            }
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(match c.playlist(kind) {
                Some(p) => !p.tracks.iter().any(|item| item.matches(track)),
                None => true,
            }),
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_move(&self, uid: i64, kind: i64, from: usize, to: usize, track: &Track) -> Result<()> {
        if from == to {
            return Ok(());
        }
        match self {
            Backend::Live(c) => {
                let list = c.playlist(uid, kind).await?;
                if from >= list.tracks.len() || to >= list.tracks.len() {
                    return Ok(());
                }
                let album = track.albums.first().map(|a| a.id.clone()).unwrap_or_default();
                c.playlist_move(uid, kind, list.revision, from, to, &(track.id.clone(), album)).await.map(drop)
            }
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(()),
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_upload_ugc(&self, uid: i64, kind: i64, filename: &str, audio: &[u8]) -> Result<String> {
        match self {
            Backend::Live(c) => c.playlist_upload_ugc(uid, kind, filename, audio).await,
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(String::new()),
            Backend::None => Err(no_session()),
        }
    }

    pub async fn playlist_remove(&self, uid: i64, kind: i64, track_id: &str) -> Result<()> {
        match self {
            Backend::Live(c) => {
                let list = c.playlist(uid, kind).await?;
                let Some(at) = list.tracks.iter().position(|t| t.matches_id(track_id)) else { return Ok(()) };
                c.playlist_remove(uid, kind, list.revision, at, at + 1).await.map(drop)
            }
            #[cfg(feature = "tooling")]
            Backend::Fixture(_) => Ok(()),
            Backend::None => Err(no_session()),
        }
    }

    pub async fn report_play(&self, uid: i64, report: PlayReport) {
        if let Backend::Live(c) = self {
            let _ = c.play_audio(uid, &report).await;
        }
    }

    pub async fn credits(&self, track: &Track) -> Result<Vec<crate::api::Credit>> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.credits(track)),
            Backend::Live(c) => c.track_credits(&track.id).await,
            Backend::None => Err(no_session()),
        }
    }

    pub async fn lyrics(&self, track: &Track, fkcensor: &crate::censor::FkCensor, fkcensor_on: bool) -> Result<Lyrics> {
        match self {
            #[cfg(feature = "tooling")]
            Backend::Fixture(c) => Ok(c.lyrics(track)),
            Backend::Live(c) => {
                if fkcensor_on {
                    let _ = tokio::time::timeout(std::time::Duration::from_millis(1200), fkcensor.ensure_loaded(c)).await;
                    if let Some(url) = fkcensor.lyrics_url(&track.id)
                        && let Ok(Ok(lrc)) = tokio::time::timeout(std::time::Duration::from_secs(3), c.fetch_fkcensor_lrc(&url)).await
                    {
                        let parsed = Lyrics::from_lrc(&lrc, crate::api::LyricsSource::Yandex);
                        if parsed.has_words() {
                            return Ok(parsed);
                        }
                    }
                }
                c.lyrics(track).await
            }
            Backend::None => Err(no_session()),
        }
    }

    pub async fn set_like(&self, uid: i64, track: &Track, like: bool) -> Result<()> {
        match self {
            Backend::Live(c) => {
                let id = track.compound_id();
                if like { c.like_tracks(uid, &[id]).await } else { c.unlike_tracks(uid, &[id]).await }
            }
            _ => Ok(()),
        }
    }

    pub async fn set_dislike(&self, uid: i64, track: &Track) -> Result<()> {
        match self {
            Backend::Live(c) => c.dislike_tracks(uid, &[track.compound_id()]).await,
            _ => Ok(()),
        }
    }
}
