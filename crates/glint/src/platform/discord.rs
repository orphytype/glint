use std::io::{Read, Write};
use std::sync::mpsc::{self, Sender};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use glint_core::api::Track;
use serde_json::{Value, json};

const DEFAULT_CLIENT_ID: &str = "1584306303260565506";
const RECONNECT_BACKOFF: Duration = Duration::from_secs(15);
const COALESCE_DELAY: Duration = Duration::from_millis(600);
const MIN_SEND_INTERVAL: Duration = Duration::from_secs(4);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Presence {
    pub track_id: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub cover_url: Option<String>,
    pub track_url: Option<String>,
    pub playing: bool,
    pub pos_ms: u64,
    pub dur_ms: u64,
}

impl Presence {
    pub fn from_track(t: &Track, playing: bool, pos_ms: u64, dur_ms: u64) -> Self {
        let title = t.full_title();
        let artist = t.artists_line();
        let track_title_low = t.title.trim().to_lowercase();
        let album = t
            .albums
            .first()
            .filter(|a| {
                let is_single =
                    a.kind.as_deref() == Some("single") || a.track_count == Some(1) || (!track_title_low.is_empty() && a.title.trim().to_lowercase() == track_title_low);
                !is_single
            })
            .map(|a| a.title.clone())
            .unwrap_or_default();
        let cover_url = t.cover_url(400);
        let track_url = (!t.id.is_empty() && !t.id.starts_with("local:")).then(|| match t.albums.first() {
            Some(a) if !a.id.is_empty() => format!("https://music.yandex.ru/album/{}/track/{}", a.id, t.id),
            _ => format!("https://music.yandex.ru/track/{}", t.id),
        });
        Self { track_id: t.id.clone(), title, artist, album, cover_url, track_url, playing, pos_ms, dur_ms }
    }
}

enum Msg {
    Update(Option<Presence>),
    Shutdown,
}

pub struct DiscordRpc {
    tx: Sender<Msg>,
    thread: Option<JoinHandle<()>>,
    last: Option<Presence>,
    last_start_epoch_ms: Option<u64>,
}

impl DiscordRpc {
    pub fn start() -> Self {
        let (tx, rx) = mpsc::channel();
        let thread = thread::Builder::new().name("glint-discord-rpc".into()).spawn(move || worker(rx)).ok();
        Self { tx, thread, last: None, last_start_epoch_ms: None }
    }

    pub fn update(&mut self, next: Option<Presence>) {
        let now_ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let next_start = next.as_ref().filter(|p| p.playing).map(|p| now_ms.saturating_sub(p.pos_ms));
        let changed = match (&self.last, &next) {
            (None, None) => false,
            (Some(a), Some(b)) => {
                let seeked = match (self.last_start_epoch_ms, next_start) {
                    (Some(s0), Some(s1)) => s0.abs_diff(s1) >= 2_500,
                    (None, Some(_)) | (Some(_), None) => true,
                    (None, None) => false,
                };
                a.track_id != b.track_id || a.title != b.title || a.artist != b.artist || a.playing != b.playing || a.dur_ms != b.dur_ms || seeked
            }
            _ => true,
        };
        if !changed {
            return;
        }
        self.last = next.clone();
        self.last_start_epoch_ms = next_start;
        let _ = self.tx.send(Msg::Update(next));
    }
}

impl Drop for DiscordRpc {
    fn drop(&mut self) {
        let _ = self.tx.send(Msg::Shutdown);
        if let Some(h) = self.thread.take() {
            let _ = h.join();
        }
    }
}

fn client_id() -> String {
    std::env::var("GLINT_DISCORD_APP_ID").ok().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| DEFAULT_CLIENT_ID.to_owned())
}

fn clamp_discord(s: &str, fallback: &str) -> String {
    let trimmed = s.trim();
    let src = if trimmed.chars().count() < 2 { fallback } else { trimmed };
    let mut out = String::new();
    for ch in src.chars().take(128) {
        out.push(ch);
    }
    out
}

