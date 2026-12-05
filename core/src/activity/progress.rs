//! How far each running statement has gone, node by node (RULES.md D86):
//! STATEMENT_PROGRESS read each second beside the sessions, a row of each
//! step that counts its rows, a table's or an index's scan, an index join,
//! a sort, an index's build or a load, and of a query spread over a
//! replica group a row of each member that read part of it
//! (`[DOC operator/11-monitoring.md How far a statement has gone]`). Each
//! step is kept with the session it runs on, as the long statements show
//! it.

use serde::{Deserialize, Serialize};

use super::probes::{PROBE_NAME, rows};
use crate::connections::cells::Cell;
use crate::connections::manager::ConnectionManager;
use crate::error::Result;
use crate::events::ConnectionId;

/// The most steps read of a second, of every running statement.
pub const MAX_STEPS: u32 = 500;

/// The steps of every running statement the monitor sees, each node's
/// own rows first, then its members', in the plan's order.
fn query() -> String {
    format!(
        "SELECT CONNECTION_ID, NODE_ID, NODE_KIND, MEMBER_ID, ROWS_DONE, ROWS_ESTIMATED FROM INFORMATION_SCHEMA.STATEMENT_PROGRESS AS {PROBE_NAME} \
         ORDER BY CONNECTION_ID, NODE_ID, MEMBER_ID NULLS FIRST"
    )
}

/// A step of a running statement, as a second keeps it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StepAt {
    /// The step's number in the plan, from 0, as EXPLAIN orders them.
    pub node: u32,
    /// SeqScan, IndexScan, IndexOnlyScan, IndexJoin or Sort, or CREATE
    /// INDEX or LOAD.
    pub kind: String,
    /// The member of the replica group whose part this is; none of the
    /// node's own.
    pub member: Option<String>,
    /// The rows done so far; none of a member that tells none.
    pub rows_done: Option<u64>,
    /// The planner's estimate; none where it made none.
    pub rows_estimated: Option<u64>,
}

/// A step read, with the connection it runs on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StepRow {
    /// The connection's ID, as CONNECTIONS's.
    pub connection: String,
    /// The step.
    pub step: StepAt,
}

/// Whether the server has STATEMENT_PROGRESS for `monitor` to read.
///
/// # Errors
///
/// The server's failure, but of a view it has not.
pub fn available(manager: &ConnectionManager, monitor: ConnectionId) -> Result<bool> {
    Ok(rows(manager, monitor, &query(), (&[], 1))?.is_some())
}

/// A number of `row`'s cell `i`, none of a NULL.
fn number(row: &[Cell], i: usize) -> Option<u64> {
    row.get(i).cloned().flatten().and_then(|c| c.trim().parse().ok())
}

/// The steps of the statements running, read on `monitor`, at most
/// `MAX_STEPS`, and whether there were more.
///
/// # Errors
///
/// The server's failure.
pub fn read(manager: &ConnectionManager, monitor: ConnectionId) -> Result<(Vec<StepRow>, bool)> {
    let mut found = rows(manager, monitor, &query(), (&[], MAX_STEPS.saturating_add(1)))?.unwrap_or_default();
    let cap = usize::try_from(MAX_STEPS).unwrap_or(usize::MAX);
    let cut = found.len() > cap;
    found.truncate(cap);
    Ok((found.iter().map(|r| step(r)).collect(), cut))
}

/// The step of a row of STATEMENT_PROGRESS.
pub fn step(r: &[Cell]) -> StepRow {
    StepRow {
        connection: r.first().cloned().flatten().unwrap_or_default(),
        step: StepAt {
            node: number(r, 1).and_then(|n| u32::try_from(n).ok()).unwrap_or(0),
            kind: r.get(2).cloned().flatten().unwrap_or_default(),
            member: r.get(3).cloned().flatten(),
            rows_done: number(r, 4),
            rows_estimated: number(r, 5),
        },
    }
}
