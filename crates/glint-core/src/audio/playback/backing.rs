use std::fs::File;
use std::io::{self, BufReader, Cursor, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::audio::AudioError;
use crate::audio::stream::{StreamHandle, StreamReader};

pub(super) const STREAM_BUF_BYTES: usize = 64 * 1024;

pub(crate) struct FileBacking {
    path: PathBuf,
    len: u64,
    delete_on_drop: bool,
}

impl Drop for FileBacking {
    fn drop(&mut self) {
        if self.delete_on_drop {
            let _ = std::fs::remove_file(&self.path);
        }
    }
}

#[derive(Clone)]
enum AudioBacking {
    Bytes(Arc<[u8]>),
    File(Arc<FileBacking>),
    Stream(Arc<StreamHandle>),
}

#[derive(Clone)]
pub struct AudioData(AudioBacking);

impl AudioData {
    pub fn file(path: impl Into<PathBuf>, len: u64) -> Self {
        AudioData(AudioBacking::File(Arc::new(FileBacking { path: path.into(), len, delete_on_drop: false })))
    }

    pub fn temp_file(path: impl Into<PathBuf>, len: u64) -> Self {
        AudioData(AudioBacking::File(Arc::new(FileBacking { path: path.into(), len, delete_on_drop: true })))
    }

    pub fn stream(handle: Arc<StreamHandle>) -> Self {
        AudioData(AudioBacking::Stream(handle))
    }

    pub fn byte_len(&self) -> u64 {
        match &self.0 {
            AudioBacking::Bytes(b) => b.len() as u64,
            AudioBacking::File(f) => f.len,
            AudioBacking::Stream(s) => s.byte_len(),
        }
    }

    pub fn path(&self) -> Option<&Path> {
        match &self.0 {
            AudioBacking::Bytes(_) | AudioBacking::Stream(_) => None,
            AudioBacking::File(f) => Some(&f.path),
        }
    }

    pub fn is_complete(&self) -> bool {
        match &self.0 {
            AudioBacking::Bytes(_) | AudioBacking::File(_) => true,
            AudioBacking::Stream(s) => s.is_complete(),
        }
    }

    pub fn buffered_frac(&self) -> f32 {
        match &self.0 {
            AudioBacking::Bytes(_) | AudioBacking::File(_) => 1.0,
            AudioBacking::Stream(s) => s.buffered_frac(),
        }
    }

    pub fn wait_complete(&self) -> bool {
        match &self.0 {
            AudioBacking::Bytes(_) | AudioBacking::File(_) => true,
            AudioBacking::Stream(s) => s.wait_complete(),
        }
    }

    pub fn cancel(&self) {
        if let AudioBacking::Stream(s) = &self.0 {
            s.cancel();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        match &self.0 {
            AudioBacking::Stream(s) => s.is_cancelled(),
            _ => false,
        }
    }
}

impl From<Arc<[u8]>> for AudioData {
    fn from(bytes: Arc<[u8]>) -> Self {
        AudioData(AudioBacking::Bytes(bytes))
    }
}

pub(crate) enum AudioReader {
    Bytes(Cursor<Arc<[u8]>>),
    File { _keep: Arc<FileBacking>, reader: BufReader<File> },
    Stream(StreamReader),
}

impl AudioReader {
    pub(super) fn open(data: AudioData) -> Result<(Self, Option<u64>, bool), AudioError> {
        match data.0 {
            AudioBacking::Bytes(bytes) => {
                let len = bytes.len() as u64;
                Ok((AudioReader::Bytes(Cursor::new(bytes)), Some(len), false))
            }
            AudioBacking::File(keep) => {
                let file = File::open(&keep.path).map_err(|e| AudioError::Decode(e.to_string()))?;
                let len = if keep.len > 0 { keep.len } else { file.metadata().map_or(0, |m| m.len()) };
                Ok((AudioReader::File { _keep: keep, reader: BufReader::with_capacity(STREAM_BUF_BYTES, file) }, Some(len), false))
            }
            AudioBacking::Stream(handle) => {
                let len = handle.byte_len();
                let len = (len > 0).then_some(len);
                Ok((AudioReader::Stream(StreamReader::new(handle)), len, true))
            }
        }
    }
}

impl Read for AudioReader {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            AudioReader::Bytes(c) => c.read(buf),
            AudioReader::File { reader, .. } => reader.read(buf),
            AudioReader::Stream(s) => s.read(buf),
        }
    }
}

impl Seek for AudioReader {
    fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        match self {
            AudioReader::Bytes(c) => c.seek(pos),
            AudioReader::File { reader, .. } => reader.seek(pos),
            AudioReader::Stream(s) => s.seek(pos),
        }
    }
}
