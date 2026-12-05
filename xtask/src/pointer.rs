//! The pointer of the manual's animations (RULES.md D60): the window's
//! screenshots hold no pointer of the system's, so each animation is
//! drawn one, an arrow of a dark edge and a light fill, which shows on
//! the light theme and the dark alike, moved to each element a scene
//! clicks or passes over, and a ring of Studio's copper where it clicks;
//! and an animation read back, to find the arrow in one of its frames.

use std::io::Cursor;

use crate::error::{Error, Result};
use crate::images::Pixels;

/// The arrow, row by row, its tip at the top left: `B` its edge, `W` its
/// fill, `.` what is behind it.
const ARROW: [&str; 19] = [
    "B...........",
    "BB..........",
    "BWB.........",
    "BWWB........",
    "BWWWB.......",
    "BWWWWB......",
    "BWWWWWB.....",
    "BWWWWWWB....",
    "BWWWWWWWB...",
    "BWWWWWWWWB..",
    "BWWWWWWWWWB.",
    "BWWWWWWBBBBB",
    "BWWWBWWB....",
    "BWWBBWWB....",
    "BWB..BWWB...",
    "BB...BWWB...",
    "B.....BWWB..",
    "......BWWB..",
    ".......BB...",
];
/// How many of an image's pixels each of the arrow's takes a side, so the
/// pointer is seen in an animation the manual shows narrower than taken.
const SCALE: u32 = 2;
/// The arrow's edge.
const EDGE: [u8; 4] = [0x1B, 0x14, 0x15, 0xFF];
/// The arrow's fill.
const FILL: [u8; 4] = [0xFF, 0xFF, 0xFF, 0xFF];
/// The ring of a click: the copper of Studio's icon, `STUDIO_COPPER` of
/// `ui/theme/tokens.ts` (RULES.md D20), which shows on both themes.
const RING: [u8; 4] = [0xC2, 0x6B, 0x47, 0xFF];
/// How wide a click's ring is drawn, in pixels.
const RING_WIDTH: u32 = 4;
/// A pixel of the arrow's edge, read back, is at most this in each colour.
const EDGE_AT_MOST: u8 = 90;
/// A pixel of the arrow's fill, read back, is at least this in each colour.
const FILL_AT_LEAST: u8 = 170;

/// The arrow's pixels of `kind`, `B` or `W`, each of `SCALE`'s first,
/// from its tip.
fn arrow(kind: u8) -> impl Iterator<Item = (u32, u32)> {
    ARROW.iter().zip(0u32..).flat_map(move |(row, y)| {
        row.bytes().zip(0u32..).filter(move |(c, _)| *c == kind).map(move |(_, x)| (x.saturating_mul(SCALE), y.saturating_mul(SCALE)))
    })
}

/// Paints `colour` on `image`'s pixel at `(x, y)`, if it is within it.
fn paint(image: &mut Pixels, (x, y): (i64, i64), colour: [u8; 4]) {
    let (Ok(x), Ok(y)) = (u32::try_from(x), u32::try_from(y)) else { return };
    if x >= image.width || y >= image.height {
        return;
    }
    let at = u64::from(y).saturating_mul(u64::from(image.width)).saturating_add(u64::from(x)).saturating_mul(4);
    let at = usize::try_from(at).unwrap_or(usize::MAX);
    if let Some(pixel) = image.rgba.get_mut(at..at.saturating_add(4)) {
        pixel.copy_from_slice(&colour);
    }
}

/// Draws the arrow on `image`, its tip at `(x, y)`, which may lie outside
/// it, as the pointer may leave the part an animation shows.
pub fn draw_arrow(image: &mut Pixels, (x, y): (i64, i64)) {
    for (kind, colour) in [(b'B', EDGE), (b'W', FILL)] {
        for (ax, ay) in arrow(kind) {
            for (dx, dy) in (0..SCALE).flat_map(|dx| (0..SCALE).map(move |dy| (dx, dy))) {
                paint(
                    image,
                    (x.saturating_add(i64::from(ax.saturating_add(dx))), y.saturating_add(i64::from(ay.saturating_add(dy)))),
                    colour,
                );
            }
        }
    }
}

