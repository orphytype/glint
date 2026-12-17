//! Yandex Ynison playback sync over WebSocket.
//!
//! Official Yandex Music clients keep the active queue, current track, and playback position in
//! Ynison. Connecting as a shadow device lets Glint read what last played on another device and
//! publish what plays here without hijacking active remote-control sessions.

use std::net::{TcpStream, ToSocketAddrs};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use tungstenite::client::IntoClientRequest;
use tungstenite::http::HeaderValue;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

use crate::{Client, Error, Result};

const REDIRECT_URL: &str = "wss://ynison.music.yandex.ru/redirector.YnisonRedirectService/GetRedirectToYnison";
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(10);

type Socket = WebSocket<MaybeTlsStream<TcpStream>>;

/// Playback state fetched from Ynison.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct YnisonState {
    /// `RADIO`, `PLAYLIST`, `ALBUM`, `ARTIST`, or `VARIOUS`.
    pub entity_type: String,
    /// Station id (`user:onyourwave`, `artist:123`) or list id (`uid:kind`, album id, artist id).
    pub entity_id: String,
    pub track_ids: Vec<String>,
    pub index: usize,
    pub progress_ms: u64,
    /// Last update timestamp in Unix milliseconds reported by Ynison.
    pub timestamp_ms: u64,
    /// Device id that last updated the state.
    pub device_id: String,
}

impl YnisonState {
    pub fn track_id(&self) -> Option<&str> {
        self.track_ids.get(self.index).map(String::as_str)
    }
}

/// One track entry inside a queue published to Ynison.
#[derive(Clone, Debug)]
pub struct YnisonTrack {
    pub id: String,
    pub album_id: String,
    pub title: String,
}

/// Local playback state to publish to Ynison.
#[derive(Clone, Debug)]
pub struct YnisonNow {
    /// `RADIO`, `PLAYLIST`, `ALBUM`, `ARTIST`, or `VARIOUS`.
    pub entity_type: &'static str,
    pub entity_id: String,
    pub from: String,
    pub tracks: Vec<YnisonTrack>,
    pub index: usize,
    pub progress_ms: u64,
    pub duration_ms: u64,
    /// `NONE`, `ALL`, or `ONE`.
    pub repeat_mode: &'static str,
    /// Wave session id; empty for manual queues.
    pub session: String,
}

impl Client {
    /// Reads the latest cross-device playback state from Ynison as a shadow device.
    pub async fn ynison_playing(&self, device_id: &str) -> Result<Option<YnisonState>> {
        let Some(auth) = self.auth_string() else {
            return Err(Error::Unauthorized);
        };
        let device_id = device_id.to_owned();
        tokio::task::spawn_blocking(move || playing_sync(&auth, &device_id, DEFAULT_TIMEOUT))
            .await
            .map_err(|e| Error::Api(format!("ynison task failed: {e}")))?
    }

    /// Publishes Glint's current track, queue window, and position to Ynison so other devices
    /// (including official Yandex Music apps) pick up from the same spot.
    ///
    /// Returns the Unix millisecond timestamp written to the state version.
    pub async fn ynison_publish(&self, device_id: &str, now: YnisonNow, timeout: Duration) -> Result<u64> {
        let Some(auth) = self.auth_string() else {
            return Err(Error::Unauthorized);
        };
        let device_id = device_id.to_owned();
        tokio::task::spawn_blocking(move || publish_sync(&auth, &device_id, &now, timeout))
            .await
            .map_err(|e| Error::Api(format!("ynison task failed: {e}")))?
    }
}

fn playing_sync(auth: &str, device_id: &str, timeout: Duration) -> Result<Option<YnisonState>> {
    let (mut ws, state) = connect(auth, device_id, timeout)?;
    let _ = ws.close(None);
    Ok(parse_state(&state))
}

