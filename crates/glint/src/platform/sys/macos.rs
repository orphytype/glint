use std::ptr::NonNull;
use std::sync::Arc;

use block2::RcBlock;
use glint_core::api::Track;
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

use crate::platform::{Command, Status};

struct Meta {
    id: String,
    title: String,
    artist: String,
    album: String,
    artwork: Option<Retained<MPMediaItemArtwork>>,
}

pub struct NowPlaying {
    targets: Vec<(Retained<MPRemoteCommand>, Retained<AnyObject>)>,
    next: Retained<MPRemoteCommand>,
    meta: Option<Meta>,
    status: Status,
    pos_ms: u64,
    dur_ms: u64,
}

unsafe impl Send for NowPlaying {}

impl NowPlaying {
    #[allow(clippy::unnecessary_wraps)]
    pub fn start(on_command: Arc<dyn Fn(Command) + Send + Sync>) -> Option<NowPlaying> {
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

    pub fn cover(&mut self, id: &str, png: Vec<u8>) {
        let Some(meta) = self.meta.as_mut().filter(|m| m.id == id) else { return };
        let data = NSData::with_bytes(&png);
        let Some(image) = NSImage::initWithData(NSImage::alloc(), &data) else {
            dlog!("cover for Now Playing did not decode");
            return;
        };
        let size = image.size();
        let handler = RcBlock::new(move |_: CGSize| -> NonNull<NSImage> { NonNull::from(&*image) });
        meta.artwork = Some(unsafe { MPMediaItemArtwork::initWithBoundsSize_requestHandler(MPMediaItemArtwork::alloc(), size, &handler) });
        self.publish();
    }

    pub fn status(&mut self, s: Status) {
        self.status = s;
        self.publish();
    }

    pub fn buttons(&self, next: bool) {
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

    fn publish(&self) {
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
    fn drop(&mut self) {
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