/// Draws a click's ring on `image`, of `radius` around `(x, y)`.
pub fn draw_ring(image: &mut Pixels, (x, y): (i64, i64), radius: u32) {
    let outer = i64::from(radius);
    let inner = i64::from(radius.saturating_sub(RING_WIDTH));
    for dy in outer.saturating_neg()..=outer {
        for dx in outer.saturating_neg()..=outer {
            let d = dx.saturating_mul(dx).saturating_add(dy.saturating_mul(dy));
            if d <= outer.saturating_mul(outer) && d > inner.saturating_mul(inner) {
                paint(image, (x.saturating_add(dx), y.saturating_add(dy)), RING);
            }
        }
    }
}

/// The colour of `image`'s pixel at `(x, y)`, within it.
fn pixel(image: &Pixels, x: u32, y: u32) -> Option<&[u8]> {
    let at = u64::from(y).saturating_mul(u64::from(image.width)).saturating_add(u64::from(x)).saturating_mul(4);
    let at = usize::try_from(at).ok()?;
    image.rgba.get(at..at.saturating_add(3))
}

/// Whether the arrow is drawn whole on `image` with its tip at `(x, y)`,
/// its colours as a GIF's palette may have moved them.
fn arrow_at(image: &Pixels, (x, y): (u32, u32)) -> bool {
    let edge = |p: &[u8]| p.iter().all(|c| *c <= EDGE_AT_MOST);
    let fill = |p: &[u8]| p.iter().all(|c| *c >= FILL_AT_LEAST);
    let holds = |kind: u8, test: &dyn Fn(&[u8]) -> bool| {
        arrow(kind).all(|(ax, ay)| pixel(image, x.saturating_add(ax), y.saturating_add(ay)).is_some_and(test))
    };
    holds(b'B', &edge) && holds(b'W', &fill)
}

/// Whether the arrow is drawn whole somewhere on `image`.
pub fn shows_arrow(image: &Pixels) -> bool {
    (0..image.height).any(|y| (0..image.width).any(|x| arrow_at(image, (x, y))))
}

/// The frames of the GIF `bytes`, each drawn over the ones before it as a
/// viewer shows them.
///
/// # Errors
///
/// Bytes that are not a GIF.
pub fn gif_frames(bytes: &[u8]) -> Result<Vec<Pixels>> {
    let failed = |e: gif::DecodingError| Error(format!("the animation cannot be read: {e}"));
    let mut options = gif::DecodeOptions::new();
    options.set_color_output(gif::ColorOutput::RGBA);
    let mut decoder = options.read_info(Cursor::new(bytes)).map_err(failed)?;
    let (width, height) = (u32::from(decoder.width()), u32::from(decoder.height()));
    let size = usize::try_from(u64::from(width).saturating_mul(u64::from(height)).saturating_mul(4)).unwrap_or(0);
    let mut canvas = Pixels { width, height, rgba: vec![0; size] };
    let mut out = Vec::new();
    while let Some(frame) = decoder.read_next_frame().map_err(failed)? {
        let (left, top, w) = (u32::from(frame.left), u32::from(frame.top), u32::from(frame.width));
        for (at, colour) in frame.buffer.chunks(4).enumerate() {
            let at = u32::try_from(at).unwrap_or(u32::MAX);
            let (x, y) = (left.saturating_add(at.checked_rem(w).unwrap_or(0)), top.saturating_add(at.checked_div(w).unwrap_or(0)));
            // A clear pixel leaves the frame before it showing.
            if let [r, g, b, a] = *colour
                && a > 0
            {
                paint(&mut canvas, (i64::from(x), i64::from(y)), [r, g, b, a]);
            }
        }
        out.push(canvas.clone());
    }
    Ok(out)
}

#[cfg(test)]
mod tests;
