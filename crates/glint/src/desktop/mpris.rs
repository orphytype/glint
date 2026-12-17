//! MPRIS, the Linux media session: the media keys, the "now playing" card of GNOME, KDE and the
//! other desktops, and playerctl.
//!
//! It serves `org.mpris.MediaPlayer2` and `org.mpris.MediaPlayer2.Player` on the session bus from
//! a thread of ours, using RUNE's own D-Bus client: no runtime, no hidden reactor, one `poll` on
//! the bus socket and the UI queue together. The UI thread sends what changed; method calls from
//! the desktop go out as [`Command`]s. With no session bus (a bare X server, a container) there is
//! simply no session.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use rune_dbus::{
    CallContext, Connection, DbusDecode, Decoder, EncodedBody, Interface, MethodError, ObjectPath,
    PollSource, TryRecv, Value, VarDict, WakeReceiver, WakeSender, dbus_properties, poll_until,
    wake_channel,
};
use ym_api::Track;

use super::{Command, Status};

const BUS_NAME: &str = "org.mpris.MediaPlayer2.glint";
const PATH: &str = "/org/mpris/MediaPlayer2";
const ROOT_IFACE: &str = "org.mpris.MediaPlayer2";
const PLAYER_IFACE: &str = "org.mpris.MediaPlayer2.Player";
/// How long setting up the session may take before the app goes on without one.
const SETUP_FOR: Duration = Duration::from_secs(3);
/// What `mpris:trackid` says when nothing is loaded, as the spec asks.
const NO_TRACK: &str = "/org/mpris/MediaPlayer2/TrackList/NoTrack";
/// `RequestName` answered with `DBUS_REQUEST_NAME_REPLY_PRIMARY_OWNER`.
const REPLY_PRIMARY_OWNER: u32 = 1;
/// ...or with `DBUS_REQUEST_NAME_REPLY_ALREADY_OWNER`.
const REPLY_ALREADY_OWNER: u32 = 4;

type OnCommand = Arc<dyn Fn(Command) + Send + Sync>;

enum Msg {
    Track(Meta),
    Status(Status),
    Buttons { next: bool },
    Timeline { pos_ms: u64, dur_ms: u64 },
    Clear,
}

/// The track, as the card shows it.
#[derive(Clone, Debug, Default, PartialEq)]
struct Meta {
    id: String,
    title: String,
    artists: Vec<String>,
    album: String,
    art: Option<String>,
}

/// What the two interfaces report, shared between them and the thread that updates it.
#[derive(Debug)]
struct Model {
    meta: Option<Meta>,
    status: Status,
    can_next: bool,
    dur_ms: u64,
    /// The position last pushed and when; the spec has clients extrapolate while playing, but
    /// `Position` is read on demand, so it is extrapolated here the same way.
    pos_ms: u64,
    pos_at: Instant,
}

impl Model {
    fn new() -> Model {
        Model { meta: None, status: Status::Closed, can_next: false, dur_ms: 0, pos_ms: 0, pos_at: Instant::now() }
    }

    fn position_ms(&self, now: Instant) -> u64 {
        let ran = if self.status == Status::Playing { now.saturating_duration_since(self.pos_at).as_millis() as u64 } else { 0 };
        let at = self.pos_ms + ran;
        if self.dur_ms > 0 { at.min(self.dur_ms) } else { at }
    }
}

type Shared = Arc<Mutex<Model>>;

fn lock_model(model: &Shared) -> MutexGuard<'_, Model> {
    model.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The handle the UI thread keeps: a queue into the bus thread.
pub struct Mpris {
    tx: Option<WakeSender<Msg>>,
    worker: Option<JoinHandle<()>>,
}

impl Mpris {
    pub fn start(on_command: OnCommand) -> Option<Mpris> {
        let (tx, rx) = match wake_channel::<Msg>() {
            Ok(pair) => pair,
            Err(e) => {
                dlog!("media session: {e}");
                return None;
            }
        };
        let (ready, started) = mpsc::sync_channel::<bool>(1);
        let worker = std::thread::Builder::new().name("glint-mpris".into()).spawn(move || serve(rx, on_command, ready));
        let worker = match worker {
            Ok(w) => w,
            Err(e) => {
                dlog!("media session thread failed: {e}");
                return None;
            }
        };
        if started.recv().unwrap_or(false) {
            Some(Mpris { tx: Some(tx), worker: Some(worker) })
        } else {
            let _ = worker.join();
            None
        }
    }

