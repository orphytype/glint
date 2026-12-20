//! The macOS media session: the media keys (⏯ ⏮ ⏭), headset and AirPods buttons, and the "Now
//! Playing" card of Control Center and the menu bar. This is MediaPlayer's remote command center
//! and now-playing info, the same pair a browser uses for a playing tab.
//!
//! Everything here runs on the UI thread, which on macOS is the main thread: `Desktop::start` and
//! `Desktop::sync` are called from it, and the command handlers arrive on the main queue. A
//! handler only turns the press into a [`Command`] for the app to queue up.

use std::ptr::NonNull;
use std::sync::Arc;

use block2::RcBlock;
use objc2::AnyThread;
use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_app_kit::NSImage;
use objc2_core_foundation::CGSize;
use objc2_foundation::{NSData, NSMutableDictionary, NSNumber, NSString};
use objc2_media_player::{
    MPChangePlaybackPositionCommandEvent, MPMediaItemArtwork, MPMediaItemPropertyAlbumTitle, MPMediaItemPropertyArtist, MPMediaItemPropertyArtwork,
    MPMediaItemPropertyPlaybackDuration, MPMediaItemPropertyTitle, MPNowPlayingInfoCenter, MPNowPlayingInfoPropertyElapsedPlaybackTime, MPNowPlayingInfoPropertyPlaybackRate,
    MPNowPlayingPlaybackState, MPRemoteCommand, MPRemoteCommandCenter, MPRemoteCommandEvent, MPRemoteCommandHandlerStatus,
};
use ym_api::Track;

use super::{Command, Status};

/// What the card shows of the track playing.
struct Meta {
    id: String,
    title: String,
    artist: String,
    album: String,
    artwork: Option<Retained<MPMediaItemArtwork>>,
}

pub struct NowPlaying {
    /// Each command with the token MediaPlayer gave for its handler, to take it off again.
    targets: Vec<(Retained<MPRemoteCommand>, Retained<AnyObject>)>,
    next: Retained<MPRemoteCommand>,
    meta: Option<Meta>,
    status: Status,
    pos_ms: u64,
    dur_ms: u64,
}

// SAFETY: the session is made, used and dropped on the main thread, except when the app quits:
// `Desktop::shutdown` drops it on a helper thread while the main thread waits for it. MediaPlayer's
// command center and now-playing info center may be called from any thread.
unsafe impl Send for NowPlaying {}

impl NowPlaying {
    /// Same shape as the other platforms' sessions, which can fail to start; this one cannot.
    #[allow(clippy::unnecessary_wraps)]
    pub fn start(on_command: Arc<dyn Fn(Command) + Send + Sync>) -> Option<NowPlaying> {
        // SAFETY: plain MediaPlayer calls on the main thread; every handler returns a status.
        unsafe {
            let center = MPRemoteCommandCenter::sharedCommandCenter();
            let mut targets = Vec::new();
            let simple: [(Retained<MPRemoteCommand>, Command); 6] = [
                (center.playCommand(), Command::Play),
                (center.pauseCommand(), Command::Pause),
                (center.togglePlayPauseCommand(), Command::Toggle),
                (center.stopCommand(), Command::Stop),
                (center.nextTrackCommand(), Command::Next),
                (center.previousTrackCommand(), Command::Prev),
            ];
            for (command, sends) in simple {
                let cb = on_command.clone();
                let handler = RcBlock::new(move |_: NonNull<MPRemoteCommandEvent>| {
                    cb(sends.clone());
                    MPRemoteCommandHandlerStatus::Success
                });
                command.setEnabled(true);
                let token = command.addTargetWithHandler(&handler);
                targets.push((command, token));
            }
            let seek: Retained<MPRemoteCommand> = Retained::into_super(center.changePlaybackPositionCommand());
            let cb = on_command.clone();
            let handler = RcBlock::new(move |event: NonNull<MPRemoteCommandEvent>| {
                // SAFETY: this command only ever sends its own kind of event.
                let event = event.cast::<MPChangePlaybackPositionCommandEvent>();
                let secs = event.as_ref().positionTime();
                if secs.is_finite() && secs >= 0.0 {
                    cb(Command::Seek((secs * 1000.0) as u64));
                }
                MPRemoteCommandHandlerStatus::Success
            });
            seek.setEnabled(true);
            let token = seek.addTargetWithHandler(&handler);
            targets.push((seek, token));
            let next = center.nextTrackCommand();
            dlog!("media keys and Now Playing ready");
            Some(NowPlaying { targets, next, meta: None, status: Status::Closed, pos_ms: 0, dur_ms: 0 })
        }
    }