fn publish_sync(auth: &str, device_id: &str, now: &YnisonNow, timeout: Duration) -> Result<u64> {
    if now.tracks.is_empty() || now.index >= now.tracks.len() {
        return Ok(0);
    }
    let (mut ws, _) = connect(auth, device_id, timeout)?;
    let ts = unix_millis();
    let version = json!({ "device_id": device_id, "version": ts, "timestamp_ms": ts });
    let radio = now.entity_type == "RADIO";
    let list: Vec<Value> = now
        .tracks
        .iter()
        .map(|t| {
            let mut v = json!({
                "playable_id": t.id,
                "album_id_optional": t.album_id,
                "playable_type": "TRACK",
                "from": now.from,
                "title": t.title,
            });
            if radio {
                v["track_info"] = json!({ "track_source_key": 0 });
            }
            v
        })
        .collect();
    let mut queue = json!({
        "current_playable_index": now.index,
        "entity_id": now.entity_id,
        "entity_type": now.entity_type,
        "playable_list": list,
        "options": { "repeat_mode": now.repeat_mode },
        "entity_context": "BASED_ON_ENTITY_BY_DEFAULT",
        "version": version,
        "from_optional": now.from,
    });
    if radio && !now.session.is_empty() {
        let next: Vec<Value> = list.iter().skip(now.index + 1).cloned().collect();
        queue["adding_options_optional"] = json!({ "radio_options": { "session_id": now.session } });
        queue["queue"] = json!({
            "wave_queue": {
                "recommended_playable_list": next,
                "live_playable_index": now.index,
                "entity_options": {
                    "wave_entity_optional": { "session_id": now.session, "seeds": [] },
                    "track_sources": [{ "key": 0, "wave_source": { "source_type": "ONLINE_BY_DEFAULT" } }],
                },
            },
        });
    }
    let update = json!({
        "update_player_state": {
            "player_state": {
                "player_queue": queue,
                "status": {
                    "duration_ms": now.duration_ms,
                    "paused": true,
                    "playback_speed": 1,
                    "progress_ms": now.progress_ms,
                    "version": version,
                },
            },
        },
        "rid": format!("{device_id}-{ts}"),
        "player_action_timestamp_ms": ts,
        "activity_interception_type": "DO_NOT_INTERCEPT_BY_DEFAULT",
    });
    ws.send(Message::text(update.to_string())).map_err(|e| Error::Api(format!("ynison send: {e}")))?;
    let reply = read_json(&mut ws)?;
    let _ = ws.close(None);
    if let Some(err) = reply.get("error") {
        return Err(Error::Api(format!("ynison rejected state: {err}")));
    }
    Ok(ts)
}

fn connect(auth: &str, device_id: &str, timeout: Duration) -> Result<(Socket, Value)> {
    #[cfg(not(windows))]
    {
        if rustls::crypto::CryptoProvider::get_default().is_none() {
            #[allow(deprecated)]
            let _ = rustls::crypto::ring::default_provider().install_default();
        }
    }
    let info = json!({ "app_name": "Chrome", "type": 1 }).to_string();
    let mut protocol = json!({ "Ynison-Device-Id": device_id, "Ynison-Device-Info": info });

    let mut redirect = open_ws(REDIRECT_URL, auth, &protocol, timeout)?;
    let to = read_json(&mut redirect)?;
    let _ = redirect.close(None);

    let host = to
        .get("host")
        .and_then(Value::as_str)
        .ok_or_else(|| Error::Parse("ynison: missing redirect host".into()))?;
    if !is_trusted_ynison_host(host) {
        return Err(Error::Api("ynison: untrusted redirect host".into()));
    }
    protocol["Ynison-Redirect-Ticket"] = to.get("redirect_ticket").cloned().unwrap_or_default();
    protocol["Ynison-Session-Id"] = to.get("session_id").cloned().unwrap_or_default();

    let state_url = format!("wss://{host}/ynison_state.YnisonStateService/PutYnisonState");
    let mut ws = open_ws(&state_url, auth, &protocol, timeout)?;
    ws.send(Message::text(shadow_hello(device_id).to_string()))
        .map_err(|e| Error::Api(format!("ynison hello: {e}")))?;
    let state = read_json(&mut ws)?;
    Ok((ws, state))
}

fn is_trusted_ynison_host(host: &str) -> bool {
    if host.is_empty() || host.contains('/') || host.contains('@') || host.contains(char::is_whitespace) {
        return false;
    }
    let bare = host.split(':').next().unwrap_or("").to_ascii_lowercase();
    bare == "ynison.music.yandex.ru" || bare.ends_with(".yandex.ru") || bare.ends_with(".yandex.net")
}

