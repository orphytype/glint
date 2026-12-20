//! The look: black and white, with one accent used in very small amounts. Two themes share one
//! set of tokens; `light()` says which is showing, and every colour below follows it. Colours
//! are authored as sRGB and converted once to RUNE's linear `Color`.
//!
//! Type: bundled families, the same on every machine. Onest, a clean grotesque, sets
//! the whole interface, titles included. Cormorant, a high-contrast display serif at weight 500,
//! is kept for two things: the lyrics, and the names of the waves (My Wave on Home, the moods).
//! Its letters are small for their size, so its sizes run about a quarter above the sans.

use std::sync::atomic::{AtomicBool, Ordering};

use rune::color::{Color, srgb_decode};
use rune::{Family, TextStyle};

pub fn rgb(hex: u32) -> Color {
    Color { r: srgb_decode(((hex >> 16) & 255) as f32 / 255.0), g: srgb_decode(((hex >> 8) & 255) as f32 / 255.0), b: srgb_decode((hex & 255) as f32 / 255.0), a: 1.0 }
}

/// Signature crimson red for liked hearts across the entire app.
pub fn like_red() -> Color {
    rgb(0xff385c)
}

pub fn rgba(hex: u32, a: f32) -> Color {
    rgb(hex).alpha(a)
}

/// Scale an existing colour's alpha channel by `factor` (0..=1) instead of replacing it.
pub fn fade(c: Color, factor: f32) -> Color {
    c.alpha(c.a * factor.clamp(0.0, 1.0))
}

/// Floats in 0..1, sRGB.
pub fn srgb(c: [f32; 3]) -> Color {
    Color { r: srgb_decode(c[0].clamp(0.0, 1.0)), g: srgb_decode(c[1].clamp(0.0, 1.0)), b: srgb_decode(c[2].clamp(0.0, 1.0)), a: 1.0 }
}

pub fn hex_to_f3(hex: u32) -> [f32; 3] {
    [((hex >> 16) & 255) as f32 / 255.0, ((hex >> 8) & 255) as f32 / 255.0, (hex & 255) as f32 / 255.0]
}

// ---- the two themes ----------------------------------------------------------------------------

static LIGHT: AtomicBool = AtomicBool::new(false);

pub fn set_light(on: bool) {
    LIGHT.store(on, Ordering::Relaxed);
}

pub fn light() -> bool {
    LIGHT.load(Ordering::Relaxed)
}

const DARK_CHROME: u32 = 0x050507;
const DARK_CANVAS: u32 = 0x0c0d11;
const DARK_INK: u32 = 0xffffff;
const LIGHT_CHROME: u32 = 0xededf0;
const LIGHT_CANVAS: u32 = 0xffffff;
const LIGHT_INK: u32 = 0x161618;

/// The page colour, as sRGB floats (the shaders want it that way).
pub fn canvas() -> [f32; 3] {
    hex_to_f3(if light() { LIGHT_CANVAS } else { DARK_CANVAS })
}

/// Outer L-frame chrome (left sidebar and top header) behind the rounded main content stage.
pub fn chrome_bg() -> Color {
    rgb(if light() { LIGHT_CHROME } else { DARK_CHROME })
}

/// The text colour, as sRGB floats.
pub fn ink() -> [f32; 3] {
    hex_to_f3(if light() { LIGHT_INK } else { DARK_INK })
}

fn ink_hex() -> u32 {
    if light() { LIGHT_INK } else { DARK_INK }
}

/// The page.
pub fn bg() -> Color {
    rgb(if light() { LIGHT_CANVAS } else { DARK_CANVAS })
}

