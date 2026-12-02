//! Links of Studio's scheme, `turborel-studio` (RULES.md D66, D75),
//! registered by the deep-link plug-in: an invitation's or a connection's.
//! Each link the platform opens Studio by is read by the backend, kept
//! until the window takes it, and told the window, which opens the join
//! dialog filled in, or a connection's confirmation. Nothing joins or
//! connects until the user says; a connection's link is refused where the
//! managed policy turns connection links off (D84).

use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_deep_link::DeepLinkExt;
use turborel_studio_core::events::Event;
use turborel_studio_core::links::opened_under;
use turborel_studio_core::policy;

use crate::state::{EVENT, Studio};

/// Brings the main window forward, as a link opened while Studio runs.
pub(crate) fn forward<R: Runtime>(app: &AppHandle<R>) {
    if let Some(window) = app.get_webview_window("main") {
        // A window that will not come forward still gets the link.
        let _ = window.unminimize();
        let _ = window.set_focus();
    }
}

/// Takes in the link `url`: read under the managed policy, kept until the
/// window takes it, and told it (RULES.md D84).
pub(crate) fn taken_in<R: Runtime>(app: &AppHandle<R>, url: &str) {
    // Before the state is held, the policy is read again, so no link
    // passes a lock for being early.
    let locks = app.try_state::<Studio>().map_or_else(|| policy::machine().policy, |s| s.connections.policy());
    let opened = opened_under(url, locks);
    if let Some(studio) = app.try_state::<Studio>() {
        *studio.link.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(opened.clone());
    }
    // A window not yet loaded takes the link as it starts.
    let _ = app.emit(EVENT, Event::Link { opened });
    forward(app);
}

/// Listens for the links the platform opens Studio by: the one it was
/// started by, if one, and each after; the scheme registered where the
/// platform registers it as the application runs.
pub(crate) fn listen<R: Runtime>(app: &AppHandle<R>) {
    let links = app.deep_link();
    #[cfg(any(target_os = "linux", windows))]
    {
        // A build not installed, as one run in place, registers it here;
        // where it cannot, links open Studio as the installer registered it.
        let _ = links.register_all();
    }
    if let Ok(Some(urls)) = links.get_current() {
        for url in urls {
            taken_in(app, url.as_str());
        }
    }
    let handle = app.clone();
    links.on_open_url(move |event| {
        for url in event.urls() {
            taken_in(&handle, url.as_str());
        }
    });
}
