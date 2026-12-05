//! The pointer drawn on an animation's frames (RULES.md D60).

use super::{Event, Taken, drawn};
use crate::images::Pixels;
use crate::pointer::shows_arrow;

/// A plain frame of `colour`, 120 by 100.
fn frame(colour: u8) -> Pixels {
    Pixels { width: 120, height: 100, rgba: [colour, colour, colour, 0xFF].repeat(12000) }
}

/// A frame taken of `colour`, of `events`, the page placing the pointer at `at`.
fn taken(colour: u8, at: Option<(i64, i64)>, events: Vec<Event>) -> Taken {
    Taken { pixels: frame(colour), hundredths: 50, at, events }
}

/// [DESIGN] D60: every frame shows the pointer; one with a click before
/// it is led by the pointer's move over the frame before and the click's
/// rings, then shown for its own time.
#[test]
fn a_click_is_moved_to_and_ringed() {
    let click = Event { at: (70, 50), click: true };
    let frames = drawn(&[taken(0xFF, Some((10, 10)), Vec::new()), taken(0x20, Some((70, 50)), vec![click])], None);
    // The first, the move's six, the click's two rings, and the second.
    assert_eq!(frames.len(), 10);
    assert!(frames.iter().all(|(f, _)| shows_arrow(f)));
    assert_eq!(frames.last().unwrap().1, 50);
    // The move and the rings are drawn over the frame before.
    assert!(frames[1..9].iter().all(|(f, _)| f.rgba.get(..4) == Some(&[0xFF, 0xFF, 0xFF, 0xFF][..])));
    let copper = |f: &Pixels| f.rgba.chunks(4).any(|p| p == [0xC2, 0x6B, 0x47, 0xFF]);
    assert!(frames[7..9].iter().all(|(f, _)| copper(f)));
    assert!(!copper(&frames.last().unwrap().0));
}

/// [DESIGN] D60: a pass over an element moves the pointer with no ring,
/// and a film the page placed no pointer in shows it at the middle of
/// what it shows, of the part cropped.
#[test]
fn a_move_has_no_ring_and_a_film_of_no_place_rests_in_the_middle() {
    let pass = Event { at: (60, 40), click: false };
    let frames = drawn(&[taken(0xFF, None, Vec::new()), taken(0xFF, None, vec![pass])], Some((10, 10, 100, 80)));
    assert_eq!(frames.len(), 8);
    assert!(frames.iter().all(|(f, _)| (f.width, f.height) == (100, 80) && shows_arrow(f)));
    assert!(!frames.iter().any(|(f, _)| f.rgba.chunks(4).any(|p| p == [0xC2, 0x6B, 0x47, 0xFF])));
}