pub fn text() -> Color {
    rgba(ink_hex(), 0.96)
}
/// Secondary text: what the first line is about, in a quieter voice.
pub fn text2() -> Color {
    rgba(ink_hex(), if light() { 0.58 } else { 0.56 })
}
/// Tertiary: labels, timestamps, placeholders.
pub fn text3() -> Color {
    rgba(ink_hex(), if light() { 0.38 } else { 0.36 })
}
/// The ink at strength `a`: the one tint behind buttons, rows and cards.
pub fn veil(a: f32) -> Color {
    rgba(ink_hex(), a)
}
pub fn hairline() -> Color {
    if light() { rgba(0x000000, 0.075) } else { rgba(0xffffff, 0.09) }
}
/// Solid fallback surface for popups that cannot blur.
pub fn pop() -> Color {
    rgb(if light() { 0xfafafc } else { 0x101114 })
}
/// Soft translucent fill for borderless controls, pills, fields, and badges.
pub fn glass_fill() -> Color {
    if light() { rgba(0x000000, 0.055) } else { rgba(0xffffff, 0.07) }
}
/// Crisp specular hairline border for frosted glass overlays.
pub fn glass_border() -> Color {
    if light() { rgba(0x000000, 0.08) } else { rgba(0xffffff, 0.12) }
}
/// Stronger specular border for active, selected, or primary glass overlays.
pub fn glass_border_strong() -> Color {
    if light() { rgba(0x000000, 0.13) } else { rgba(0xffffff, 0.20) }
}
/// Subtle hover illumination for controls.
pub fn glass_hover() -> Color {
    if light() { rgba(0x000000, 0.085) } else { rgba(0xffffff, 0.11) }
}
/// Pressed illumination for controls.
pub fn glass_press() -> Color {
    if light() { rgba(0x000000, 0.125) } else { rgba(0xffffff, 0.16) }
}
/// Dense matte surface fill for sheets, dialogs, and modals.
pub fn sheet_fill(alpha: f32) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    if light() { rgba(0xf7f7fa, 0.98 * a) } else { rgba(0x16171d, 0.98 * a) }
}
/// Hairline rim for sheets and modals.
pub fn sheet_border(alpha: f32) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    if light() { rgba(0x000000, 0.08 * a) } else { rgba(0xffffff, 0.10 * a) }
}
/// Frosted glass tint for popovers, context menus, and the volume capsule.
pub fn menu_fill(alpha: f32) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    if light() { rgba(0xf8f8fb, 0.84 * a) } else { rgba(0x111216, 0.74 * a) }
}
/// Hairline rim for frosted popovers and context menus.
pub fn menu_border(alpha: f32) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    if light() { rgba(0x000000, 0.095 * a) } else { rgba(0xffffff, 0.155 * a) }
}
/// Translucent fill for grouped blocks inside sheets and settings.
pub fn block_fill() -> Color {
    if light() { rgba(0x000000, 0.035) } else { rgba(0xffffff, 0.045) }
}
/// Raised surface fill for active option rows inside sheets and dialogs.
pub fn block_raised() -> Color {
    if light() { rgba(0x000000, 0.065) } else { rgba(0xffffff, 0.095) }
}
/// Hairline divider inside grouped content blocks and menus.
pub fn block_sep() -> Color {
    if light() { rgba(0x000000, 0.065) } else { rgba(0xffffff, 0.075) }
}
/// Circular/pill dark frosted chip fill for close, back, and floating utility actions.
pub fn chip_fill(alpha: f32) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    if light() { rgba(0xffffff, 0.78 * a) } else { rgba(0x0c0d11, 0.66 * a) }
}
/// Hover fill for circular/pill frosted chips.
pub fn chip_hover() -> Color {
    if light() { rgba(0xffffff, 0.92) } else { rgba(0x181a22, 0.78) }
}
/// Border for circular/pill frosted chips.
pub fn chip_border(alpha: f32) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    if light() { rgba(0x000000, 0.09 * a) } else { rgba(0xffffff, 0.13 * a) }
}
/// Dimming scrim behind modals and bottom sheets.
pub fn scrim(alpha: f32) -> Color {
    let a = alpha.clamp(0.0, 1.0);
    rgba(0x000000, (if light() { 0.24 } else { 0.54 }) * a)
}
/// A solid that stands out from the page: the primary button's fill.
pub fn solid() -> Color {
    rgb(ink_hex())
}
/// Text on a `solid()`.
pub fn on_solid() -> Color {
    rgb(if light() { 0xffffff } else { 0x0a0b0e })
}

// ---- the accent --------------------------------------------------------------------------------

