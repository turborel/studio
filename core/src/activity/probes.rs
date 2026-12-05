//! The activity recorder's probes (RULES.md D76): the fixed queries read
//! each second on the monitoring connection, of Turborel's own views
//! (`[DOC operator/11-monitoring.md What each session does]`,
//! `[DOC operator/11-monitoring.md Statement statistics]`), each reading
//! only what the timeline and its detail show: the server's counts, the sum
//! of the statements' calls, the sessions counted by state and wait, the
//! sessions running or in a transaction, and the statements run since the
//! second before.

use crate::connections::cells::Cell;
use crate::connections::manager::ConnectionManager;
use crate::error::{Result, StudioError};
use crate::events::ConnectionId;

/// The name the monitoring connection tells the server, as a literal the
/// queries below are written of.
macro_rules! monitor_application {
    () => {
        "Turborel Studio activity"
    };
}

/// The name the monitoring connection tells the server, so its own session
/// is left out of what it reads.
pub const MONITOR_APPLICATION: &str = monitor_application!();

/// The most sessions read of a second, those running or in a transaction.
pub const MAX_SESSIONS: u32 = 100;
/// The most statements read of a second, those run since the second before.
pub const MAX_STATEMENTS: u32 = 100;
/// The most statements read as the recording begins, its baseline: the
/// most STATEMENTS.KEPT keeps by default, ten times over
/// (`[DOC operator/11-monitoring.md Statement statistics]`).
pub const MAX_BASELINE: u32 = 10_000;

/// The SQLCODE of a table or column not defined: a server's view of an
/// embedded database, or a column an older server has not.
const NOT_DEFINED: i32 = -103;

/// The name each probe gives the view it reads, so the statements it runs
/// are known apart in STATEMENT_STATISTICS, whose normalized texts keep
/// a name and write each literal `?`
/// (`[DOC operator/11-monitoring.md Statement statistics]`).
macro_rules! probe_name {
    () => {
        "STUDIO_ACTIVITY_PROBE"
    };
}

/// The condition that leaves the probes' own statements out of what is
/// read of STATEMENT_STATISTICS; another user's text, not shown, is kept.
macro_rules! not_a_probe {
    () => {
        concat!("(STATEMENT_TEXT IS NULL OR STATEMENT_TEXT NOT LIKE '%", probe_name!(), "%')")
    };
}

/// The name the probes give the views they read.
pub const PROBE_NAME: &str = probe_name!();

