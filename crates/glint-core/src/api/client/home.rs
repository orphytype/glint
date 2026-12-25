use reqwest::Method;
use serde::Deserialize;
use serde_json::{Value, json};
use tokio::task::JoinSet;

use super::parse::{as_i64, as_id, iso8601, seg, unix_millis};
use super::{Client, WaveEvent};
use crate::api::models::{Album, Artist, ImageRef, MixCard, Playlist, RotorBatch, Shelf, ShelfItem, ShelfKind, Track};
use crate::api::{Error, Result};

const MAX_SKELETON_BLOCKS: usize = 20;
const MAX_MIX_BLOCKS: usize = 12;
const BLOCK_CONCURRENCY: usize = 6;

impl Client {
    pub async fn home(&self) -> Result<Vec<Shelf>> {
        let (personal, editorial_sk, releases, chart) = tokio::join!(self.personal_playlists(), self.editorial_shelves(), self.new_releases(), self.chart());
        let mut shelves = Vec::new();
        let mut first_err: Option<Error> = None;
        let mut add = |kind: ShelfKind, result: Result<Vec<ShelfItem>>| match result {
            Ok(items) if !items.is_empty() => shelves.push(Shelf { kind, items, ..Shelf::default() }),
            Ok(_) => {}
            Err(e) => {
                first_err.get_or_insert(e);
            }
        };
        add(ShelfKind::Personal, personal.map(|v| v.into_iter().map(ShelfItem::Playlist).collect()));
        add(ShelfKind::NewReleases, releases.map(|v| v.into_iter().map(ShelfItem::Album).collect()));
        add(ShelfKind::Chart, chart.map(|v| v.into_iter().map(ShelfItem::Track).collect()));
        match editorial_sk {
            Ok(extra) if !extra.is_empty() => shelves.extend(extra),
            _ => add(ShelfKind::Editorial, self.editorial_playlists().await.map(|v| v.into_iter().map(ShelfItem::Playlist).collect())),
        }
        match first_err {
            Some(e) if shelves.is_empty() => Err(e),
            _ => Ok(shelves),
        }
    }

    pub async fn editorial_shelves(&self) -> Result<Vec<Shelf>> {
        let sk = self.call_flex(self.desktop_api(Method::GET, "/landing/skeleton/main")).await?;
        let specs = extract_skeleton_blocks(&sk, Some("popular"), MAX_SKELETON_BLOCKS);
        if specs.is_empty() {
            return Ok(Vec::new());
        }
        Ok(self.fetch_skeleton_blocks(specs).await)
    }

    pub async fn mix_collection(&self, target: &str) -> Result<Vec<Shelf>> {
        let target = target.trim();
        if let Some(tag) = target.strip_prefix("tag:") {
            let v = self.get(&format!("/tags/{}/playlist-ids", seg(tag)?), &[]).await?;
            let title = v.pointer("/tag/name").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
            let keys: Vec<String> = v
                .get("ids")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                .take(36)
                .filter_map(|id| {
                    let uid = as_i64(id.get("uid"));
                    let kind = as_i64(id.get("kind"));
                    (uid > 0 && kind > 0).then(|| format!("{uid}:{kind}"))
                })
                .collect();
            if keys.is_empty() {
                return Ok(Vec::new());
            }
            let playlists = self.playlists_by_key(&keys).await?;
            let items: Vec<ShelfItem> = playlists.into_iter().filter(|p| !p.title.is_empty()).map(ShelfItem::Playlist).collect();
            if items.is_empty() {
                return Ok(Vec::new());
            }
            return Ok(vec![Shelf { kind: ShelfKind::Catalog, title, items, ..Shelf::default() }]);
        }
        if let Some(sk_id) = target.strip_prefix("skeleton:") {
            let sk = self.call_flex(self.desktop_api(Method::GET, &format!("/landing/skeleton/{}", seg(sk_id)?))).await?;
            let specs = extract_skeleton_blocks(&sk, None, MAX_MIX_BLOCKS);
            if specs.is_empty() {
                return Ok(Vec::new());
            }
            return Ok(self.fetch_skeleton_blocks(specs).await);
        }
        Ok(Vec::new())
    }

