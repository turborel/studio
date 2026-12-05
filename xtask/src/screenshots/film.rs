//! The animations of the screenshots (RULES.md D60): frames of the window
//! taken as a scene changes it, and the pointer drawn on them, as the
//! window's screenshots hold none. The page notes each element a scene
//! clicks, double-clicks, opens a menu of or passes over, by whatever
//! path the scene took; each frame takes those notes, and the animation
//! shows the pointer moving to each over the frame before, a ring where
//! it clicks, then the frame with the pointer where it stopped.

use crate::error::Result;
use crate::images::{Pixels, crop, write_gif};
use crate::pointer::{draw_arrow, draw_ring};
use crate::screenshots::scene::Scene;

/// The page's notes of the pointer, defined once and kept as the page is:
/// where it is, in the screenshot's pixels, and each move and click since
/// the last frame took them. An event of the person's, as the driver's
/// click is, is placed where it happened; one a script raised, of no
/// place, at its element, a little in from its left as a person aims.
pub const POINTER: &str = r"
if (!window.studioPointerOn) {
  window.studioPointerOn = true;
  window.studioPointerEvents = [];
  window.studioPoint = (element, kind, event) => {
    if (!(element instanceof Element)) { return; }
    const r = element.getBoundingClientRect();
    const placed = event && (event.clientX || event.clientY);
    const x = placed ? event.clientX : r.left + Math.min(r.width / 2, 40);
    const y = placed ? event.clientY : r.top + r.height / 2;
    const d = window.devicePixelRatio || 1;
    const at = [Math.round(x * d), Math.round(y * d)];
    window.studioPointerAt = at;
    window.studioPointerEvents.push([at[0], at[1], kind]);
    if (window.studioPointerEvents.length > 32) { window.studioPointerEvents.shift(); }
  };
  for (const name of ['click', 'dblclick', 'contextmenu']) {
    document.addEventListener(name, (e) => window.studioPoint(e.target, 'click', e), true);
  }
  document.addEventListener('mouseover', (e) => { if (e.isTrusted) { window.studioPoint(e.target, 'move', e); } }, true);
}
window.studioTakePointer = () => {
  const taken = {at: window.studioPointerAt ?? null, events: window.studioPointerEvents ?? []};
  window.studioPointerEvents = [];
  return taken;
};
";

/// The frames of a move, each shown this many hundredths of a second.
const MOVE_HUNDREDTHS: u16 = 3;
/// How many frames a move takes.
const MOVE_STEPS: i64 = 6;
/// A click's rings, growing, each shown this many hundredths of a second.
const RING_HUNDREDTHS: u16 = 6;
/// The radii of a click's rings, in pixels.
const RING_RADII: [u32; 2] = [10, 18];
/// The most events a frame shows before it, its last, so an animation
/// stays short and within its bytes.
const MOST_EVENTS: usize = 6;

/// One thing the pointer did: where, and whether it clicked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Event {
    /// Where, in the window's pixels.
    pub at: (i64, i64),
    /// Whether it clicked there, or only passed over.
    pub click: bool,
}

/// A frame of the window, and what the pointer did before it was taken.
#[derive(Debug, Clone)]
pub struct Taken {
    /// The window, as it was taken.
    pub pixels: Pixels,
    /// How long it is shown.
    pub hundredths: u16,
    /// Where the pointer was, if the page knew.
    pub at: Option<(i64, i64)>,
    /// What it did since the frame before.
    pub events: Vec<Event>,
}

/// Frames of the window, made a GIF of a part of it.
pub struct Film<'f, 's> {
    scene: &'f Scene<'s>,
    area: Option<(u32, u32, u32, u32)>,
    frames: Vec<Taken>,
}

/// A point of the page's notes, `[x, y]`.
fn point(value: &serde_json::Value) -> Option<(i64, i64)> {
    Some((value.get(0)?.as_i64()?, value.get(1)?.as_i64()?))
}

impl<'f, 's> Film<'f, 's> {
    /// A film of `scene`'s window, of its part `area` if it is known as
    /// the film begins; the page's notes of the pointer begun, if not yet.
    pub fn new(scene: &'f Scene<'s>, area: Option<(u32, u32, u32, u32)>) -> Self {
        let _ = scene.helpers(); // A page that cannot take them shows no pointer, and the check of the manual says so.
        Film { scene, area, frames: Vec::new() }
    }

