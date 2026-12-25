use crate::core::calendar::{Season, current_season};

pub const TRAY_PX: u32 = 32;

const ICON_WINTER: &[u8] = include_bytes!("../../assets/icon-winter.png");
const ICON_SPRING: &[u8] = include_bytes!("../../assets/icon-spring.png");
const ICON_SUMMER: &[u8] = include_bytes!("../../assets/icon-summer.png");
const ICON_AUTUMN: &[u8] = include_bytes!("../../assets/icon-autumn.png");

pub fn app_icon(size: u32, seasonal: bool) -> Vec<u8> {
    window_icon(seasonal).and_then(|png| rune::image::raster_rgba_cover(png, size, rune::image::ImageLimits::new()).ok()).unwrap_or_else(|| vec![0; (size * size * 4) as usize])
}

pub fn cover_png(width: u32, height: u32, rgba: Vec<u8>, max: u32) -> Option<Vec<u8>> {
    let expected = (width as usize).checked_mul(height as usize)?.checked_mul(4)?;
    if rgba.len() < expected {
        return None;
    }
    let (w, h, rgba) = if width.max(height) > max {
        let (w, h) = if width >= height { (max, (height * max / width).max(1)) } else { ((width * max / height).max(1), max) };
        (w, h, rune::image::downsample_rgba(width, height, &rgba[..expected], w, h).ok()?)
    } else {
        (width, height, rgba)
    };
    rune::image::encode_png_rgba8(w, h, &rgba[..(w as usize * h as usize * 4)]).ok()
}

const ICO: &[u8] = include_bytes!("../../assets/glint.ico");

pub fn seasonal_png(season: Season) -> &'static [u8] {
    match season {
        Season::Winter => ICON_WINTER,
        Season::Spring => ICON_SPRING,
        Season::Summer => ICON_SUMMER,
        Season::Autumn => ICON_AUTUMN,
    }
}

pub fn window_icon(seasonal: bool) -> Option<&'static [u8]> {
    if seasonal {
        return Some(seasonal_png(current_season()));
    }
    frames(ICO).into_iter().find(|&(size, data)| size == 256 && data.starts_with(b"\x89PNG")).map(|(_, data)| data)
}

fn frames(ico: &[u8]) -> Vec<(u32, &[u8])> {
    let le = |at: usize, len: usize| -> Option<usize> {
        let bytes = ico.get(at..at.checked_add(len)?)?;
        Some(bytes.iter().rev().fold(0usize, |n, &b| (n << 8) | b as usize))
    };
    if le(0, 2) != Some(0) || le(2, 2) != Some(1) {
        return Vec::new();
    }
    let count = le(4, 2).unwrap_or(0);
    (0..count)
        .filter_map(|i| {
            let entry = 6 + i * 16;
            let size = match *ico.get(entry)? {
                0 => 256,
                w => w as u32,
            };
            let (len, at) = (le(entry + 8, 4)?, le(entry + 12, 4)?);
            Some((size, ico.get(at..at.checked_add(len)?)?))
        })
        .collect()
}
