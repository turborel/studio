//! Activity's commands (RULES.md D76): a connection's recording begun,
//! read each second, shown, saved and ended; a recording opened of a file.
//! Each second is read on the recording's own monitoring connection, so a
//! statement the user runs never waits on it, nor it on one.
#![allow(clippy::unreachable, reason = "tauri::command's expansion of an async command")]

use std::sync::Arc;

use tauri::{AppHandle, Runtime, State};
use tauri_plugin_dialog::DialogExt;
use turborel_studio_core::activity::alerts::Alert;
use turborel_studio_core::activity::heat::Heat;
use turborel_studio_core::activity::probes::Sources;
use turborel_studio_core::activity::recorder::{Detail, Point};
use turborel_studio_core::activity::{Activity, RecordingView, Source};
use turborel_studio_core::error::{Result, StudioError};
use turborel_studio_core::events::ConnectionId;
use turborel_studio_core::policy::Lock;

use super::connections::blocking;
use crate::state::Studio;

/// The longest name of a recording, in bytes, as a saved connection's.
const MAX_NAME_BYTES: usize = 256;

/// `name`, refused if longer than `MAX_NAME_BYTES` or holding a control
/// character (R-SEC-6).
fn named(name: &str) -> Result<String> {
    if name.len() > MAX_NAME_BYTES || name.chars().any(char::is_control) {
        return Err(StudioError::misuse(format!("[DESIGN] a recording's name is at most {MAX_NAME_BYTES} bytes, of no control character")));
    }
    Ok(name.to_owned())
}

/// Now, in milliseconds since 1970, by Studio's clock.
fn now_ms() -> u64 {
    let since = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
    u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
}

/// The activity the application holds.
fn activity(studio: &State<'_, Studio>) -> Arc<Activity> {
    Arc::clone(&studio.activity)
}

/// Begins recording connection `connection`'s activity, or goes on: what
/// its server lets it read.
#[tauri::command]
pub(crate) async fn activity_start(studio: State<'_, Studio>, connection: ConnectionId) -> Result<Sources> {
    let activity = activity(&studio);
    blocking(&studio, move |m| activity.start(m, connection)).await
}

/// Reads connection `connection`'s second now, keeps it and gives its point.
#[tauri::command]
pub(crate) async fn activity_sample(studio: State<'_, Studio>, connection: ConnectionId) -> Result<Point> {
    let activity = activity(&studio);
    blocking(&studio, move |m| activity.sample(m, connection, now_ms())).await
}

/// The recording `source` names, named `name` if a connection's.
#[tauri::command]
pub(crate) async fn activity_view(studio: State<'_, Studio>, source: Source, name: String) -> Result<RecordingView> {
    let (activity, name) = (activity(&studio), named(&name)?);
    blocking(&studio, move |_| activity.view(source, &name)).await
}

/// The sessions and statements behind the second at `at` of `source`.
#[tauri::command]
pub(crate) async fn activity_detail(studio: State<'_, Studio>, source: Source, at: u64) -> Result<Option<Detail<String>>> {
    let activity = activity(&studio);
    blocking(&studio, move |_| activity.detail(source, at)).await
}

/// The hot indexes and tables of `source` read at `at`, or the latest
/// reading before it (RULES.md D78).
#[tauri::command]
pub(crate) async fn activity_heat(studio: State<'_, Studio>, source: Source, at: u64) -> Result<Option<Heat>> {
    let activity = activity(&studio);
    blocking(&studio, move |_| activity.heat(source, at)).await
}

/// The statements of `source` that got slower over the minutes up to `at`
/// (RULES.md D78).
#[tauri::command]
pub(crate) async fn activity_alerts(studio: State<'_, Studio>, source: Source, at: u64) -> Result<Vec<Alert>> {
    let activity = activity(&studio);
    blocking(&studio, move |_| activity.alerts(source, at)).await
}

/// Ends connection `connection`'s recording.
#[tauri::command]
pub(crate) async fn activity_stop(studio: State<'_, Studio>, connection: ConnectionId) -> Result<()> {
    let activity = activity(&studio);
    blocking(&studio, move |m| {
        activity.stop(m, connection);
        Ok(())
    })
    .await
}

/// Saves connection `connection`'s recording, named `name`, to the file the
/// platform's dialog chooses (RULES.md D34): its path, or none.
#[tauri::command]
pub(crate) async fn activity_save<R: Runtime>(
    app: AppHandle<R>,
    studio: State<'_, Studio>,
    connection: ConnectionId,
    name: String,
) -> Result<Option<String>> {
    // A recording is saved only as the managed policy allows, before any dialog opens (RULES.md D84).
    studio.managed.policy.check(Lock::ActivityRecordings, "saving an activity recording")?;
    let (activity, name) = (activity(&studio), named(&name)?);
    blocking(&studio, move |_| {
        let dialog = app.dialog().file().add_filter("Activity recording", &["json"]).set_file_name("activity.json");
        let Some(chosen) = dialog.blocking_save_file() else { return Ok(None) };
        let path = chosen.into_path().map_err(|e| StudioError::misuse(format!("[DESIGN] the path chosen is not a file's: {e}")))?;
        activity.save(connection, &name, &path)?;
        Ok(Some(path.display().to_string()))
    })
    .await
}

/// Opens the recording of the file the platform's dialog chooses (RULES.md
/// D34): it, or none.
#[tauri::command]
pub(crate) async fn activity_open<R: Runtime>(app: AppHandle<R>, studio: State<'_, Studio>) -> Result<Option<RecordingView>> {
    let activity = activity(&studio);
    blocking(&studio, move |_| {
        let Some(chosen) = app.dialog().file().add_filter("Activity recording", &["json"]).blocking_pick_file() else { return Ok(None) };
        let path = chosen.into_path().map_err(|e| StudioError::misuse(format!("[DESIGN] the path chosen is not a file's: {e}")))?;
        activity.open(&path).map(Some)
    })
    .await
}