/// The server's counts, with the rows read and written
/// ([DOC operator/11-monitoring.md The server's counts]).
const SERVER: &str = concat!(
    "SELECT WORKERS_BUSY, STATEMENTS_WAITING, COMMITTED, ROLLED_BACK, ROWS_READ, ROWS_WRITTEN FROM INFORMATION_SCHEMA.SERVER AS ",
    probe_name!()
);
/// The database's clock, and the calls of every statement kept but the
/// probes' own.
const CALLS: &str = concat!(
    "SELECT CURRENT_TIMESTAMP, SUM(CALLS) FROM INFORMATION_SCHEMA.STATEMENT_STATISTICS AS ",
    probe_name!(),
    " WHERE ",
    not_a_probe!()
);
/// The sessions, counted by state and wait, the monitor's own left out.
const GROUPS: &str = concat!(
    "SELECT STATE, WAITING_ON, COUNT(*) FROM INFORMATION_SCHEMA.CONNECTIONS AS ",
    probe_name!(),
    " WHERE APPLICATION IS NULL OR APPLICATION <> '",
    monitor_application!(),
    "' GROUP BY STATE, WAITING_ON"
);
/// The sessions running or in a transaction, the monitor's own left out,
/// each statement's first 2000 characters.
const SESSIONS: &str = concat!(
    "SELECT ID, USER_NAME, STATE, APPLICATION, SUBSTRING(STATEMENT_TEXT FROM 1 FOR 2000), STATEMENT_BEGAN, ",
    "TRANSACTION_BEGAN, WAITING_ON, LOCK_NAME, LOCK_HOLDER FROM INFORMATION_SCHEMA.CONNECTIONS AS ",
    probe_name!(),
    " WHERE (STATE = 'RUNNING' OR TRANSACTION_BEGAN IS NOT NULL) AND (APPLICATION IS NULL OR APPLICATION <> '",
    monitor_application!(),
    "') ORDER BY ID"
);
/// The statements run since the time given but the probes' own, each
/// text's first 2000 characters.
const STATEMENTS_SINCE: &str = concat!(
    "SELECT STATEMENT_ID, USER_NAME, SUBSTRING(STATEMENT_TEXT FROM 1 FOR 2000), CALLS, TOTAL_MICROS, ROWS_READ ",
    "FROM INFORMATION_SCHEMA.STATEMENT_STATISTICS AS ",
    probe_name!(),
    " WHERE LAST_RUN >= CAST(? AS TIMESTAMP WITH TIME ZONE) AND ",
    not_a_probe!(),
    " ORDER BY TOTAL_MICROS DESC"
);
/// The buckets of the calls' times of the statements run since the time
/// given but the probes' own: each statement's bucket that has calls, and
/// its calls (`[DOC operator/11-monitoring.md Statement statistics]`).
const LATENCY_SINCE: &str = concat!(
    "SELECT L.STATEMENT_ID, L.USER_NAME, L.BUCKET, L.CALLS FROM INFORMATION_SCHEMA.STATEMENT_LATENCY AS L ",
    "JOIN INFORMATION_SCHEMA.STATEMENT_STATISTICS AS ",
    probe_name!(),
    " ON ",
    probe_name!(),
    ".STATEMENT_ID = L.STATEMENT_ID AND ",
    probe_name!(),
    ".USER_NAME = L.USER_NAME WHERE LAST_RUN >= CAST(? AS TIMESTAMP WITH TIME ZONE) AND ",
    not_a_probe!()
);
/// The buckets of every statement kept but the probes' own, as the
/// recording begins.
const LATENCY: &str = concat!(
    "SELECT L.STATEMENT_ID, L.USER_NAME, L.BUCKET, L.CALLS FROM INFORMATION_SCHEMA.STATEMENT_LATENCY AS L ",
    "JOIN INFORMATION_SCHEMA.STATEMENT_STATISTICS AS ",
    probe_name!(),
    " ON ",
    probe_name!(),
    ".STATEMENT_ID = L.STATEMENT_ID AND ",
    probe_name!(),
    ".USER_NAME = L.USER_NAME WHERE ",
    not_a_probe!()
);
/// How many buckets STATEMENT_LATENCY counts a statement's calls in, their
/// bounds doubling: bucket 0 of calls under a microsecond, bucket `b` of
/// those from 2^(b-1) to under 2^b, the last of every call from 2^25 on.
pub const LATENCY_BUCKETS: usize = 27;

/// Every statement kept but the probes' own, as the recording begins.
const STATEMENTS: &str = concat!(
    "SELECT STATEMENT_ID, USER_NAME, SUBSTRING(STATEMENT_TEXT FROM 1 FOR 2000), CALLS, TOTAL_MICROS, ROWS_READ ",
    "FROM INFORMATION_SCHEMA.STATEMENT_STATISTICS AS ",
    probe_name!(),
    " WHERE ",
    not_a_probe!()
);

/// What the server lets the monitor read, found as the recording begins.
#[allow(clippy::struct_excessive_bools, reason = "each a source the server has or not, named for it, and none implies another")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sources {
    /// SERVER's counts: a server's, to its owner.
    pub server: bool,
    /// SERVER's rows read and written, read with its other counts; kept
    /// apart, as a recording's file names it.
    pub rows: bool,
    /// CONNECTIONS: a server's, not an embedded database's.
    pub sessions: bool,
    /// INDEX_STATISTICS, which the hot indexes are read of (RULES.md D78).
    pub indexes: bool,
    /// STATEMENT_PROGRESS, how far each running statement has gone, a
    /// server's (RULES.md D86).
    #[serde(default)]
    pub progress: bool,
    /// TABLE_ACTIVITY, each table's scans, rows read and rows written
    /// (RULES.md D86).
    #[serde(default)]
    pub tables: bool,
}

/// The server's counts read of a second.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counts {
    /// The workers running a statement.
    pub workers_busy: u64,
    /// The statements waiting for a worker.
    pub statements_waiting: u64,
    /// The transactions committed.
    pub committed: u64,
    /// The transactions rolled back.
    pub rolled_back: u64,
    /// The rows read, of a reading that counted them.
    pub rows_read: Option<u64>,
    /// The rows written, of a reading that counted them.
    pub rows_written: Option<u64>,
}

/// A session's row of a second.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SessionRow {
    /// Its connection's ID, and each of CONNECTIONS's columns read, as text.
    pub cells: Vec<Cell>,
}