    fn send(&self, msg: Msg) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(msg);
        }
    }

    pub fn track(&self, t: &Track) {
        self.send(Msg::Track(Meta {
            id: t.id.clone(),
            title: t.full_title(),
            artists: t.artists.iter().map(|a| a.name.clone()).filter(|n| !n.is_empty()).collect(),
            album: t.album().map(|a| a.title.clone()).unwrap_or_default(),
            // The desktop fetches the cover itself, by URL (the PNG the Windows card takes is not used).
            art: t.cover_url(crate::art::COVER_PX),
        }));
    }

    pub fn status(&self, s: Status) {
        self.send(Msg::Status(s));
    }

    pub fn buttons(&self, next: bool) {
        self.send(Msg::Buttons { next });
    }

    pub fn timeline(&self, pos_ms: u64, dur_ms: u64) {
        self.send(Msg::Timeline { pos_ms, dur_ms });
    }

    pub fn clear(&self) {
        self.send(Msg::Clear);
    }
}

impl Drop for Mpris {
    /// Closing the queue ends the thread, which leaves the bus; wait for that.
    fn drop(&mut self) {
        self.tx = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

/// Connects, serves both interfaces, and then sits in one `poll` on the bus socket and the queue.
fn serve(rx: WakeReceiver<Msg>, on_command: OnCommand, ready: mpsc::SyncSender<bool>) {
    let conn = match Connection::session_timeout(SETUP_FOR) {
        Ok(conn) => conn,
        Err(e) => {
            dlog!("media session: {e}");
            let _ = ready.send(false);
            return;
        }
    };
    let model: Shared = Arc::new(Mutex::new(Model::new()));
    conn.serve_at(PATH, Root { on_command: on_command.clone() });
    conn.serve_at(PATH, Player { model: model.clone(), on_command });
    match conn.request_name(BUS_NAME, 0, SETUP_FOR) {
        Ok(code) if code == REPLY_PRIMARY_OWNER || code == REPLY_ALREADY_OWNER => {}
        Ok(code) => {
            dlog!("media session: the bus refused the name ({code})");
            let _ = ready.send(false);
            return;
        }
        Err(e) => {
            dlog!("media session: {e}");
            let _ = ready.send(false);
            return;
        }
    }
    let _ = ready.send(true);
    dlog!("media session on the bus as {BUS_NAME}");
    loop {
        let mut sources = [PollSource::read(conn.as_fd()), PollSource::read(rx.as_fd())];
        match poll_until(&mut sources, None) {
            Ok(true) => {}
            Ok(false) => continue,
            Err(e) => {
                dlog!("media session: {e}");
                break;
            }
        }
        if sources[0].is_readable() && conn.pump_incoming().is_err() {
            break;
        }
        if sources[1].is_readable() {
            rx.clear_wakeup();
            loop {
                match rx.try_recv() {
                    TryRecv::Item(msg) => apply(&conn, &model, msg),
                    TryRecv::Empty => break,
                    TryRecv::Closed => {
                        conn.close();
                        return;
                    }
                }
            }
        }
    }
    conn.close();
    dlog!("media session closed");
}

/// Applies one change to the model and tells the bus what it changed.
fn apply(conn: &Connection, model: &Shared, msg: Msg) {
    let mut changed = VarDict::new();
    let mut seeked = None;
    {
        let mut m = lock_model(model);
        match msg {
            Msg::Track(meta) => {
                m.meta = Some(meta);
                m.dur_ms = 0;
                m.pos_ms = 0;
                m.pos_at = Instant::now();
                changed.insert("Metadata".into(), metadata(m.meta.as_ref(), m.dur_ms));
                buttons_changed(&m, &mut changed);
            }
            Msg::Status(s) => {
                // Keep the extrapolated position when pausing, so it does not jump back.
                let now = Instant::now();
                m.pos_ms = m.position_ms(now);
                m.pos_at = now;
                m.status = s;
                changed.insert("PlaybackStatus".into(), Value::from(status_name(s)));
                buttons_changed(&m, &mut changed);
            }
            Msg::Buttons { next } => {
                m.can_next = next;
                buttons_changed(&m, &mut changed);
            }
            Msg::Timeline { pos_ms, dur_ms } => {
                if m.dur_ms != dur_ms {
                    changed.insert("Metadata".into(), metadata(m.meta.as_ref(), dur_ms));
                }
                m.pos_ms = pos_ms;
                m.pos_at = Instant::now();
                m.dur_ms = dur_ms;
                seeked = Some(micros(pos_ms));
            }
            Msg::Clear => {
                m.meta = None;
                m.status = Status::Closed;
                m.dur_ms = 0;
                m.pos_ms = 0;
                changed.insert("Metadata".into(), metadata(None, 0));
                changed.insert("PlaybackStatus".into(), Value::from(status_name(Status::Closed)));
                buttons_changed(&m, &mut changed);
            }
        }
    }
    if !changed.is_empty() {
        let _ = conn.emit_properties_changed(PATH, PLAYER_IFACE, changed, &[]);
    }
    if let Some(at) = seeked {
        let _ = conn.emit_signal(None, PATH, PLAYER_IFACE, "Seeked", &(at,));
    }
}

fn buttons_changed(m: &Model, out: &mut VarDict) {
    let has_track = m.meta.is_some();
    out.insert("CanGoNext".into(), Value::from(has_track && m.can_next));
    out.insert("CanGoPrevious".into(), Value::from(has_track));
    out.insert("CanPlay".into(), Value::from(has_track));
    out.insert("CanPause".into(), Value::from(has_track));
    out.insert("CanSeek".into(), Value::from(has_track && m.dur_ms > 0));
}

// ---- org.mpris.MediaPlayer2 -------------------------------------------------------------------

struct Root {
    on_command: OnCommand,
}

impl Interface for Root {
    fn name(&self) -> &'static str {
        ROOT_IFACE
    }

    dbus_properties!(
        self,
        get: {
            "CanQuit": "b" => Ok::<_, MethodError>(true),
            "CanRaise": "b" => Ok::<_, MethodError>(true),
            "HasTrackList": "b" => Ok::<_, MethodError>(false),
            "Identity": "s" => Ok::<_, MethodError>("Glint"),
            // The name of the `.desktop` file, without the extension, so the card shows the app's icon.
            "DesktopEntry": "s" => Ok::<_, MethodError>("glint"),
            "SupportedUriSchemes": "as" => Ok::<_, MethodError>(Vec::<String>::new()),
            "SupportedMimeTypes": "as" => Ok::<_, MethodError>(Vec::<String>::new()),
        }
    );

    fn introspect_methods(&self, out: &mut String) {
        out.push_str(
            "    <method name=\"Raise\"/>\n\
             \x20   <method name=\"Quit\"/>\n",
        );
    }

    fn call(&self, _ctx: &CallContext<'_>, member: &str, _args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        match member {
            "Raise" => {
                (self.on_command)(Command::Show);
                Ok(EncodedBody::empty())
            }
            "Quit" => {
                (self.on_command)(Command::Quit);
                Ok(EncodedBody::empty())
            }
            _ => Err(MethodError::unknown_method(member)),
        }
    }
}