    async fn fetch_skeleton_blocks(&self, specs: Vec<BlockSpec>) -> Vec<Shelf> {
        let mut results: Vec<Option<Shelf>> = vec![None; specs.len()];
        let mut iter = specs.into_iter().enumerate();
        let mut set: JoinSet<(usize, Option<Shelf>)> = JoinSet::new();

        let spawn_one = |set: &mut JoinSet<(usize, Option<Shelf>)>, client: Client, idx: usize, spec: BlockSpec| {
            set.spawn(async move {
                let shelf = match client.call_flex(client.desktop_api(Method::GET, &spec.uri)).await {
                    Ok(v) => parse_skeleton_block(&spec, &v),
                    Err(_) => None,
                };
                (idx, shelf)
            });
        };

        for _ in 0..BLOCK_CONCURRENCY {
            if let Some((idx, spec)) = iter.next() {
                spawn_one(&mut set, self.clone(), idx, spec);
            }
        }
        while let Some(res) = set.join_next().await {
            if let Ok((idx, shelf)) = res {
                results[idx] = shelf;
            }
            if let Some((idx, spec)) = iter.next() {
                spawn_one(&mut set, self.clone(), idx, spec);
            }
        }
        results.into_iter().flatten().collect()
    }

    async fn personal_playlists(&self) -> Result<Vec<Playlist>> {
        match self.get("/feed", &[]).await {
            Ok(v) => {
                let found = generated_playlists(&v);
                if !found.is_empty() {
                    return Ok(found);
                }
            }
            Err(Error::Unauthorized) => return Err(Error::Unauthorized),
            Err(_) => {}
        }
        let v = self.get("/landing3", &[("blocks", "personal-playlists")]).await?;
        Ok(landing_playlists(&v))
    }

    async fn editorial_playlists(&self) -> Result<Vec<Playlist>> {
        let v = self.get("/landing3", &[("blocks", "new-playlists")]).await?;
        Ok(landing_playlists(&v))
    }

    async fn new_releases(&self) -> Result<Vec<Album>> {
        if let Ok(v) = self.get("/landing3/new-releases", &[]).await {
            let ids: Vec<String> = v.get("newReleases").and_then(Value::as_array).into_iter().flatten().take(40).map(as_id).filter(|s| !s.is_empty()).collect();
            if !ids.is_empty()
                && let Ok(albums) = self.albums(&ids).await
                && !albums.is_empty()
            {
                return Ok(albums);
            }
        }
        let v = self.get("/landing3", &[("blocks", "new-releases")]).await?;
        Ok(landing_albums(&v))
    }

    async fn chart(&self) -> Result<Vec<Track>> {
        let v = self.get("/landing3", &[("blocks", "chart")]).await?;
        Ok(chart_tracks(&v))
    }

    pub async fn wave_tracks(&self, station: &str, seeds: &[&str], queue: Option<&str>) -> Result<RotorBatch> {
        let mut query: Vec<(&str, &str)> = seeds.iter().map(|s| ("seeds", *s)).collect();
        if let Some(q) = queue.filter(|q| !q.is_empty()) {
            query.push(("queue", q));
        }
        let rb = self.with_ai_rate(self.api(Method::GET, &format!("/rotor/station/{}/tracks", seg(station)?)));
        let v = self.call(if query.is_empty() { rb } else { rb.query(&query) }).await?;
        Ok(parse_rotor(v))
    }

    pub async fn wave_feedback(&self, station: &str, event: WaveEvent, track_id: Option<&str>, batch_id: Option<&str>, played_secs: Option<f64>) -> Result<()> {
        let mut map = serde_json::Map::new();
        map.insert("type".into(), json!(event.as_str()));
        map.insert("timestamp".into(), json!(iso8601(unix_millis())));
        if let Some(t) = track_id {
            map.insert("trackId".into(), json!(t));
        }
        if let Some(b) = batch_id {
            map.insert("batchId".into(), json!(b));
        }
        if let Some(s) = played_secs {
            map.insert("totalPlayedSeconds".into(), json!(s));
        }
        self.call(self.api(Method::POST, &format!("/rotor/station/{}/feedback", seg(station)?)).json(&Value::Object(map))).await.map(drop)
    }
}

