use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::thread::{self, Thread};
use std::time::Duration;

use rodio::{Decoder, Source};

use super::backing::{AudioData, AudioReader};
use super::source::NO_SEEK;
use crate::audio::eq::EqFilter;
use crate::audio::{AudioError, LoadHint};

pub(crate) const MAX_CHANNELS: usize = 8;
const DECODE_CHUNK_SAMPLES: usize = 1024;
const DECODE_QUEUE_CHUNKS: usize = 16;

type Pcm = Decoder<AudioReader>;

pub(crate) struct SyncTrack {
    dec: Pcm,
    pub channels: usize,
    pub rate: u32,
    pub duration: Option<Duration>,
}

impl SyncTrack {
    pub fn samples(self) -> Pcm {
        self.dec
    }
}

fn open_decoder(audio: AudioData, hint: &LoadHint) -> Result<(Pcm, usize, u32, Option<Duration>), AudioError> {
    let (reader, len, is_stream) = AudioReader::open(audio)?;
    if !is_stream && len == Some(0) {
        return Err(AudioError::Decode("the audio is empty".into()));
    }
    let mut builder = Decoder::builder().with_data(reader).with_gapless(true);
    if let Some(byte_len) = len.filter(|&n| n > 0) {
        builder = builder.with_byte_len(byte_len);
    }
    if let Some(ext) = hint.ext.as_deref() {
        builder = builder.with_hint(ext);
    }
    let dec = builder.build().map_err(|e| AudioError::Decode(e.to_string()))?;
    let channels = usize::from(dec.channels().get());
    let rate = dec.sample_rate().get();
    if channels > MAX_CHANNELS {
        return Err(AudioError::Unsupported(format!("{channels} channels")));
    }
    let duration = dec.total_duration().or(hint.duration);
    Ok((dec, channels, rate, duration))
}

struct DecodeCtl {
    seek_us: AtomicU64,
    epoch: AtomicU64,
    closed: AtomicBool,
}

pub(crate) enum FrameRead {
    Ready,
    Buffering,
    Eof,
}

struct DecodeAhead {
    ctl: Arc<DecodeCtl>,
    rx: Receiver<(u64, Vec<f32>)>,
    worker: Thread,
    chunk: Vec<f32>,
    at: usize,
    expected_epoch: u64,
    ended: bool,
}

impl DecodeAhead {
    fn spawn(mut dec: Pcm, channels: usize, start: Option<Duration>) -> Result<DecodeAhead, AudioError> {
        let chunk_samples = (DECODE_CHUNK_SAMPLES / channels.max(1)).max(1) * channels.max(1);
        let (tx, rx) = mpsc::sync_channel::<(u64, Vec<f32>)>(DECODE_QUEUE_CHUNKS);
        let init_seek = start.filter(|d| !d.is_zero()).map_or(NO_SEEK, |d| u64::try_from(d.as_micros()).unwrap_or(NO_SEEK - 1).min(NO_SEEK - 1));
        let ctl = Arc::new(DecodeCtl { seek_us: AtomicU64::new(init_seek), epoch: AtomicU64::new(0), closed: AtomicBool::new(false) });
        let worker_ctl = ctl.clone();
        let worker = thread::Builder::new()
            .name("ym-decode".into())
            .spawn(move || {
                loop {
                    if worker_ctl.closed.load(Ordering::Acquire) {
                        return;
                    }
                    let req = worker_ctl.seek_us.swap(NO_SEEK, Ordering::AcqRel);
                    if req != NO_SEEK {
                        let _ = dec.try_seek(Duration::from_micros(req));
                    }
                    let cur_epoch = worker_ctl.epoch.load(Ordering::Acquire);
                    let mut buf = Vec::with_capacity(chunk_samples);
                    for _ in 0..chunk_samples {
                        if worker_ctl.closed.load(Ordering::Relaxed) || worker_ctl.epoch.load(Ordering::Relaxed) != cur_epoch {
                            break;
                        }
                        match dec.next() {
                            Some(s) => buf.push(s),
                            None => break,
                        }
                    }
                    if worker_ctl.closed.load(Ordering::Acquire) {
                        return;
                    }
                    if worker_ctl.epoch.load(Ordering::Acquire) != cur_epoch {
                        continue;
                    }
                    let eof = buf.is_empty();
                    if tx.send((cur_epoch, buf)).is_err() {
                        return;
                    }
                    while eof && worker_ctl.epoch.load(Ordering::Acquire) == cur_epoch {
                        if worker_ctl.closed.load(Ordering::Acquire) {
                            return;
                        }
                        thread::park();
                    }
                }
            })
            .map_err(|e| AudioError::Decode(e.to_string()))?
            .thread()
            .clone();
        Ok(DecodeAhead { ctl, rx, worker, chunk: Vec::new(), at: 0, expected_epoch: 0, ended: false })
    }

