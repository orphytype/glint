use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use crate::app::State;
use crate::i18n::S;

const MAX_SIDE: u32 = 960;
pub const EFFECTS: [S; 6] = [S::BdNone, S::BdDither, S::BdGrain, S::BdPixels, S::BdHalftone, S::BdLines];

pub struct Image {
    pub id: u64,
    pub width: u32,
    pub height: u32,
    pub levels: Vec<(u32, u32, Vec<u8>)>,
    pub pixels: rune::Pixels,
}

impl Image {
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height.max(1) as f32
    }
}

pub fn build(bytes: &[u8]) -> Option<Image> {
    let (width, height, base) = rune::image::raster_rgba_contain(bytes, MAX_SIDE, MAX_SIDE, rune::image::ImageLimits::new()).ok()?;
    build_rgba(width, height, base)
}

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

    pub fn drop_backdrop(&mut self) {
        self.settings.backdrop.on = false;
        if let Some(path) = self.store.backdrop_file() {
            let _ = std::fs::remove_file(path);
        }
        self.mark_settings_dirty();
    }
}