/// Pickable accents. Index 0 follows the cover art; the last is the ink itself, for no colour at all.
pub const ACCENTS: [(&str, u32); 6] = [("adaptive", 0x3d6bff), ("blue", 0x3d6bff), ("lime", 0xc4f02e), ("red", 0xff4a35), ("amber", 0xffb02e), ("mono", 0xeeeeec)];

/// The accent as sRGB floats: `adaptive` is the cover's colour; the last entry is the text colour.
/// Enforces legible text contrast on both light and dark surfaces (falling back to page ink for
/// monochrome dark/grey covers so playing track titles never fade into washed-out grey).
pub fn accent_srgb(index: usize, adaptive: [f32; 3]) -> [f32; 3] {
    let index = index.min(ACCENTS.len() - 1);
    if index == ACCENTS.len() - 1 {
        return ink();
    }
    let c = if index == 0 { adaptive } else { hex_to_f3(ACCENTS[index].1) };
    let hi = c[0].max(c[1]).max(c[2]);
    let lo = c[0].min(c[1]).min(c[2]);
    let chroma = hi - lo;
    let luma = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    if light() {
        if chroma < 0.14 {
            return ink();
        }
        let scale = if luma > 0.42 { 0.42 / luma } else { 0.86 };
        [(c[0] * scale).clamp(0.0, 1.0), (c[1] * scale).clamp(0.0, 1.0), (c[2] * scale).clamp(0.0, 1.0)]
    } else {
        if chroma < 0.12 && luma < 0.78 {
            return ink();
        }
        if luma < 0.48 {
            let mix = ((0.54 - luma) / (1.0 - luma).max(0.01)).clamp(0.0, 0.72);
            [c[0] + (1.0 - c[0]) * mix, c[1] + (1.0 - c[1]) * mix, c[2] + (1.0 - c[2]) * mix]
        } else {
            c
        }
    }
}

/// What a view needs to colour itself this frame.
#[derive(Clone, Copy, Debug)]
pub struct Pal {
    pub accent: Color,
}

impl Pal {
    pub fn new(accent_srgb: [f32; 3]) -> Pal {
        Pal { accent: srgb(accent_srgb) }
    }
}

// ---- type --------------------------------------------------------------------------------------

pub const SANS: Family = Family::Named("Onest");
pub const DISPLAY: Family = Family::Named("Cormorant");

/// Cormorant's weight wherever it is used.
const SERIF_W: f32 = 500.0;

/// The display face at `size` points: its line `lh` points, tracking a little tighter as it grows.
const fn display(size: f32, lh: f32) -> TextStyle {
    TextStyle::new(size, SERIF_W).family(DISPLAY).tracking(-size * 0.008).lh(lh)
}

// Sizes, tracking and line heights are in points.

