//! The commands of connections and statements (RULES.md D1, D24): each
//! hands its arguments to the connection manager, which validates them
//! (R-SEC-6), on Tauri's pool of blocking threads, so the window never
//! waits on a server.

// `tauri::command`'s expansion of an async command holds an `unreachable!`
// of its own, which no code here writes.
#![allow(clippy::unreachable, reason = "tauri::command's expansion of an async command")]

use std::sync::Arc;

use tauri::State;
use turborel_studio_core::connections::identity;
use turborel_studio_core::connections::manager::{ConnectionManager, Opened, RunAnswer, ThreadInfo};
use turborel_studio_core::connections::outcome::ResultId;
use turborel_studio_core::connections::pages::Page;
use turborel_studio_core::connections::session::SessionState;
use turborel_studio_core::connections::spec::ConnectionSpec;
use turborel_studio_core::connections::values::ValueRead;
use turborel_studio_core::error::{Result, StudioError};
use turborel_studio_core::events::ConnectionId;
use turborel_studio_core::guard::policy::Guards;
use turborel_studio_core::secret::Secret;

use crate::state::Studio;

/// Runs `work` with the manager on a blocking thread, and gives its result.
pub(crate) async fn blocking<T: Send + 'static>(
    studio: &State<'_, Studio>,
    work: impl FnOnce(&ConnectionManager) -> Result<T> + Send + 'static,
) -> Result<T> {
    let manager = Arc::clone(&studio.connections);
    tauri::async_runtime::spawn_blocking(move || work(&manager))
        .await
        .map_err(|e| StudioError::misuse(format!("[DESIGN] the request did not finish: {e}")))?
}

/// The process's environment, as turborel-client reads it.
pub(crate) fn environment(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

/// Opens a connection as `spec` says, proving `password` if given. The
/// password goes one way, from the dialog to the backend, and is never
/// given back (R-SEC-1).
#[tauri::command]
pub(crate) async fn open_connection(
    studio: State<'_, Studio>,
    spec: ConnectionSpec,
    guards: Guards,
    password: Option<String>,
) -> Result<Opened> {
    let password = password.map(Secret::new);
    blocking(&studio, move |m| m.open((&spec, guards), password.as_ref(), environment)).await
}

/// Ends a connection.
#[tauri::command]
pub(crate) async fn close_connection(studio: State<'_, Studio>, connection: ConnectionId) -> Result<()> {
    // Its recording ends with it (RULES.md D76).
    let activity = Arc::clone(&studio.activity);
    blocking(&studio, move |m| {
        activity.stop(m, connection);
        m.close(connection)
    })
    .await
}

/// Connects a connection again, by the settings it was made by: each
/// client identity a credential helper gave that is due asked of it again
/// first, so the connection presents one that holds (RULES.md D85).
#[tauri::command]
pub(crate) async fn reconnect(studio: State<'_, Studio>, connection: ConnectionId) -> Result<SessionState> {
    let helpers = Arc::clone(&studio.helpers);
    blocking(&studio, move |m| {
        let now = identity::unix(std::time::SystemTime::now());
        // A helper that fails leaves its identity as it was; its failure is
        // the one told if the connection then fails too.
        let failed = helpers.renew_due(now, |c| identity::run_helper(c, identity::HELPER_WITHIN));
        m.reconnect(connection).map_err(|e| failed.into_iter().next().unwrap_or(e))
    })
    .await
}

/// Cancels the statement a connection runs.
#[tauri::command]
pub(crate) async fn cancel_statement(studio: State<'_, Studio>, connection: ConnectionId) -> Result<()> {
    blocking(&studio, move |m| m.cancel(connection)).await
}

/// Runs a statement through its connection's guards: one they ask about
/// runs only once `confirmed` (RULES.md D29); its dynamic parameters given
/// `values`, as text or null, if it has any (D36).
#[tauri::command]
pub(crate) async fn run_statement(
    studio: State<'_, Studio>,
    connection: ConnectionId,
    sql: String,
    confirmed: bool,
    values: Option<Vec<Option<String>>>,
) -> Result<RunAnswer> {
    blocking(&studio, move |m| m.run_with(connection, (&sql, &values.unwrap_or_default()), confirmed)).await
}

/// Runs a watched query (RULES.md D80) through its connection's guards,
/// never confirmed: refused unless it is one query that reads, before it
/// reaches the worker; its dynamic parameters given `values`.
#[tauri::command]
pub(crate) async fn run_watched(
    studio: State<'_, Studio>,
    connection: ConnectionId,
    sql: String,
    values: Option<Vec<Option<String>>>,
) -> Result<RunAnswer> {
    blocking(&studio, move |m| m.run_watched(connection, (&sql, &values.unwrap_or_default()))).await
}

/// Rows of a result.
#[tauri::command]
pub(crate) async fn fetch_rows(
    studio: State<'_, Studio>,
    connection: ConnectionId,
    result: ResultId,
    from: u64,
    count: u32,
) -> Result<Page> {
    blocking(&studio, move |m| m.rows(connection, result, (from, count))).await
}

/// Closes a result.
#[tauri::command]
pub(crate) async fn close_result(studio: State<'_, Studio>, connection: ConnectionId, result: ResultId) -> Result<()> {
    blocking(&studio, move |m| m.close_result(connection, result)).await
}

/// A large object of a result, read whole for a viewer (RULES.md D39).
#[tauri::command]
pub(crate) async fn result_value(
    studio: State<'_, Studio>,
    connection: ConnectionId,
    result: ResultId,
    row: u64,
    column: usize,
) -> Result<ValueRead> {
    blocking(&studio, move |m| m.value(connection, result, (row, column))).await
}

/// A connection's session.
#[tauri::command]
pub(crate) async fn session_state(studio: State<'_, Studio>, connection: ConnectionId) -> Result<SessionState> {
    blocking(&studio, move |m| m.session(connection)).await
}

/// Makes each statement its own transaction, or not.
#[tauri::command]
pub(crate) async fn set_autocommit(studio: State<'_, Studio>, connection: ConnectionId, on: bool) -> Result<SessionState> {
    blocking(&studio, move |m| m.set_autocommit(connection, on)).await
}

/// Asks whether a connection's server answers.
#[tauri::command]
pub(crate) async fn ping_connection(studio: State<'_, Studio>, connection: ConnectionId) -> Result<()> {
    blocking(&studio, move |m| m.ping(connection)).await
}

/// The connections' worker threads, by name (R-SAFE-5).
#[tauri::command]
#[allow(clippy::needless_pass_by_value, reason = "Tauri gives a command its state by value")]
pub(crate) fn list_threads(studio: State<'_, Studio>) -> Vec<ThreadInfo> {
    studio.connections.threads()
}
