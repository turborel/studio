//! Whether the window is shown (RULES.md D81): told the webview as the
//! platform minimises, hides, restores or focuses it, so what Studio reads
//! of a server on a timer, as watches (D80) and activity (D76) do, reads
//! less while no one can see it. The page's own visibility misses a
//! window minimised on some platforms; the window's state does not.

use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, RunEvent, Runtime, WindowEvent};
use turborel_studio_core::events::Event;

use crate::state::{EVENT, Studio};

/// The event that tells whether the window is shown now, if that changed
/// since `last`, which it then holds.
pub(crate) fn changed(last: &Mutex<bool>, shown: bool) -> Option<Event> {
    let mut held = last.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if *held == shown {
        return None;
    }
    *held = shown;
    Some(Event::Window { shown })
}

/// Tells the webview whether the main window is shown, as a window event
/// that may change it comes: a resize, which minimising and restoring
/// are on most platforms, and a change of focus, which they are on the
/// others.
pub(crate) fn told<R: Runtime>(app: &AppHandle<R>, event: &RunEvent) {
    if matches!(event, RunEvent::WindowEvent { event: WindowEvent::Resized(_) | WindowEvent::Focused(_), .. }) {
        read(app);
    }
}

/// Reads whether the main window is shown, visible and not minimised, and
/// tells the webview if that changed.
pub(crate) fn read<R: Runtime>(app: &AppHandle<R>) {
    let Some(window) = app.get_webview_window("main") else { return };
    // A state the platform cannot tell is taken as shown, so nothing waits on it.
    let shown = window.is_visible().unwrap_or(true) && !window.is_minimized().unwrap_or(false);
    if let Some(studio) = app.try_state::<Studio>()
        && let Some(event) = changed(&studio.shown, shown)
    {
        let _ = app.emit(EVENT, event); // A window gone is told nothing.
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use turborel_studio_core::events::Event;

    use super::changed;

    /// [DESIGN] D81: the window is told it is hidden once as it is
    /// minimised, and shown once as it is restored, each only as it
    /// changes.
    #[test]
    fn a_change_of_being_shown_is_told_once() {
        let last = Mutex::new(true);
        assert_eq!(changed(&last, true), None);
        assert_eq!(changed(&last, false), Some(Event::Window { shown: false }));
        assert_eq!(changed(&last, false), None);
        assert_eq!(changed(&last, true), Some(Event::Window { shown: true }));
    }
}