/// A statement's row: its ID and user, its text, and its counts so far.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatementRow {
    /// STATEMENT_ID.
    pub id: String,
    /// USER_NAME.
    pub user: String,
    /// Its normalized text, or none if another user's not shown.
    pub text: Option<String>,
    /// CALLS, TOTAL_MICROS and ROWS_READ so far.
    pub counts: (u64, u64, u64),
    /// Its calls so far in each bucket of STATEMENT_LATENCY that has some,
    /// by the bucket's number; none of a database without the view.
    pub buckets: Vec<(u8, u64)>,
}

/// What one second's probes read.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Read {
    /// The database's clock, as text.
    pub now: String,
    /// The calls of every statement kept.
    pub calls: u64,
    /// The server's counts, if the monitor sees them.
    pub counts: Option<Counts>,
    /// The sessions counted: state, wait and how many; none if there is
    /// no CONNECTIONS.
    pub groups: Option<Vec<(String, Option<String>, u32)>>,
    /// The sessions running or in a transaction, at most `MAX_SESSIONS`.
    pub sessions: Vec<SessionRow>,
    /// Whether there were more sessions than those read.
    pub sessions_cut: bool,
    /// The statements run since the second before, the costliest first, at
    /// most `MAX_STATEMENTS`.
    pub statements: Vec<StatementRow>,
    /// Whether there were more statements than those read.
    pub statements_cut: bool,
    /// The steps of the statements running, if the server tells them.
    pub steps: Vec<super::progress::StepRow>,
}

/// `found` cut to `cap` rows, and whether it held more.
fn cut<T>(mut found: Vec<T>, cap: u32) -> (Vec<T>, bool) {
    let cap = usize::try_from(cap).unwrap_or(usize::MAX);
    let more = found.len() > cap;
    found.truncate(cap);
    (found, more)
}

/// The rows of `sql` on `monitor`, or none of a view the database has not.
pub(super) fn rows(
    manager: &ConnectionManager,
    monitor: ConnectionId,
    sql: &str,
    (params, cap): (&[String], u32),
) -> Result<Option<Vec<Vec<Cell>>>> {
    match manager.catalog(monitor, sql, (params, cap)) {
        Ok(rows) => Ok(Some(rows)),
        Err(e) if e.sqlcode == NOT_DEFINED => Ok(None),
        Err(e) => Err(e),
    }
}

/// A count of `row`'s cell `i`: 0 of a NULL, as a count past what a column
/// of counts holds is
/// (`[DOC operator/11-monitoring.md Table and index statistics]`).
pub(super) fn count(row: &[Cell], i: usize) -> u64 {
    row.get(i).and_then(Option::as_deref).and_then(|c| c.trim().parse().ok()).unwrap_or(0)
}

/// What the server lets `monitor` read: SERVER's rows; CONNECTIONS;
/// INDEX_STATISTICS; STATEMENT_PROGRESS and TABLE_ACTIVITY. SERVER, the
/// owner's and MONITOR's alone, is not read at all unless `owner` says the
/// session may be either (RULES.md D82), so no probe reads a view the
/// session sees no rows of; a view an embedded database has not, as
/// CONNECTIONS, is not read.
///
/// # Errors
///
/// The server's failure, but of a view or column it has not.
pub fn sources(manager: &ConnectionManager, monitor: ConnectionId, owner: bool) -> Result<Sources> {
    let server = owner && rows(manager, monitor, SERVER, (&[], 1))?.is_some_and(|r| !r.is_empty());
    let sessions = rows(manager, monitor, GROUPS, (&[], 1))?.is_some();
    let indexes = super::heat::available(manager, monitor)?;
    let progress = sessions && super::progress::available(manager, monitor)?;
    let tables = super::heat::tables_available(manager, monitor)?;
    Ok(Sources { server, rows: server, sessions, indexes, progress, tables })
}

/// The server's counts, if `sources` say the monitor sees them.
fn counts(manager: &ConnectionManager, monitor: ConnectionId, sources: Sources) -> Result<Option<Counts>> {
    if !sources.server {
        return Ok(None);
    }
    let found = rows(manager, monitor, SERVER, (&[], 1))?.unwrap_or_default();
    Ok(found.first().map(|r| Counts {
        workers_busy: count(r, 0),
        statements_waiting: count(r, 1),
        committed: count(r, 2),
        rolled_back: count(r, 3),
        rows_read: Some(count(r, 4)),
        rows_written: Some(count(r, 5)),
    }))
}