    /// Adds the window as it is now, shown for `hundredths` of a second,
    /// with what the pointer did since the frame before.
    pub fn frame(&mut self, hundredths: u16) -> Result<()> {
        // The notes are of a page drawn anew lost, and begun again.
        self.scene.helpers()?;
        let taken = self.scene.session.script("return window.studioTakePointer();")?;
        let events = taken.get("events").and_then(serde_json::Value::as_array).map_or_else(Vec::new, |events| {
            let events = events.iter().filter_map(|e| Some(Event { at: point(e)?, click: e.get(2)?.as_str()? == "click" }));
            events.collect()
        });
        let at = taken.get("at").and_then(point);
        let pixels = self.scene.shot()?;
        self.frames.push(Taken { pixels, hundredths, at, events });
        Ok(())
    }

    /// Writes the frames, each its part `area` or the one the film was
    /// begun with, the pointer drawn on them, as the animation `name` of
    /// the scene's theme.
    pub fn write(&self, name: &str, area: Option<(u32, u32, u32, u32)>) -> Result<()> {
        write_gif(&drawn(&self.frames, area.or(self.area)), &self.scene.path(name, "gif"))
    }
}

/// `image`, its part `area` if one is given, with the pointer at `at`,
/// of the window's pixels, and a click's ring of `ring` if one is.
fn with_pointer(image: &Pixels, area: Option<(u32, u32, u32, u32)>, at: (i64, i64), ring: Option<u32>) -> Pixels {
    let (mut out, (x, y)) = match area {
        Some(area) => (crop(image, area), (i64::from(area.0), i64::from(area.1))),
        None => (image.clone(), (0, 0)),
    };
    let at = (at.0.saturating_sub(x), at.1.saturating_sub(y));
    if let Some(radius) = ring {
        draw_ring(&mut out, at, radius);
    }
    draw_arrow(&mut out, at);
    out
}

/// Where the pointer rests before the first frame: where the page last
/// placed it, or else the middle of what the animation shows.
fn resting(frames: &[Taken], area: Option<(u32, u32, u32, u32)>) -> (i64, i64) {
    let (x, y, w, h) = area.or_else(|| frames.first().map(|f| (0, 0, f.pixels.width, f.pixels.height))).unwrap_or_default();
    let half = |v: u32| v.checked_div(2).unwrap_or(0);
    let middle = (i64::from(x.saturating_add(half(w))), i64::from(y.saturating_add(half(h))));
    frames.iter().find_map(|f| f.at).unwrap_or(middle)
}

/// The pointer's way from `from` to `event`, over `behind`, its part
/// `area`, added to `out`: its move, and a click's rings where it clicked.
fn lead_in(behind: &Pixels, area: Option<(u32, u32, u32, u32)>, from: (i64, i64), event: Event, out: &mut Vec<(Pixels, u16)>) {
    for step in 1..=MOVE_STEPS {
        let along = |a: i64, b: i64| a.saturating_add(b.saturating_sub(a).saturating_mul(step).checked_div(MOVE_STEPS).unwrap_or(0));
        out.push((with_pointer(behind, area, (along(from.0, event.at.0), along(from.1, event.at.1)), None), MOVE_HUNDREDTHS));
    }
    if event.click {
        out.extend(RING_RADII.iter().map(|r| (with_pointer(behind, area, event.at, Some(*r)), RING_HUNDREDTHS)));
    }
}

/// The frames of `taken`, each its part `area`, the pointer drawn: before
/// each but the first, the pointer moving over the frame before to each
/// event in turn, a click's rings where it clicked; then the frame, the
/// pointer where it stopped.
pub fn drawn(taken: &[Taken], area: Option<(u32, u32, u32, u32)>) -> Vec<(Pixels, u16)> {
    let mut at = resting(taken, area);
    let mut out = Vec::new();
    let mut before: Option<&Pixels> = None;
    for frame in taken {
        if let Some(behind) = before {
            for event in frame.events.iter().skip(frame.events.len().saturating_sub(MOST_EVENTS)) {
                lead_in(behind, area, at, *event, &mut out);
                at = event.at;
            }
        }
        at = frame.events.last().map(|e| e.at).or(frame.at).unwrap_or(at);
        out.push((with_pointer(&frame.pixels, area, at, None), frame.hundredths));
        before = Some(&frame.pixels);
    }
    out
}

#[cfg(test)]
mod tests;
