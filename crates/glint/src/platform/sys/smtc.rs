use std::sync::Arc;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use glint_core::api::Track;
use windows::Foundation::{TimeSpan, TypedEventHandler};
use windows::Media::{
    MediaPlaybackStatus, MediaPlaybackType, PlaybackPositionChangeRequestedEventArgs, SystemMediaTransportControls, SystemMediaTransportControlsButton,
    SystemMediaTransportControlsButtonPressedEventArgs, SystemMediaTransportControlsTimelineProperties,
};
use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference};
use windows::Win32::Foundation::{HWND, LPARAM, RECT};
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::System::WinRT::{ISystemMediaTransportControlsInterop, RO_INIT_MULTITHREADED, RoInitialize};
use windows::Win32::UI::Shell::SetCurrentProcessExplicitAppUserModelID;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW, GetWindowRect, GetWindowThreadProcessId, IsWindowVisible, WS_EX_TOOLWINDOW,
};
use windows::core::{BOOL, HSTRING, factory};

use crate::platform::{Command, Status};

const FIND_FOR: Duration = Duration::from_secs(30);
const MIN_WINDOW: i64 = 200;
const APP_USER_MODEL_ID: &str = "Orphytype.Glint";

enum Msg {
    Track { id: String, title: String, artist: String, album: String },
    Cover { id: String, png: Vec<u8> },
    Status(Status),
    Buttons { next: bool },
    Timeline { pos_ms: u64, dur_ms: u64 },
    Clear,
}

pub struct Smtc {
    tx: Option<Sender<Msg>>,
    worker: Option<JoinHandle<()>>,
}

impl Smtc {
    pub fn start(on_command: Arc<dyn Fn(Command) + Send + Sync>) -> Option<Smtc> {
        let (tx, rx) = mpsc::channel();
        match std::thread::Builder::new().name("rune-smtc".into()).spawn(move || run(rx, on_command)) {
            Ok(worker) => Some(Smtc { tx: Some(tx), worker: Some(worker) }),
            Err(e) => {
                dlog!("media controls thread failed: {e}");
                None
            }
        }
    }

