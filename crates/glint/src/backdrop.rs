//! The user's own picture behind the open player, in place of the cover's colours. It is copied
//! into Glint's folder when picked (so moving or deleting the original changes nothing), decoded
//! on a worker, and handed to the GPU with every smaller copy of itself down to one texel: the
//! stage samples the copy as soft as the chosen blur, then lays the chosen effect over it
//! (`fs_stage` in gfx.wgsl).

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::app::State;
use crate::i18n::S;

/// The longest side the picture is kept at: sharp on a desktop window while keeping RAM low.
const MAX_SIDE: u32 = 960;
/// The effects that can be laid over it, in the order Settings lists them.
pub const EFFECTS: [S; 6] = [S::BdNone, S::BdDither, S::BdGrain, S::BdPixels, S::BdHalftone, S::BdLines];

/// A picture and its smaller copies, largest first (sRGB RGBA, each half the one before).
pub struct Image {
    /// Unique per load, so the GPU uploads each picture once.
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub levels: Vec<(u32, u32, Vec<u8>)>,
    /// Native RUNE image handle for drawing without custom GPU shaders.
    pub pixels: rune::Pixels,
}

impl Image {
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height.max(1) as f32
    }
}

/// Decodes `bytes` and builds a mipmap chain for the GPU shaders.
pub fn build(bytes: &[u8]) -> Option<Image> {
    // The source keeps RUNE's default budget: the picture behind the player is often a photo of
    // several thousand pixels, and only the copy on the GPU is small.
    let (width, height, base) = rune::image::raster_rgba_contain(bytes, MAX_SIDE, MAX_SIDE, rune::image::ImageLimits::new()).ok()?;
    build_rgba(width, height, base)
}

/// Builds the chain from pixels already in hand: the picture, then every halving of it down to a
/// texel, each one averaged in linear light so the stage can sample any level without banding.
pub fn build_rgba(width: u32, height: u32, base: Vec<u8>) -> Option<Image> {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    if width == 0 || height == 0 || base.len() < (width as usize * height as usize * 4) {
        return None;
    }
    let pixels = rune::Pixels::new();
    pixels.set(width, height, base.clone());
    let mut levels = Vec::new();
    let (mut w, mut h, mut cur) = (width, height, base);
    loop {
        if w <= 1 && h <= 1 {
            levels.push((w, h, cur));
            break;
        }
        let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
        let next = rune::image::downsample_rgba(w, h, &cur, nw, nh).ok()?;
        levels.push((w, h, cur));
        (w, h, cur) = (nw, nh, next);
    }
    Some(Image { id: NEXT.fetch_add(1, Ordering::Relaxed), width, height, levels, pixels })
}

fn read(path: &Path) -> Option<Image> {
    build(&std::fs::read(path).ok()?)
}

impl State {
    /// Loads the picture when it is switched on or replaced, and lets it go when it is switched off.
    pub fn sync_backdrop(&mut self) {
        let want = self.settings.backdrop.on.then_some(self.settings.backdrop.rev);
        if want == self.backdrop_rev {
            return;
        }
        self.backdrop_rev = want;
        let Some(rev) = want else {
            self.backdrop = None;
            return;
        };
        let Some(path) = self.store.backdrop_file() else { return };
        self.job(async move { tokio::task::spawn_blocking(move || read(&path)).await.ok().flatten() }, move |s, _, img| {
            if s.backdrop_rev == Some(rev) {
                s.backdrop = img.map(Arc::new);
            }
        });
    }

    fn apply_backdrop_handle(&mut self, handle: rune::FileHandle) {
        let Some(dest) = self.store.backdrop_file() else { return };
        self.job(
            async move {
                tokio::task::spawn_blocking(move || {
                    let bytes = handle.read_bytes().ok()?;
                    build(&bytes)?;
                    std::fs::write(&dest, &bytes).ok()
                })
                .await
                .ok()
                .flatten()
                .is_some()
            },
            |s, _, ok| {
                if ok {
                    s.settings.backdrop.on = true;
                    s.settings.backdrop.rev = s.settings.backdrop.rev.wrapping_add(1);
                    s.mark_settings_dirty();
                } else {
                    let text = s.tr(S::BdFailed);
                    s.toast(text);
                }
            },
        );
    }

    /// Asks for a picture and, when one is chosen, copies it in and shows it.
    pub fn pick_backdrop(&mut self, tx: &mut rune::Tx) {
        #[cfg(target_os = "android")]
        {
            tx.pick_photos(rune::PhotoPickerOptions::new(), |s: &mut State, result, _tx| {
                if let Ok(Some(mut handles)) = result
                    && let Some(handle) = handles.drain(..).next()
                {
                    s.apply_backdrop_handle(handle);
                }
            });
            return;
        }
        #[cfg(not(target_os = "android"))]
        {
            let options = rune::FileDialogOptions { title: self.tr(S::BdPick).to_owned(), ..Default::default() }.filter(self.tr(S::BdImages), &["jpg", "jpeg", "png", "webp"]);
            tx.pick_file(options, |s: &mut State, result, _tx| {
                let Ok(Some(handle)) = result else { return };
                s.apply_backdrop_handle(handle);
            });
        }
    }

    /// Back to the cover's colours; the copied picture is deleted.
    pub fn drop_backdrop(&mut self) {
        self.settings.backdrop.on = false;
        if let Some(path) = self.store.backdrop_file() {
            let _ = std::fs::remove_file(path);
        }
        self.mark_settings_dirty();
    }
}
