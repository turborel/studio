//! The links Studio is opened by (RULES.md D66, D75): the one waiting
//! taken, as a link may open Studio before its window has loaded.
#![allow(clippy::unreachable, reason = "tauri::command's expansion of an async command")]

use tauri::State;
use turborel_studio_core::error::Result;
use turborel_studio_core::links::LinkOpened;

use crate::state::Studio;

/// The link the platform last opened Studio by, an invitation's or a
/// connection's, taken, if one is waiting.
#[tauri::command]
pub(crate) async fn take_link(studio: State<'_, Studio>) -> Result<Option<LinkOpened>> {
    Ok(studio.link.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take())
}