/// The statements of `sql`'s rows.
fn statements(found: Vec<Vec<Cell>>) -> Vec<StatementRow> {
    found
        .into_iter()
        .map(|r| StatementRow {
            id: r.first().cloned().flatten().unwrap_or_default(),
            user: r.get(1).cloned().flatten().unwrap_or_default(),
            text: r.get(2).cloned().flatten(),
            counts: (count(&r, 3), count(&r, 4), count(&r, 5)),
            buckets: Vec::new(),
        })
        .collect()
}

/// `statements` given their buckets of STATEMENT_LATENCY, as `sql` reads
/// them, with `params`; none of a database without the view.
fn with_latency(
    manager: &ConnectionManager,
    monitor: ConnectionId,
    (sql, params): (&str, &[String]),
    mut statements: Vec<StatementRow>,
) -> Result<Vec<StatementRow>> {
    if statements.is_empty() {
        return Ok(statements);
    }
    // Every statement the view keeps may have run since: as many buckets
    // each as there are, at most, of the most kept.
    let cap = MAX_BASELINE.saturating_mul(u32::try_from(LATENCY_BUCKETS).unwrap_or(u32::MAX));
    let Some(found) = rows(manager, monitor, sql, (params, cap))? else { return Ok(statements) };
    let mut of: std::collections::HashMap<(String, String), Vec<(u8, u64)>> = std::collections::HashMap::new();
    for r in found {
        let bucket = u8::try_from(count(&r, 2)).ok().filter(|b| usize::from(*b) < LATENCY_BUCKETS);
        if let (Some(id), Some(user), Some(bucket)) = (r.first().cloned().flatten(), r.get(1).cloned().flatten(), bucket) {
            of.entry((id, user)).or_default().push((bucket, count(&r, 3)));
        }
    }
    for s in &mut statements {
        if let Some(mut buckets) = of.remove(&(s.id.clone(), s.user.clone())) {
            buckets.sort_unstable();
            s.buckets = buckets;
        }
    }
    Ok(statements)
}

/// Every statement kept, as the recording begins, so each later second's
/// are counted from where they stood.
///
/// # Errors
///
/// The server's failure.
pub fn baseline(manager: &ConnectionManager, monitor: ConnectionId) -> Result<Vec<StatementRow>> {
    let kept = statements(rows(manager, monitor, STATEMENTS, (&[], MAX_BASELINE))?.unwrap_or_default());
    with_latency(manager, monitor, (LATENCY, &[]), kept)
}

/// One second's probes on `monitor`, of what `sources` say it sees; the
/// statements those run since `since`, the database's clock of the second
/// before.
///
/// # Errors
///
/// The server's failure, as of a monitoring connection lost.
pub fn read(manager: &ConnectionManager, monitor: ConnectionId, sources: Sources, since: Option<&str>) -> Result<Read> {
    let counts = counts(manager, monitor, sources)?;
    let clock = rows(manager, monitor, CALLS, (&[], 1))?.unwrap_or_default();
    let first = clock.first().ok_or_else(|| StudioError::misuse("[DESIGN] the database told no time"))?;
    let now = first.first().cloned().flatten().ok_or_else(|| StudioError::misuse("[DESIGN] the database told no time"))?;
    let calls = count(first, 1);
    let (groups, sessions) = if sources.sessions {
        let found = rows(manager, monitor, GROUPS, (&[], u32::MAX))?.unwrap_or_default();
        let groups = found.iter().map(|r| {
            (r.first().cloned().flatten().unwrap_or_default(), r.get(1).cloned().flatten(), u32::try_from(count(r, 2)).unwrap_or(u32::MAX))
        });
        let sessions = rows(manager, monitor, SESSIONS, (&[], MAX_SESSIONS.saturating_add(1)))?.unwrap_or_default();
        (Some(groups.collect()), cut(sessions.into_iter().map(|cells| SessionRow { cells }).collect(), MAX_SESSIONS))
    } else {
        (None, (Vec::new(), false))
    };
    let (sessions, sessions_cut) = sessions;
    let (statements, statements_cut) = match since {
        Some(since) => {
            let params = [since.to_owned()];
            let found = rows(manager, monitor, STATEMENTS_SINCE, (&params, MAX_STATEMENTS.saturating_add(1)))?;
            let (kept, more) = cut(statements(found.unwrap_or_default()), MAX_STATEMENTS);
            (with_latency(manager, monitor, (LATENCY_SINCE, &params), kept)?, more)
        }
        None => (Vec::new(), false),
    };
    let steps = if sources.progress { super::progress::read(manager, monitor)?.0 } else { Vec::new() };
    Ok(Read { now, calls, counts, groups, sessions, sessions_cut, statements, statements_cut, steps })
}
