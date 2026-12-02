//! A watched query (RULES.md D80): one query, run again on its own
//! connection as a worksheet's run is, through the connection's guards,
//! never confirmed, so a statement the guards would ask about is answered
//! with what to confirm and not run. Only one statement that is a query
//! and that the guards judge a read is watched; anything else is refused
//! before it reaches the worker.

use crate::connections::manager::{ConnectionManager, RunAnswer};
use crate::error::{Result, StudioError};
use crate::events::ConnectionId;
use crate::guard::classify::{Class, classify_script, is_query};

/// The refusal of a script of more than one statement, or of none.
pub const NOT_ONE: &str = "[DESIGN] D80 only one statement is watched: run the query alone";

/// The refusal of a statement that is not a query that reads.
pub const NOT_A_QUERY: &str = "[DESIGN] D80 only a query that reads is watched: a SELECT, VALUES, TABLE or WITH, which changes nothing";

/// Whether `sql` may be watched: one statement, a query, that the guards
/// judge a read (D29). A query holding a data change delta table writes
/// rows, so it is refused as any write is.
///
/// # Errors
///
/// SQLCODE -910, SQLSTATE TB910, saying why, for a script of no
/// statement or several, or one that is no query or does not only read.
pub fn watchable(sql: &str) -> Result<()> {
    match classify_script(sql).as_slice() {
        [one] if one.class == Class::Read && is_query(&one.text) => Ok(()),
        [_] => Err(StudioError::misuse(NOT_A_QUERY)),
        _ => Err(StudioError::misuse(NOT_ONE)),
    }
}

impl ConnectionManager {
    /// Runs the watched query `sql` on connection `id`, its dynamic
    /// parameters given `values`, as a worksheet's run runs it, through
    /// the connection's guards, never confirmed: what the guards ask is
    /// answered, and nothing runs.
    ///
    /// # Errors
    ///
    /// As `watchable`'s, before anything runs; then as `run_with`'s.
    pub fn run_watched(&self, id: ConnectionId, (sql, values): (&str, &[Option<String>])) -> Result<RunAnswer> {
        watchable(sql)?;
        self.run_with(id, (sql, values), false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// [DESIGN] D80: a query that reads is watched, whatever form it takes,
    /// sorted and filtered within another as the grid runs it.
    #[test]
    fn a_query_that_reads_is_watchable() {
        for sql in [
            "SELECT * FROM STAFF",
            "  select name from staff where id = ? -- the one\n",
            "VALUES (1), (2)",
            "TABLE STAFF",
            "WITH T(N) AS (VALUES (1)) SELECT N FROM T",
            "(SELECT ID FROM PARTS) ORDER BY ID",
            "SELECT * FROM (\nSELECT * FROM T\n) AS \"Q\" (\"ID\", \"NAME\")\nWHERE ID > 1\nORDER BY \"NAME\" DESC",
        ] {
            assert_eq!(watchable(sql), Ok(()), "{sql}");
        }
    }

    /// [DESIGN] D80 [DESIGN] D29: a statement that writes, a query that
    /// holds a data change, and a read that is no query are refused,
    /// SQLSTATE TB910, before anything runs.
    #[test]
    fn what_is_no_query_that_reads_is_refused() {
        for sql in [
            "INSERT INTO STAFF VALUES (1)",
            "DELETE FROM STAFF",
            "DROP TABLE STAFF",
            "SELECT * FROM FINAL TABLE (INSERT INTO STAFF VALUES (1))",
            "EXPLAIN SELECT * FROM STAFF",
            "EXPLAIN ANALYZE UPDATE STAFF SET NAME = 'A' WHERE ID = 1",
            "FETCH NEXT FROM C",
            "CALL P()",
            "SET SCHEMA ANN",
            "COMMIT",
            "SELEC nonsense",
        ] {
            let error = watchable(sql).unwrap_err();
            assert_eq!((error.sqlcode, error.sqlstate.as_str(), error.message.as_str()), (-910, "TB910", NOT_A_QUERY), "{sql}");
        }
    }

    /// [DESIGN] D80: a script of several statements, or of none, is
    /// refused, a write after a query not let through.
    #[test]
    fn one_statement_alone_is_watched() {
        for sql in ["SELECT 1; SELECT 2", "SELECT 1; DELETE FROM STAFF", "", "  -- nothing\n"] {
            assert_eq!(watchable(sql).unwrap_err().message, NOT_ONE, "{sql}");
        }
    }
}