fn landing_entities(result: &Value) -> impl Iterator<Item = &Value> {
    result
        .get("blocks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|block| block.get("entities").and_then(Value::as_array))
        .flatten()
        .filter_map(|entity| entity.get("data"))
        .map(|data| data.get("data").filter(|inner| inner.is_object()).unwrap_or(data))
}

fn landing_playlists(result: &Value) -> Vec<Playlist> {
    landing_entities(result).filter_map(|d| Playlist::deserialize(d).ok()).filter(|p| !p.title.is_empty()).collect()
}

fn landing_albums(result: &Value) -> Vec<Album> {
    landing_entities(result).filter_map(|d| Album::deserialize(d).ok()).filter(|a| !a.id.is_empty()).collect()
}

fn chart_tracks(result: &Value) -> Vec<Track> {
    result
        .get("blocks")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|block| block.get("entities").and_then(Value::as_array))
        .flatten()
        .filter_map(|entity| entity.pointer("/data/track"))
        .filter_map(|t| Track::deserialize(t).ok())
        .filter(|t| !t.id.is_empty())
        .collect()
}

fn generated_playlists(result: &Value) -> Vec<Playlist> {
    result
        .get("generatedPlaylists")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|g| g.get("data"))
        .filter_map(|d| Playlist::deserialize(d).ok())
        .filter(|p| !p.title.is_empty())
        .collect()
}

fn parse_rotor(mut result: Value) -> RotorBatch {
    let batch_id = result.get("batchId").and_then(Value::as_str).map(str::to_owned);
    let sequence = result.get_mut("sequence").map(Value::take).unwrap_or(Value::Null);
    let tracks = match sequence {
        Value::Array(items) => items
            .into_iter()
            .filter_map(|mut item| item.get_mut("track").map(Value::take))
            .filter_map(|t| serde_json::from_value::<Track>(t).ok())
            .filter(|t| !t.id.is_empty())
            .collect(),
        _ => Vec::new(),
    };
    RotorBatch { batch_id, tracks }
}

struct BlockSpec {
    kind: String,
    title: String,
    subtitle: Option<String>,
    uri: String,
}

fn safe_api_uri(uri: &str) -> Option<String> {
    let u = uri.trim();
    if u.starts_with('/') && !u.starts_with("//") && !u.contains("://") && !u.contains("..") { Some(u.to_owned()) } else { None }
}

fn is_supported_block(ty: &str) -> bool {
    matches!(ty, "MIXES_MUSIC" | "OPEN_PLAYLIST" | "EDITORIAL_NEW_RELEASES" | "EDITORIAL_COMPILATION" | "NEW_PLAYLISTS" | "EDITORIAL_ARTISTS" | "META_TAG_PLAYLISTS")
}