fn open_ws(url: &str, auth: &str, protocol: &Value, timeout: Duration) -> Result<Socket> {
    let header = |v: String| HeaderValue::from_str(&v).map_err(|e| Error::Api(format!("ynison header: {e}")));
    let mut req = url.into_client_request().map_err(|e| Error::Api(format!("ynison request: {e}")))?;
    let h = req.headers_mut();
    h.insert("Sec-WebSocket-Protocol", header(format!("Bearer, v2, {protocol}"))?);
    h.insert("Origin", HeaderValue::from_static("https://music.yandex.ru"));
    let mut auth_val = header(auth.to_owned())?;
    auth_val.set_sensitive(true);
    h.insert("Authorization", auth_val);

    let uri = req.uri();
    let host = uri.host().ok_or_else(|| Error::Api("ynison: missing host".into()))?;
    let port = uri.port_u16().unwrap_or(443);
    let addr = (host, port)
        .to_socket_addrs()
        .map_err(|e| Error::Api(format!("ynison dns: {e}")))?
        .next()
        .ok_or_else(|| Error::Api("ynison: address not found".into()))?;
    let tcp = TcpStream::connect_timeout(&addr, timeout).map_err(|e| Error::Api(format!("ynison connect: {e}")))?;
    tcp.set_read_timeout(Some(timeout)).map_err(|e| Error::Api(format!("ynison timeout: {e}")))?;
    tcp.set_write_timeout(Some(timeout)).map_err(|e| Error::Api(format!("ynison timeout: {e}")))?;
    let (ws, _) = tungstenite::client_tls_with_config(req, tcp, None, None).map_err(|e| Error::Api(format!("ynison tls: {e}")))?;
    Ok(ws)
}

fn read_json(ws: &mut Socket) -> Result<Value> {
    loop {
        match ws.read().map_err(|e| Error::Api(format!("ynison read: {e}")))? {
            Message::Text(t) => return serde_json::from_str(&t).map_err(|e| Error::Parse(format!("ynison json: {e}"))),
            Message::Close(f) => return Err(Error::Api(format!("ynison closed: {f:?}"))),
            Message::Ping(payload) => {
                let _ = ws.send(Message::Pong(payload));
            }
            _ => {}
        }
    }
}

/// Shadow handshake with version 0 so the server keeps its current state and sends it back.
fn shadow_hello(device_id: &str) -> Value {
    let version = json!({ "device_id": device_id, "version": 0, "timestamp_ms": 0 });
    json!({
        "update_full_state": {
            "player_state": {
                "player_queue": {
                    "current_playable_index": -1,
                    "entity_id": "",
                    "entity_type": "VARIOUS",
                    "playable_list": [],
                    "options": { "repeat_mode": "NONE" },
                    "entity_context": "BASED_ON_ENTITY_BY_DEFAULT",
                    "version": version,
                    "from_optional": "",
                },
                "status": {
                    "duration_ms": 0,
                    "paused": true,
                    "playback_speed": 1,
                    "progress_ms": 0,
                    "version": version,
                },
            },
            "device": {
                "capabilities": { "can_be_player": false, "can_be_remote_controller": false, "volume_granularity": 0 },
                "info": { "device_id": device_id, "type": "WEB", "title": "Glint", "app_name": "Chrome" },
                "volume_info": { "volume": 0 },
                "is_shadow": true,
            },
            "is_currently_active": false,
        },
        "rid": device_id,
        "player_action_timestamp_ms": 0,
        "activity_interception_type": "DO_NOT_INTERCEPT_BY_DEFAULT",
    })
}

fn parse_state(state: &Value) -> Option<YnisonState> {
    let player = state.get("player_state")?;
    let queue = player.get("player_queue")?;
    let status = player.get("status")?;
    let str_at = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).unwrap_or_default().to_owned();
    let num = |v: &Value| v.as_u64().or_else(|| v.as_str().and_then(|s| s.parse().ok()));

    let entries = queue.get("playable_list")?.as_array()?;
    let selected = usize::try_from(queue.get("current_playable_index")?.as_i64()?).ok()?;
    let is_track = |p: &Value| p.get("playable_type").and_then(Value::as_str) == Some("TRACK");
    if !is_track(entries.get(selected)?) {
        return None;
    }
    let index = entries[..selected].iter().filter(|p| is_track(p)).count();
    let track_ids: Vec<String> = entries
        .iter()
        .filter(|p| is_track(p))
        .map(|p| str_at(p, "playable_id"))
        .collect();
    if track_ids.is_empty() || index >= track_ids.len() {
        return None;
    }

    let status_ts = status.get("version").and_then(|v| v.get("timestamp_ms")).and_then(num).unwrap_or(0);
    let queue_ts = queue.get("version").and_then(|v| v.get("timestamp_ms")).and_then(num).unwrap_or(0);
    let timestamp_ms = status_ts.max(queue_ts);

    let device_id = status
        .get("version")
        .and_then(|v| v.get("device_id"))
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
        .or_else(|| queue.get("version").and_then(|v| v.get("device_id")).and_then(Value::as_str))
        .unwrap_or_default()
        .to_owned();

    Some(YnisonState {
        entity_type: str_at(queue, "entity_type"),
        entity_id: str_at(queue, "entity_id"),
        track_ids,
        index,
        progress_ms: status.get("progress_ms").and_then(num).unwrap_or(0),
        timestamp_ms,
        device_id,
    })
}

fn unix_millis() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}