    fn request_seek(&mut self, to: Duration) {
        let us = u64::try_from(to.as_micros()).unwrap_or(NO_SEEK - 1).min(NO_SEEK - 1);
        self.expected_epoch = self.ctl.epoch.fetch_add(1, Ordering::AcqRel).wrapping_add(1);
        self.ctl.seek_us.store(us, Ordering::Release);
        self.chunk.clear();
        self.at = 0;
        self.ended = false;
        while self.rx.try_recv().is_ok() {}
        self.worker.unpark();
    }

    fn poll_chunk(&mut self) -> FrameRead {
        if self.at < self.chunk.len() {
            return FrameRead::Ready;
        }
        if self.ended {
            return FrameRead::Eof;
        }
        loop {
            match self.rx.try_recv() {
                Ok((epoch, chunk)) => {
                    if epoch != self.expected_epoch {
                        continue;
                    }
                    if chunk.is_empty() {
                        self.ended = true;
                        return FrameRead::Eof;
                    }
                    self.chunk = chunk;
                    self.at = 0;
                    return FrameRead::Ready;
                }
                Err(TryRecvError::Empty) => return FrameRead::Buffering,
                Err(TryRecvError::Disconnected) => {
                    self.ended = true;
                    return FrameRead::Eof;
                }
            }
        }
    }

    fn next_sample(&mut self) -> Option<f32> {
        let s = *self.chunk.get(self.at)?;
        self.at += 1;
        Some(s)
    }
}

impl Drop for DecodeAhead {
    fn drop(&mut self) {
        self.ctl.closed.store(true, Ordering::Release);
        while self.rx.try_recv().is_ok() {}
        self.worker.unpark();
    }
}

pub(crate) struct Track {
    pub token: u64,
    ahead: DecodeAhead,
    pub channels: usize,
    pub rate: u32,
    pub duration: Option<Duration>,
    pub(super) eq: EqFilter,
}

impl Track {
    pub fn open(token: u64, audio: AudioData, hint: &LoadHint, start: Duration) -> Result<Track, AudioError> {
        let (dec, channels, rate, duration) = open_decoder(audio, hint)?;
        let start = if start.is_zero() {
            None
        } else {
            let clamped = duration.map_or(start, |d| start.min(d.saturating_sub(Duration::from_millis(50))));
            Some(clamped)
        };
        let ahead = DecodeAhead::spawn(dec, channels, start)?;
        Ok(Track { token, ahead, channels, rate, duration, eq: EqFilter::new(channels, rate) })
    }

    pub fn open_sync(_token: u64, audio: AudioData, hint: &LoadHint) -> Result<SyncTrack, AudioError> {
        let (dec, channels, rate, duration) = open_decoder(audio, hint)?;
        Ok(SyncTrack { dec, channels, rate, duration })
    }

    pub fn seek(&mut self, to: Duration) {
        self.ahead.request_seek(to);
        self.eq.reset();
    }

    pub(super) fn poll_ready(&mut self) -> FrameRead {
        self.ahead.poll_chunk()
    }

    pub(super) fn read_frame(&mut self, out: &mut [f32; MAX_CHANNELS]) -> FrameRead {
        match self.ahead.poll_chunk() {
            FrameRead::Ready => {}
            other => return other,
        }
        if self.channels == 2 && out.len() >= 2 {
            let Some(l) = self.ahead.next_sample() else {
                return FrameRead::Eof;
            };
            let r = self.ahead.next_sample().unwrap_or(0.0);
            let (ol, or) = self.eq.process_stereo(l, r);
            out[0] = ol;
            out[1] = or;
            return FrameRead::Ready;
        }
        for (c, slot) in out.iter_mut().enumerate().take(self.channels) {
            match self.ahead.next_sample() {
                Some(s) => *slot = self.eq.process(c, s),
                None if c == 0 => return FrameRead::Eof,
                None => *slot = 0.0,
            }
        }
        FrameRead::Ready
    }
}