fn extract_skeleton_blocks(sk: &Value, tab_id: Option<&str>, limit: usize) -> Vec<BlockSpec> {
    fn collect<'a>(arr: &'a Value, out: &mut Vec<&'a Value>) {
        if let Some(list) = arr.as_array() {
            out.extend(list.iter());
        }
    }
    let mut raw_blocks: Vec<&Value> = Vec::new();
    if let Some(top) = sk.get("blocks").and_then(Value::as_array) {
        for b in top {
            if b.get("type").and_then(Value::as_str) == Some("TABS")
                && let Some(tabs) = b.pointer("/data/tabs").and_then(Value::as_array)
            {
                let picked = tab_id.and_then(|wanted| tabs.iter().find(|t| t.get("id").and_then(Value::as_str) == Some(wanted)));
                if let Some(tab) = picked {
                    if let Some(bs) = tab.get("blocks") {
                        collect(bs, &mut raw_blocks);
                    }
                } else {
                    for tab in tabs {
                        if let Some(bs) = tab.get("blocks") {
                            collect(bs, &mut raw_blocks);
                        }
                    }
                }
            } else {
                raw_blocks.push(b);
            }
        }
    }
    let mut out = Vec::new();
    let mut seen_uri = std::collections::HashSet::new();
    for b in raw_blocks {
        if out.len() >= limit {
            break;
        }
        let Some(ty) = b.get("type").and_then(Value::as_str) else { continue };
        if !is_supported_block(ty) {
            continue;
        }
        let Some(uri) = b.pointer("/data/source/uri").and_then(Value::as_str).and_then(safe_api_uri) else { continue };
        if !seen_uri.insert(uri.clone()) {
            continue;
        }
        let title = b.pointer("/data/title").and_then(Value::as_str).map(str::trim).unwrap_or("").to_owned();
        let subtitle = b.pointer("/data/description").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
        out.push(BlockSpec { kind: ty.to_owned(), title, subtitle, uri });
    }
    out
}

fn parse_mix_target(data: &Value) -> Option<String> {
    let weblink = data.pointer("/action/weblink").and_then(Value::as_str).unwrap_or("");
    if let Some(tag) = weblink.strip_prefix("/tag/").filter(|s| !s.is_empty() && !s.contains('/')) {
        return Some(format!("tag:{tag}"));
    }
    if let Some(sk) = weblink.strip_prefix("/landing/").filter(|s| !s.is_empty() && !s.contains('/')) {
        return Some(format!("skeleton:{sk}"));
    }
    let deeplink = data.pointer("/action/deeplink").and_then(Value::as_str).unwrap_or("");
    if let Some(tag) = deeplink.strip_prefix("yandexmusic://tag/").filter(|s| !s.is_empty() && !s.contains('/')) {
        return Some(format!("tag:{tag}"));
    }
    if let Some(sk) = deeplink.strip_prefix("yandexmusic://landing/").filter(|s| !s.is_empty() && !s.contains('/')) {
        return Some(format!("skeleton:{sk}"));
    }
    None
}

fn parse_playlist_item(data: &Value) -> Option<Playlist> {
    let raw = data.get("playlist").unwrap_or(data);
    let mut pl = Playlist::deserialize(raw).ok()?;
    if pl.title.trim().is_empty() || pl.uid == 0 || pl.kind == 0 {
        return None;
    }
    if pl.cover.is_none()
        && let Some(uri) = raw.pointer("/cover/uri").and_then(Value::as_str).filter(|u| !u.is_empty())
    {
        pl.cover = Some(ImageRef { uri: Some(uri.to_owned()), ..ImageRef::default() });
    }
    if pl.track_count.is_none() {
        pl.track_count = data.get("trackCount").and_then(Value::as_u64).map(|n| n as u32);
    }
    Some(pl)
}

fn parse_album_item(data: &Value) -> Option<Album> {
    let raw = data.get("album").unwrap_or(data);
    let mut al = Album::deserialize(raw).ok()?;
    if al.id.is_empty() || al.title.trim().is_empty() {
        return None;
    }
    if al.cover_uri.is_none() && al.og_image.is_none() {
        let uri = raw.pointer("/cover/uri").or_else(|| data.pointer("/cover/uri")).and_then(Value::as_str).filter(|u| !u.is_empty());
        if let Some(u) = uri {
            al.cover_uri = Some(u.to_owned());
        }
    }
    if al.artists.is_empty()
        && let Some(arr) = data.get("artists").and_then(Value::as_array)
    {
        al.artists = arr.iter().filter_map(|a| Artist::deserialize(a).ok()).collect();
    }
    Some(al)
}