fn build_activity(p: &Presence) -> Value {
    let details = clamp_discord(&p.title, "Glint");
    let state = clamp_discord(&p.artist, "Yandex Music");
    let mut act = json!({
        "type": 2,
        "details": details,
        "state": state,
    });
    if p.playing && p.dur_ms > 0 {
        let now_ms = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
        let start_s = now_ms.saturating_sub(p.pos_ms) / 1000;
        let end_s = start_s + p.dur_ms / 1000;
        act["timestamps"] = json!({ "start": start_s, "end": end_s });
    }
    let mut assets = serde_json::Map::new();
    if let Some(url) = &p.cover_url {
        assets.insert("large_image".into(), Value::String(url.clone()));
    }
    if p.album.trim().chars().count() >= 2 {
        assets.insert("large_text".into(), Value::String(clamp_discord(&p.album, "Glint")));
    }
    if !assets.is_empty() {
        act["assets"] = Value::Object(assets);
    }
    if let Some(url) = &p.track_url {
        act["buttons"] = json!([{ "label": "Yandex Music", "url": url }]);
    }
    act
}

fn worker(rx: mpsc::Receiver<Msg>) {
    let app_id = client_id();
    let mut conn: Option<IpcConn> = None;
    let mut pending: Option<(Presence, Instant)> = None;
    let mut pending_since: Option<Instant> = None;
    let mut last_attempt: Option<Instant> = None;
    let mut last_sent: Option<Instant> = None;
    let mut dirty = false;
    let mut nonce: u64 = 1;

    loop {
        let wants_send = dirty && (conn.is_some() || pending.as_ref().is_some_and(|(p, _)| p.playing));
        let incoming = if wants_send {
            let mut wait = Duration::ZERO;
            if conn.is_none() {
                if let Some(t) = last_attempt {
                    wait = wait.max(RECONNECT_BACKOFF.saturating_sub(t.elapsed()));
                }
            } else {
                if let Some(t) = pending_since {
                    wait = wait.max(COALESCE_DELAY.saturating_sub(t.elapsed()));
                }
                if let Some(t) = last_sent {
                    wait = wait.max(MIN_SEND_INTERVAL.saturating_sub(t.elapsed()));
                }
            }
            match rx.recv_timeout(wait) {
                Ok(m) => Some(m),
                Err(mpsc::RecvTimeoutError::Timeout) => None,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        } else {
            match rx.recv() {
                Ok(m) => Some(m),
                Err(_) => break,
            }
        };

        if let Some(mut msg) = incoming {
            while let Ok(newer) = rx.try_recv() {
                msg = newer;
                if matches!(msg, Msg::Shutdown) {
                    break;
                }
            }
            match msg {
                Msg::Shutdown => {
                    if let Some(c) = &mut conn {
                        let _ = send_activity(c, None, &mut nonce, false);
                    }
                    break;
                }
                Msg::Update(presence) => {
                    let now = Instant::now();
                    pending = presence.map(|p| (p, now));
                    pending_since = Some(now);
                    dirty = true;
                }
            }
        }

        if !dirty {
            continue;
        }

        let active = pending.as_ref().filter(|(p, _)| p.playing).map(|(p, at)| {
            let mut cur = p.clone();
            cur.pos_ms = cur.pos_ms.saturating_add(at.elapsed().as_millis() as u64).min(cur.dur_ms.max(cur.pos_ms));
            cur
        });
        if conn.is_none() {
            if active.is_none() {
                dirty = false;
                continue;
            }
            if last_attempt.is_some_and(|t| t.elapsed() < RECONNECT_BACKOFF) {
                continue;
            }
            last_attempt = Some(Instant::now());
            conn = IpcConn::connect(&app_id);
            if conn.is_none() {
                continue;
            }
            last_sent = None;
        }
        if pending_since.is_some_and(|t| t.elapsed() < COALESCE_DELAY) || last_sent.is_some_and(|t| t.elapsed() < MIN_SEND_INTERVAL) {
            continue;
        }
        if let Some(c) = &mut conn {
            match send_activity(c, active.as_ref(), &mut nonce, true) {
                Ok(()) => {
                    dirty = false;
                    last_sent = Some(Instant::now());
                }
                Err(_) => {
                    conn = None;
                    last_attempt = Some(Instant::now());
                    if active.is_none() {
                        dirty = false;
                    }
                }
            }
        }
    }
}

fn send_activity(conn: &mut IpcConn, presence: Option<&Presence>, nonce: &mut u64, wait_reply: bool) -> std::io::Result<()> {
    *nonce = nonce.wrapping_add(1);
    let expected = format!("glint-{nonce}");
    let activity = presence.map(build_activity).unwrap_or(Value::Null);
    let payload = json!({
        "cmd": "SET_ACTIVITY",
        "args": {
            "pid": std::process::id(),
            "activity": activity,
        },
        "nonce": expected,
    });
    conn.send(1, &payload)?;
    if wait_reply {
        for _ in 0..8 {
            let (op, body) = conn.recv_frame()?;
            match op {
                2 => return Err(std::io::Error::other("discord ipc closed")),
                3 => {
                    let ping = serde_json::from_slice::<Value>(&body).unwrap_or_else(|_| json!({}));
                    conn.send(4, &ping)?;
                }
                1 => {
                    if let Ok(v) = serde_json::from_slice::<Value>(&body) {
                        if v.get("evt").and_then(Value::as_str) == Some("ERROR") {
                            return Err(std::io::Error::other("discord ipc error"));
                        }
                        if v.get("nonce").and_then(Value::as_str) == Some(expected.as_str()) {
                            return Ok(());
                        }
                    } else {
                        return Ok(());
                    }
                }
                _ => return Ok(()),
            }
        }
    }
    Ok(())
}

struct IpcConn {
    #[cfg(windows)]
    stream: std::fs::File,
    #[cfg(unix)]
    stream: std::os::unix::net::UnixStream,
}

impl IpcConn {
    fn connect(app_id: &str) -> Option<Self> {
        let mut conn = Self::open_raw()?;
        let handshake = json!({ "v": 1, "client_id": app_id });
        conn.send(0, &handshake).ok()?;
        let (op, _) = conn.recv_frame().ok()?;
        if op == 2 {
            return None;
        }
        Some(conn)
    }

    #[cfg(windows)]
    fn open_raw() -> Option<Self> {
        use std::fs::OpenOptions;
        for i in 0..10 {
            let path = format!(r"\\.\pipe\discord-ipc-{i}");
            if let Ok(stream) = OpenOptions::new().read(true).write(true).open(&path) {
                return Some(Self { stream });
            }
        }
        None
    }

    #[cfg(unix)]
    fn open_raw() -> Option<Self> {
        use std::os::unix::net::UnixStream;
        use std::path::PathBuf;

        let mut dirs: Vec<PathBuf> = Vec::new();
        for key in ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"] {
            if let Ok(val) = std::env::var(key)
                && !val.is_empty()
            {
                let base = PathBuf::from(&val);
                dirs.push(base.clone());
                dirs.push(base.join("app").join("com.discordapp.Discord"));
                dirs.push(base.join("snap.discord"));
            }
        }
        dirs.push(PathBuf::from("/tmp"));

        for dir in dirs {
            for i in 0..10 {
                let path = dir.join(format!("discord-ipc-{i}"));
                if let Ok(stream) = UnixStream::connect(&path) {
                    let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
                    let _ = stream.set_write_timeout(Some(Duration::from_millis(500)));
                    return Some(Self { stream });
                }
            }
        }
        None
    }

    fn send(&mut self, opcode: u32, payload: &Value) -> std::io::Result<()> {
        let body = serde_json::to_vec(payload).map_err(std::io::Error::other)?;
        let len = u32::try_from(body.len()).map_err(std::io::Error::other)?;
        let mut header = [0u8; 8];
        header[..4].copy_from_slice(&opcode.to_le_bytes());
        header[4..].copy_from_slice(&len.to_le_bytes());
        self.stream.write_all(&header)?;
        self.stream.write_all(&body)?;
        self.stream.flush()
    }

    fn recv_frame(&mut self) -> std::io::Result<(u32, Vec<u8>)> {
        let mut header = [0u8; 8];
        self.stream.read_exact(&mut header)?;
        let op = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
        let len = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        if len > 256 * 1024 {
            return Err(std::io::Error::other("discord ipc frame too large"));
        }
        let mut buf = vec![0u8; len];
        if len > 0 {
            self.stream.read_exact(&mut buf)?;
        }
        Ok((op, buf))
    }
}