// ---- org.mpris.MediaPlayer2.Player ------------------------------------------------------------

struct Player {
    model: Shared,
    on_command: OnCommand,
}

impl Player {
    fn has_track(&self) -> bool {
        lock_model(&self.model).meta.is_some()
    }
}

impl Interface for Player {
    fn name(&self) -> &'static str {
        PLAYER_IFACE
    }

    dbus_properties!(
        self,
        get: {
            "PlaybackStatus": "s" => Ok::<_, MethodError>(status_name(lock_model(&self.model).status)),
            "LoopStatus": "s" => Ok::<_, MethodError>("None"),
            "Rate": "d" => Ok::<_, MethodError>(1.0f64),
            "Shuffle": "b" => Ok::<_, MethodError>(false),
            "Metadata": "a{sv}" => Ok::<_, MethodError>({
                let m = lock_model(&self.model);
                metadata(m.meta.as_ref(), m.dur_ms)
            }),
            "Volume": "d" => Ok::<_, MethodError>(1.0f64),
            // Read on demand, never signalled (the spec says so: clients extrapolate, and `Seeked`
            // tells them when that stopped holding).
            "Position": "x" => Ok::<_, MethodError>(micros(lock_model(&self.model).position_ms(Instant::now()))),
            "MinimumRate": "d" => Ok::<_, MethodError>(1.0f64),
            "MaximumRate": "d" => Ok::<_, MethodError>(1.0f64),
            "CanGoNext": "b" => Ok::<_, MethodError>({
                let m = lock_model(&self.model);
                m.meta.is_some() && m.can_next
            }),
            "CanGoPrevious": "b" => Ok::<_, MethodError>(self.has_track()),
            "CanPlay": "b" => Ok::<_, MethodError>(self.has_track()),
            "CanPause": "b" => Ok::<_, MethodError>(self.has_track()),
            "CanSeek": "b" => Ok::<_, MethodError>({
                let m = lock_model(&self.model);
                m.meta.is_some() && m.dur_ms > 0
            }),
            "CanControl": "b" => Ok::<_, MethodError>(true),
        }
    );

    fn introspect_methods(&self, out: &mut String) {
        out.push_str(
            "    <method name=\"Next\"/>\n\
             \x20   <method name=\"Previous\"/>\n\
             \x20   <method name=\"Pause\"/>\n\
             \x20   <method name=\"PlayPause\"/>\n\
             \x20   <method name=\"Stop\"/>\n\
             \x20   <method name=\"Play\"/>\n\
             \x20   <method name=\"Seek\"><arg name=\"Offset\" type=\"x\" direction=\"in\"/></method>\n\
             \x20   <method name=\"SetPosition\"><arg name=\"TrackId\" type=\"o\" direction=\"in\"/><arg name=\"Position\" type=\"x\" direction=\"in\"/></method>\n\
             \x20   <method name=\"OpenUri\"><arg name=\"Uri\" type=\"s\" direction=\"in\"/></method>\n\
             \x20   <signal name=\"Seeked\"><arg name=\"Position\" type=\"x\"/></signal>\n",
        );
    }

    fn expected_method_signature(&self, member: &str) -> Option<&'static str> {
        match member {
            "Seek" => Some("x"),
            "SetPosition" => Some("ox"),
            "OpenUri" => Some("s"),
            _ => None,
        }
    }

    fn call(&self, _ctx: &CallContext<'_>, member: &str, args: &mut Decoder<'_>) -> Result<EncodedBody, MethodError> {
        match member {
            "Next" => (self.on_command)(Command::Next),
            "Previous" => (self.on_command)(Command::Prev),
            "Pause" => (self.on_command)(Command::Pause),
            "PlayPause" => (self.on_command)(Command::Toggle),
            "Stop" => (self.on_command)(Command::Stop),
            "Play" => (self.on_command)(Command::Play),
            // Moves by `offset` microseconds from where the track is now.
            "Seek" => {
                let offset = i64::decode(args)?;
                let (at, dur) = {
                    let m = lock_model(&self.model);
                    if m.meta.is_none() {
                        return Ok(EncodedBody::empty());
                    }
                    (m.position_ms(Instant::now()), m.dur_ms)
                };
                match seek_target(at, dur, offset) {
                    Some(to) => (self.on_command)(Command::Seek(to)),
                    // Past the end, as the spec says, is the next track.
                    None => (self.on_command)(Command::Next),
                }
            }
            // Jumps to `position` microseconds, if `track_id` is still the track playing.
            "SetPosition" => {
                let track_id = ObjectPath::decode(args)?;
                let position = i64::decode(args)?;
                let dur = {
                    let m = lock_model(&self.model);
                    match &m.meta {
                        Some(meta) if track_path(&meta.id) == track_id.as_str() => m.dur_ms,
                        _ => return Ok(EncodedBody::empty()),
                    }
                };
                if position >= 0 && (dur == 0 || millis(position) <= dur) {
                    (self.on_command)(Command::Seek(millis(position)));
                }
            }
            "OpenUri" => {
                let _uri = String::decode(args)?;
            }
            _ => return Err(MethodError::unknown_method(member)),
        }
        Ok(EncodedBody::empty())
    }
}

