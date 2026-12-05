//! The pointer drawn and found again (RULES.md D60).

use super::{draw_arrow, draw_ring, gif_frames, shows_arrow};
use crate::images::{Pixels, write_gif};

/// A plain image of `colour`, `width` by `height`.
fn plain(width: u32, height: u32, colour: [u8; 4]) -> Pixels {
    let pixels = usize::try_from(width.checked_mul(height).unwrap()).unwrap();
    Pixels { width, height, rgba: colour.repeat(pixels) }
}

/// [DESIGN] D60: the pointer is drawn on the light theme's background
/// and the dark's, and found on each; an image of no pointer shows none.
#[test]
fn the_pointer_is_found_on_either_theme() {
    for background in [[0xFF, 0xFF, 0xFF, 0xFF], [0x1B, 0x14, 0x15, 0xFF], [0x80, 0x80, 0x80, 0xFF]] {
        let mut image = plain(80, 60, background);
        assert!(!shows_arrow(&image));
        draw_arrow(&mut image, (30, 10));
        assert!(shows_arrow(&image), "the pointer on {background:?}");
    }
}

/// [DESIGN] D60: a pointer cut by the image's edge is drawn as far as it
/// shows and is not taken for a whole one.
#[test]
fn a_pointer_past_the_edge_is_cut() {
    let mut image = plain(40, 40, [0x80, 0x80, 0x80, 0xFF]);
    draw_arrow(&mut image, (30, 30));
    draw_arrow(&mut image, (-200, -200));
    assert!(!shows_arrow(&image));
    assert!(image.rgba.chunks(4).any(|p| p == [0x1B, 0x14, 0x15, 0xFF]));
}

/// [DESIGN] D60: a click's ring is drawn around its point in Studio's
/// copper, and leaves its middle as it was.
#[test]
fn a_click_is_ringed() {
    let mut image = plain(60, 60, [0xFF, 0xFF, 0xFF, 0xFF]);
    draw_ring(&mut image, (30, 30), 18);
    let at = |x: usize, y: usize| image.rgba[(y * 60 + x) * 4..(y * 60 + x) * 4 + 4].to_vec();
    assert_eq!(at(30, 13), [0xC2, 0x6B, 0x47, 0xFF]);
    assert_eq!(at(30, 30), [0xFF, 0xFF, 0xFF, 0xFF]);
    assert_eq!(at(0, 0), [0xFF, 0xFF, 0xFF, 0xFF]);
}

/// [DESIGN] D60: an animation written with the pointer in a frame is
/// read back, its frames drawn over each other, and the pointer found
/// through the GIF's palette; one of no pointer shows none in any frame.
#[test]
fn the_pointer_is_found_in_an_animation() {
    let dir = std::env::temp_dir().join(format!("studio-pointer-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let mut colourful = plain(90, 70, [0xF6, 0xF4, 0xF4, 0xFF]);
    for (at, p) in colourful.rgba.chunks_mut(4).enumerate() {
        p.copy_from_slice(&[u8::try_from(at % 251).unwrap(), 0x90, 0xC0, 0xFF]);
    }
    let mut pointed = colourful.clone();
    draw_ring(&mut pointed, (40, 30), 10);
    draw_arrow(&mut pointed, (40, 30));
    write_gif(&[(colourful.clone(), 10), (pointed, 10)], &dir.join("pointed.gif")).unwrap();
    write_gif(&[(colourful, 10)], &dir.join("plain.gif")).unwrap();
    let frames = gif_frames(&std::fs::read(dir.join("pointed.gif")).unwrap()).unwrap();
    assert_eq!(frames.len(), 2);
    assert!(!shows_arrow(frames.first().unwrap()));
    assert!(shows_arrow(frames.last().unwrap()));
    let frames = gif_frames(&std::fs::read(dir.join("plain.gif")).unwrap()).unwrap();
    assert!(!frames.iter().any(shows_arrow));
    assert!(gif_frames(b"not a GIF").is_err());
    std::fs::remove_dir_all(&dir).unwrap();
}
