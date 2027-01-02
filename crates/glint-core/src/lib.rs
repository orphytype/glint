#[forbid(unsafe_code)]
pub mod api;
#[forbid(unsafe_code)]
pub mod audio;
pub mod calendar;
pub mod censor;
pub mod diagnostics;
#[cfg(feature = "tooling")]
pub mod fixtures;
pub mod fuzzy;
pub mod genre;
pub mod lang;
pub mod network;
pub mod palette;
pub mod playback;
pub mod release_notes;
pub mod storage;
pub mod tags;

pub use lang::Lang;
pub(crate) mod zerolang_dsp;