fn status_name(s: Status) -> &'static str {
    match s {
        Status::Playing => "Playing",
        // A track being fetched is about to play; "Paused" keeps the card up meanwhile.
        Status::Paused | Status::Changing => "Paused",
        Status::Closed => "Stopped",
    }
}

/// The object path naming a track: the spec wants one per track, and Yandex ids are digits with
/// at most a colon (`123:456`), so anything else becomes an underscore.
fn track_path(id: &str) -> String {
    let safe: String = id.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    format!("/org/glint/track/t{safe}")
}

fn metadata(meta: Option<&Meta>, dur_ms: u64) -> Value {
    let mut map = VarDict::new();
    let Some(meta) = meta else {
        if let Ok(path) = ObjectPath::try_from(NO_TRACK) {
            map.insert("mpris:trackid".into(), Value::from(path));
        }
        return Value::from(map);
    };
    if let Ok(path) = ObjectPath::try_from(track_path(&meta.id)) {
        map.insert("mpris:trackid".into(), Value::from(path));
    }
    map.insert("xesam:title".into(), Value::from(meta.title.clone()));
    map.insert("xesam:artist".into(), Value::from(meta.artists.clone()));
    if !meta.album.is_empty() {
        map.insert("xesam:album".into(), Value::from(meta.album.clone()));
    }
    if dur_ms > 0 {
        map.insert("mpris:length".into(), Value::from(micros(dur_ms)));
    }
    if let Some(art) = &meta.art {
        map.insert("mpris:artUrl".into(), Value::from(art.clone()));
    }
    Value::from(map)
}

/// Where a relative seek of `offset_us` from `at_ms` lands, or None when it runs past the end.
fn seek_target(at_ms: u64, dur_ms: u64, offset_us: i64) -> Option<u64> {
    let to = at_ms as i64 + offset_us / 1000;
    if dur_ms > 0 && to > dur_ms as i64 {
        return None;
    }
    Some(to.max(0) as u64)
}

/// MPRIS times are microseconds.
fn micros(ms: u64) -> i64 {
    i64::try_from(ms).unwrap_or(i64::MAX).saturating_mul(1000)
}

fn millis(us: i64) -> u64 {
    (us.max(0) / 1000) as u64
}