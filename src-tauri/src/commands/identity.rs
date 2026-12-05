//! The commands of a saved connection's client certificate held in memory
//! (RULES.md D85, R-SEC-1): one imported from files into the keychain, by
//! the platform's dialog (D34), forgotten, and what it says. The webview is
//! told a certificate's subject and when it holds, never its key.

// `tauri::command`'s expansion of an async command holds an `unreachable!`
// of its own, which no code here writes.
#![allow(clippy::unreachable, reason = "tauri::command's expansion of an async command")]

use std::sync::Arc;

use tauri::{AppHandle, Runtime, State};
use tauri_plugin_dialog::DialogExt;
use turborel_studio_core::connections::identity::{self, IdentitySource, IdentityView};
use turborel_studio_core::error::{Result, StudioError};

use crate::commands::catalog::{MAX_NAME_CHARS, bounded};
use crate::state::Studio;

/// The kinds of file a certificate chain or a key is chosen of.
const PEM_FILES: [&str; 4] = ["pem", "crt", "cer", "key"];

/// The path of the file the platform's dialog chooses, titled `title`, or
/// none if it is closed.
fn chosen<R: Runtime>(app: &AppHandle<R>, title: &str) -> Result<Option<std::path::PathBuf>> {
    let Some(chosen) = app.dialog().file().set_title(title).add_filter("PEM", &PEM_FILES).blocking_pick_file() else { return Ok(None) };
    chosen.into_path().map(Some).map_err(|e| StudioError::misuse(format!("[DESIGN] the path chosen is not a file's: {e}")))
}

/// Imports into the keychain, as saved connection `id`'s client identity,
/// the certificate chain and then the key the platform's dialogs choose,
/// checked to be one identity: what it says, or none if a dialog is closed.
#[tauri::command]
pub(crate) async fn import_client_identity<R: Runtime>(
    app: AppHandle<R>,
    studio: State<'_, Studio>,
    id: String,
) -> Result<Option<IdentityView>> {
    bounded("a connection", &id, MAX_NAME_CHARS)?;
    let saved = Arc::clone(&studio.saved);
    tauri::async_runtime::spawn_blocking(move || {
        saved.get(&id)?;
        let Some(certificate) = chosen(&app, "Client Certificate")? else { return Ok(None) };
        let Some(key) = chosen(&app, "Client Key")? else { return Ok(None) };
        let (pem, view) = identity::imported(&certificate, &key)?;
        saved.keep_identity(&id, Some(&pem))?;
        Ok(Some(view))
    })
    .await
    .map_err(|e| StudioError::misuse(format!("[DESIGN] the request did not finish: {e}")))?
}

/// Forgets the client identity the keychain keeps of saved connection `id`.
#[tauri::command]
pub(crate) async fn forget_client_identity(studio: State<'_, Studio>, id: String) -> Result<()> {
    bounded("a connection", &id, MAX_NAME_CHARS)?;
    let saved = Arc::clone(&studio.saved);
    tauri::async_runtime::spawn_blocking(move || saved.keep_identity(&id, None))
        .await
        .map_err(|e| StudioError::misuse(format!("[DESIGN] the request did not finish: {e}")))?
}

/// What the client certificate of saved connection `id` says: the one the
/// keychain keeps, or the one its credential helper last gave; none if it
/// has none held in memory, or its helper has given none yet.
#[tauri::command]
pub(crate) async fn client_identity(studio: State<'_, Studio>, id: String) -> Result<Option<IdentityView>> {
    bounded("a connection", &id, MAX_NAME_CHARS)?;
    let (saved, helpers) = (Arc::clone(&studio.saved), Arc::clone(&studio.helpers));
    tauri::async_runtime::spawn_blocking(move || match saved.get(&id)?.identity {
        None => Ok(None),
        Some(IdentitySource::Helper { command }) => Ok(helpers.view(&command)),
        Some(IdentitySource::Keychain) => match saved.identity(&id)? {
            None => Ok(None),
            Some(pem) => Ok(Some(IdentityView::from(identity::of_pem(&pem)?.certificate()))),
        },
    })
    .await
    .map_err(|e| StudioError::misuse(format!("[DESIGN] the request did not finish: {e}")))?
}