    fn send(&self, msg: Msg) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(msg);
        }
    }

    pub fn track(&self, t: &Track) {
        self.send(Msg::Track { id: t.id.clone(), title: t.full_title(), artist: t.artists_line(), album: t.album().map(|a| a.title.clone()).unwrap_or_default() });
    }

    pub fn cover(&self, id: &str, png: Vec<u8>) {
        self.send(Msg::Cover { id: id.to_owned(), png });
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

impl Drop for Smtc {
    fn drop(&mut self) {
        self.tx = None;
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn run(rx: Receiver<Msg>, on_command: Arc<dyn Fn(Command) + Send + Sync>) {
    if let Err(e) = unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
        dlog!("RoInitialize: {e}");
    }
    let mut waiting: Vec<Msg> = Vec::new();
    let give_up = Instant::now() + FIND_FOR;
    let mut next_look = Instant::now();
    let mut session = loop {
        let now = Instant::now();
        if now >= next_look {
            if let Some(hwnd) = find_window() {
                match Session::attach(hwnd, &on_command) {
                    Ok(s) => break s,
                    Err(e) => {
                        dlog!("attaching the media controls failed: {e}");
                        return;
                    }
                }
            }
            if now > give_up {
                dlog!("no window to attach the media controls to");
                return;
            }
            next_look = now + Duration::from_millis(200);
        }
        match rx.recv_timeout(next_look.saturating_duration_since(Instant::now())) {
            Ok(msg) => queue_up(&mut waiting, msg),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => return,
        }
    };
    for msg in waiting {
        session.apply(msg);
    }
    while let Ok(msg) = rx.recv() {
        session.apply(msg);
    }
}

fn queue_up(waiting: &mut Vec<Msg>, msg: Msg) {
    let kind = std::mem::discriminant(&msg);
    waiting.retain(|m| std::mem::discriminant(m) != kind);
    if matches!(msg, Msg::Track { .. } | Msg::Clear) {
        waiting.retain(|m| !matches!(m, Msg::Cover { .. } | Msg::Timeline { .. } | Msg::Track { .. } | Msg::Clear));
    }
    waiting.push(msg);
}

pub fn set_app_id() {
    if let Err(e) = unsafe { SetCurrentProcessExplicitAppUserModelID(windows::core::w!("Orphytype.Glint")) } {
        dlog!("setting the app id failed: {e}");
    }
}

fn find_window() -> Option<HWND> {
    struct Search {
        pid: u32,
        best: Option<(i64, HWND)>,
    }
    unsafe extern "system" fn visit(hwnd: HWND, lparam: LPARAM) -> BOOL {
        unsafe {
            let search = &mut *(lparam.0 as *mut Search);
            let mut pid = 0u32;
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            let owned = GetWindow(hwnd, GW_OWNER).is_ok_and(|owner| !owner.is_invalid());
            let tool = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW.0 != 0;
            let mut rect = RECT::default();
            if pid == search.pid && IsWindowVisible(hwnd).as_bool() && !owned && !tool && GetWindowRect(hwnd, &mut rect).is_ok() {
                let (w, h) = (i64::from(rect.right - rect.left), i64::from(rect.bottom - rect.top));
                if w >= MIN_WINDOW && h >= MIN_WINDOW && search.best.is_none_or(|(area, _)| w * h > area) {
                    search.best = Some((w * h, hwnd));
                }
            }
        }
        BOOL(1)
    }
    let mut search = Search { pid: unsafe { GetCurrentProcessId() }, best: None };
    unsafe {
        let _ = EnumWindows(Some(visit), LPARAM(&mut search as *mut Search as isize));
    }
    search.best.map(|(_, hwnd)| hwnd)
}

struct Session {
    controls: SystemMediaTransportControls,
    pressed: i64,
    seek: Option<i64>,
    current: Option<String>,
}

impl Session {
    fn attach(hwnd: HWND, on_command: &Arc<dyn Fn(Command) + Send + Sync>) -> windows::core::Result<Session> {
        let interop = factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
        let controls: SystemMediaTransportControls = unsafe { interop.GetForWindow(hwnd)? };
        controls.SetIsEnabled(false)?;
        controls.SetIsPlayEnabled(true)?;
        controls.SetIsPauseEnabled(true)?;
        controls.SetIsStopEnabled(true)?;
        controls.SetIsNextEnabled(true)?;
        controls.SetIsPreviousEnabled(true)?;

        let cb = on_command.clone();
        let pressed = controls.ButtonPressed(&TypedEventHandler::<SystemMediaTransportControls, SystemMediaTransportControlsButtonPressedEventArgs>::new(move |_, args| {
            if let Some(args) = args.as_ref()
                && let Ok(button) = args.Button()
            {
                dlog!("media button {button:?}");
                if let Some(command) = command_for(button) {
                    cb(command);
                }
            }
            Ok(())
        }))?;
        let cb = on_command.clone();
        let seek = controls
            .PlaybackPositionChangeRequested(&TypedEventHandler::<SystemMediaTransportControls, PlaybackPositionChangeRequestedEventArgs>::new(move |_, args| {
                if let Some(args) = args.as_ref()
                    && let Ok(at) = args.RequestedPlaybackPosition()
                {
                    dlog!("seek requested to {} ms", at.Duration / 10_000);
                    cb(Command::Seek(millis(at)));
                }
                Ok(())
            }))
            .ok();
        dlog!("media controls attached to window {:?}", hwnd.0);
        Ok(Session { controls, pressed, seek, current: None })
    }

    fn apply(&mut self, msg: Msg) {
        if let Err(e) = self.try_apply(msg) {
            dlog!("media controls: {e}");
        }
    }

    fn try_apply(&mut self, msg: Msg) -> windows::core::Result<()> {
        let c = &self.controls;
        match msg {
            Msg::Clear => {
                self.current = None;
                c.SetPlaybackStatus(MediaPlaybackStatus::Closed)?;
                let u = c.DisplayUpdater()?;
                u.ClearAll()?;
                u.Update()?;
                c.SetIsEnabled(false)?;
            }
            Msg::Track { id, title, artist, album } => {
                self.current = Some(id);
                c.SetIsEnabled(true)?;
                let u = c.DisplayUpdater()?;
                u.ClearAll()?;
                if let Err(e) = u.SetAppMediaId(&HSTRING::from(APP_USER_MODEL_ID)) {
                    dlog!("setting the media app id failed: {e}");
                }
                u.SetType(MediaPlaybackType::Music)?;
                let music = u.MusicProperties()?;
                music.SetTitle(&HSTRING::from(title))?;
                music.SetArtist(&HSTRING::from(artist))?;
                music.SetAlbumTitle(&HSTRING::from(album))?;
                u.Update()?;
            }
            Msg::Cover { id, png } => {
                if self.current.as_deref() != Some(id.as_str()) {
                    return Ok(());
                }
                let stream = png_stream(&png)?;
                let u = c.DisplayUpdater()?;
                u.SetThumbnail(&RandomAccessStreamReference::CreateFromStream(&stream)?)?;
                u.Update()?;
            }
            Msg::Status(s) => c.SetPlaybackStatus(playback_status(s))?,
            Msg::Buttons { next } => c.SetIsNextEnabled(next)?,
            Msg::Timeline { pos_ms, dur_ms } => {
                let t = SystemMediaTransportControlsTimelineProperties::new()?;
                t.SetStartTime(span(0))?;
                t.SetEndTime(span(dur_ms))?;
                t.SetMinSeekTime(span(0))?;
                t.SetMaxSeekTime(span(dur_ms))?;
                t.SetPosition(span(pos_ms.min(dur_ms)))?;
                c.UpdateTimelineProperties(&t)?;
            }
        }
        Ok(())
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let c = &self.controls;
        let _ = c.RemoveButtonPressed(self.pressed);
        if let Some(token) = self.seek {
            let _ = c.RemovePlaybackPositionChangeRequested(token);
        }
        if let Ok(u) = c.DisplayUpdater() {
            let _ = u.ClearAll();
            let _ = u.Update();
        }
        let _ = c.SetPlaybackStatus(MediaPlaybackStatus::Closed);
        let _ = c.SetIsEnabled(false);
        dlog!("media controls detached");
    }
}

fn png_stream(png: &[u8]) -> windows::core::Result<InMemoryRandomAccessStream> {
    let stream = InMemoryRandomAccessStream::new()?;
    let writer = DataWriter::CreateDataWriter(&stream)?;
    writer.WriteBytes(png)?;
    writer.StoreAsync()?.join()?;
    writer.DetachStream()?;
    stream.Seek(0)?;
    Ok(stream)
}

fn command_for(button: SystemMediaTransportControlsButton) -> Option<Command> {
    Some(match button {
        SystemMediaTransportControlsButton::Play => Command::Play,
        SystemMediaTransportControlsButton::Pause => Command::Pause,
        SystemMediaTransportControlsButton::Stop => Command::Stop,
        SystemMediaTransportControlsButton::Next => Command::Next,
        SystemMediaTransportControlsButton::Previous => Command::Prev,
        _ => return None,
    })
}

fn playback_status(s: Status) -> MediaPlaybackStatus {
    match s {
        Status::Closed => MediaPlaybackStatus::Closed,
        Status::Changing => MediaPlaybackStatus::Changing,
        Status::Paused => MediaPlaybackStatus::Paused,
        Status::Playing => MediaPlaybackStatus::Playing,
    }
}

fn span(ms: u64) -> TimeSpan {
    TimeSpan { Duration: i64::try_from(ms).unwrap_or(i64::MAX).saturating_mul(10_000) }
}

fn millis(t: TimeSpan) -> u64 {
    (t.Duration.max(0) / 10_000) as u64
}