    pub fn track(&mut self, t: &Track) {
        self.meta = Some(Meta { id: t.id.clone(), title: t.full_title(), artist: t.artists_line(), album: t.album().map(|a| a.title.clone()).unwrap_or_default(), artwork: None });
        self.pos_ms = 0;
        self.dur_ms = 0;
        self.publish();
    }

    /// The cover as PNG; dropped when another track has started since it was asked for.
    pub fn cover(&mut self, id: &str, png: Vec<u8>) {
        let Some(meta) = self.meta.as_mut().filter(|m| m.id == id) else { return };
        let data = NSData::with_bytes(&png);
        let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
            dlog!("cover for Now Playing did not decode");
            return;
        };
        let size = image.size();
        let handler = RcBlock::new(move |_: CGSize| -> NonNull<NSImage> { NonNull::from(&*image) });
        // SAFETY: the handler returns the image it holds, which lives as long as the artwork.
        meta.artwork = Some(unsafe { MPMediaItemArtwork::initWithBoundsSize_requestHandler(MPMediaItemArtwork::alloc(), size, &handler) });
        self.publish();
    }

    pub fn status(&mut self, s: Status) {
        self.status = s;
        self.publish();
    }

    pub fn buttons(&self, next: bool) {
        // SAFETY: a property of the shared command center.
        unsafe { self.next.setEnabled(next) };
    }

    pub fn timeline(&mut self, pos_ms: u64, dur_ms: u64) {
        self.pos_ms = pos_ms;
        self.dur_ms = dur_ms;
        self.publish();
    }

    pub fn clear(&mut self) {
        self.meta = None;
        self.status = Status::Closed;
        self.publish();
    }

    /// Hands the whole card to the system again. macOS moves the position on by itself from the
    /// elapsed time and the rate, so this is only needed when something else changed.
    fn publish(&self) {
        // SAFETY: MediaPlayer calls with a dictionary of the documented keys and value types.
        unsafe {
            let center = MPNowPlayingInfoCenter::defaultCenter();
            let Some(meta) = self.meta.as_ref().filter(|_| self.status != Status::Closed) else {
                center.setNowPlayingInfo(None);
                center.setPlaybackState(MPNowPlayingPlaybackState::Stopped);
                return;
            };
            let info: Retained<NSMutableDictionary<NSString, AnyObject>> = NSMutableDictionary::new();
            info.insert(MPMediaItemPropertyTitle, &NSString::from_str(&meta.title));
            info.insert(MPMediaItemPropertyArtist, &NSString::from_str(&meta.artist));
            if !meta.album.is_empty() {
                info.insert(MPMediaItemPropertyAlbumTitle, &NSString::from_str(&meta.album));
            }
            if self.dur_ms > 0 {
                info.insert(MPMediaItemPropertyPlaybackDuration, &NSNumber::new_f64(self.dur_ms as f64 / 1000.0));
            }
            info.insert(MPNowPlayingInfoPropertyElapsedPlaybackTime, &NSNumber::new_f64(self.pos_ms as f64 / 1000.0));
            let playing = self.status == Status::Playing;
            info.insert(MPNowPlayingInfoPropertyPlaybackRate, &NSNumber::new_f64(if playing { 1.0 } else { 0.0 }));
            if let Some(art) = &meta.artwork {
                info.insert(MPMediaItemPropertyArtwork, art);
            }
            center.setNowPlayingInfo(Some(&info));
            // A track still loading is about to play: "playing" keeps the media keys coming here.
            let state = match self.status {
                Status::Playing | Status::Changing => MPNowPlayingPlaybackState::Playing,
                Status::Paused => MPNowPlayingPlaybackState::Paused,
                Status::Closed => MPNowPlayingPlaybackState::Stopped,
            };
            center.setPlaybackState(state);
        }
    }
}

impl Drop for NowPlaying {
    /// Takes the handlers off and the card down, so the media keys go to another app.
    fn drop(&mut self) {
        // SAFETY: removes the targets this session added, with the tokens it was given.
        unsafe {
            for (command, token) in &self.targets {
                command.removeTarget(Some(token));
            }
            let center = MPNowPlayingInfoCenter::defaultCenter();
            center.setNowPlayingInfo(None);
            center.setPlaybackState(MPNowPlayingPlaybackState::Stopped);
        }
    }
}