fn parse_artist_item(data: &Value) -> Option<Artist> {
    let raw = data.get("artist").unwrap_or(data);
    let mut ar = Artist::deserialize(raw).ok()?;
    if ar.id.is_empty() || ar.name.trim().is_empty() {
        return None;
    }
    if ar.cover.is_none()
        && ar.og_image.is_none()
        && let Some(uri) = raw.pointer("/cover/uri").and_then(Value::as_str).filter(|u| !u.is_empty())
    {
        ar.og_image = Some(uri.to_owned());
    }
    Some(ar)
}

fn parse_skeleton_block(spec: &BlockSpec, v: &Value) -> Option<Shelf> {
    let mut items: Vec<ShelfItem> = Vec::new();
    let mut playlist_link: Option<(i64, i64)> = None;
    let mut title = (!spec.title.is_empty()).then(|| spec.title.clone());
    let kind = if spec.kind == "MIXES_MUSIC" { ShelfKind::Mixes } else { ShelfKind::Catalog };

    match spec.kind.as_str() {
        "MIXES_MUSIC" => {
            for item in v.get("items").and_then(Value::as_array).into_iter().flatten() {
                let Some(d) = item.get("data") else { continue };
                let Some(target) = parse_mix_target(d) else { continue };
                let id = d.get("id").map(as_id).unwrap_or_default();
                let name = d.get("title").and_then(Value::as_str).map(str::trim).unwrap_or("").to_owned();
                if name.is_empty() {
                    continue;
                }
                let first_cover = d.get("covers").and_then(Value::as_array).and_then(|c| c.first());
                let cover = first_cover.and_then(|c| c.get("uri")).and_then(Value::as_str).filter(|u| !u.is_empty()).map(str::to_owned);
                let color = first_cover.and_then(|c| c.get("color")).and_then(Value::as_str).filter(|c| !c.is_empty()).map(str::to_owned);
                items.push(ShelfItem::Mix(MixCard { id, title: name, cover, color, target }));
            }
        }
        "OPEN_PLAYLIST" => {
            if let Some(pl) = v.get("playlist") {
                let uid = as_i64(pl.get("uid"));
                let kind_id = as_i64(pl.get("kind"));
                if uid > 0 && kind_id > 0 {
                    playlist_link = Some((uid, kind_id));
                }
                if title.is_none() {
                    title = pl.get("title").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned);
                }
            }
            for tr in v.get("tracks").and_then(Value::as_array).into_iter().flatten().take(12) {
                if let Ok(t) = Track::deserialize(tr)
                    && !t.id.is_empty()
                {
                    items.push(ShelfItem::Track(t));
                }
            }
        }
        "EDITORIAL_NEW_RELEASES" => {
            for entry in v.get("newReleases").and_then(Value::as_array).into_iter().flatten() {
                if let Some(al) = parse_album_item(entry) {
                    items.push(ShelfItem::Album(al));
                }
            }
        }
        "EDITORIAL_ARTISTS" => {
            for entry in v.get("items").and_then(Value::as_array).into_iter().flatten() {
                let d = entry.get("data").unwrap_or(entry);
                if let Some(ar) = parse_artist_item(d) {
                    items.push(ShelfItem::Artist(ar));
                }
            }
        }
        _ => {
            for entry in v.get("items").and_then(Value::as_array).into_iter().flatten() {
                let ty = entry.get("type").and_then(Value::as_str).unwrap_or("");
                let d = entry.get("data").unwrap_or(entry);
                if ty.contains("album") || (d.get("album").is_some() && d.get("playlist").is_none()) {
                    if let Some(al) = parse_album_item(d) {
                        items.push(ShelfItem::Album(al));
                    }
                } else if ty.contains("artist") || (d.get("artist").is_some() && d.get("playlist").is_none()) {
                    if let Some(ar) = parse_artist_item(d) {
                        items.push(ShelfItem::Artist(ar));
                    }
                } else if let Some(pl) = parse_playlist_item(d) {
                    items.push(ShelfItem::Playlist(pl));
                }
            }
        }
    }

    if items.is_empty() {
        return None;
    }
    Some(Shelf { kind, title, subtitle: spec.subtitle.clone(), playlist_link, items })
}