/// The name at the head of a release, a playlist or an artist: the sans, tight and balanced, and a
/// size smaller for a narrow window.
pub const RELEASE: TextStyle = TextStyle::new(32.0, 700.0).family(SANS).tracking(-0.75).lh(37.0);
pub const RELEASE_S: TextStyle = TextStyle::new(25.0, 700.0).family(SANS).tracking(-0.5).lh(30.0);
/// Who made it, under that name.
pub const BYLINE_M: TextStyle = TextStyle::new(14.5, 450.0).family(SANS).lh(20.0);
/// A pane's or a dialog's title.
pub const H1: TextStyle = TextStyle::new(17.5, 600.0).family(SANS).tracking(-0.2).lh(23.0);
/// A section's name over its row of cards or list.
pub const SECTION: TextStyle = TextStyle::new(17.5, 600.0).family(SANS).tracking(-0.2).lh(23.0);
/// A track's name where it stands alone (the player).
pub const H2: TextStyle = TextStyle::new(16.0, 600.0).family(SANS).tracking(-0.1).lh(22.0);
/// A track's name in the bar.
pub const H3: TextStyle = TextStyle::new(14.0, 600.0).family(SANS).lh(19.0);
pub const BODY: TextStyle = TextStyle::new(14.0, 400.0).family(SANS).lh(20.0);
pub const BODY_M: TextStyle = TextStyle::new(14.0, 500.0).family(SANS).lh(20.0);
pub const SMALL: TextStyle = TextStyle::new(12.5, 400.0).family(SANS).lh(17.0);
/// A card's name under its cover, and the artists under that: a size down from the list, and
/// lighter, so a row of covers reads as pictures first.
/// The line under a title, and longer reading (an artist's story).
pub const LEAD: TextStyle = TextStyle::new(15.5, 400.0).family(SANS).lh(24.0);
/// Section labels and tags: small, medium, in sentence case.
pub const LABEL: TextStyle = TextStyle::new(12.0, 500.0).family(SANS).tracking(0.1).lh(16.0);
/// Times, counts and other numbers: the interface face with figures of one width, so a column of
/// them lines up.
pub const TIME: TextStyle = TextStyle::new(12.5, 450.0).family(SANS).lh(16.0).features("'tnum' 1");
pub const MONO: TextStyle = TextStyle::new(12.0, 450.0).family(SANS).tracking(0.2).lh(16.0).features("'tnum' 1");
/// The words on a button.
pub const BTN: TextStyle = TextStyle::new(14.0, 500.0).family(SANS).lh(20.0);
/// The sung line in the three sizes Settings offers: large, medium, small. The smallest is also
/// what a narrow panel takes for the small one.
pub const LYRIC: TextStyle = display(48.0, 55.0);
pub const LYRIC_S: TextStyle = display(42.0, 48.0);
pub const LYRIC_XS: TextStyle = display(35.0, 40.0);
/// A line in the details card's lyrics.
pub const LYRIC_CARD: TextStyle = display(26.0, 32.0);
/// `style` (one of the lyric styles above, sized for Cormorant) in the face picked for the lyrics
/// (`LyricLook::font`): 0 Commissioner, 1 Onest (default), 2 Cormorant. The sans faces have
/// bigger letters for their size, so they are set smaller to stand as tall, and upright.
pub fn lyric_face(style: TextStyle, font: u8) -> TextStyle {
    let mut t = style;
    match font {
        2 => {}
        1 => {
            t.family = SANS;
            t.size *= 0.80;
            t.weight = 600.0;
            t.tracking = -t.size * 0.02;
            t.line_height *= 0.92;
            t.italic = false;
        }
        _ => {
            t.family = Family::Named("Commissioner");
            t.size *= 0.80;
            t.weight = 600.0;
            t.tracking = -t.size * 0.015;
            t.line_height *= 0.92;
            t.italic = false;
        }
    }
    t
}

/// What is sung behind the line, in the display italic.
pub const ASIDE: TextStyle = TextStyle::new(21.0, SERIF_W).family(DISPLAY).lh(26.0);

// ---- motion ------------------------------------------------------------------------------------

/// The spring for panels, docks and toasts that arrive and leave: a little slower than the default
/// state change, so they settle instead of snapping into place.
pub const SOFT: rune::SpringPair = rune_motion::tokens::pair::REFLOW;

/// The cover flying between the bar/Home and the open player: matched to `Pop::glide` open/close.
pub const FLIGHT: rune::Spring = rune::Spring::new(0.32, 0.0);
pub const FLIGHT_CLOSE: rune::Spring = rune::Spring::new(0.28, 0.0);

/// The player's column sliding aside when the lyrics or the queue open, and back.
pub const SLIDE: rune::Spring = rune::Spring::new(0.30, 0.0);

/// How a page (and each block of it) comes in: crisp settle without bounce, fast exit.
pub const PAGE_IN: rune::SpringPair = rune::SpringPair::new(rune::Spring::new(0.24, 0.0), rune::Spring::new(0.12, 0.0));
/// The playing track changing: the new cover and lines fade in quickly while the old ones fade
/// out a little slower, so the swap never dips to an empty frame.
pub const SWAP: rune::SpringPair = rune::SpringPair::new(rune::Spring::new(0.20, 0.0), rune::Spring::new(0.28, 0.0));
/// A playing track's title and artists changing: the old line clears out of the way fast, so the
/// two never read on top of each other, and the new one settles in.
pub const ROLL: rune::SpringPair = rune::SpringPair::new(rune::Spring::new(0.24, 0.0), rune::Spring::new(0.10, 0.0));
pub const RISE: rune::SpringPair = rune::SpringPair::new(rune::Spring::new(0.22, 0.0), rune::Spring::new(0.12, 0.0));
