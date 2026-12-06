//! An embedded database's results across their transaction's end
//! (RULES.md D90).

use turborel_studio_core::connections::outcome::Outcome;

use crate::{Scratch, open, run, spec};

/// The rows of a query of the numbers 1 to 1234, in order.
const NUMBERS: &str =
    "WITH RECURSIVE T(N) AS (VALUES (CAST(1 AS INTEGER)) UNION ALL SELECT N + 1 FROM T WHERE N < 1234) SELECT N FROM T ORDER BY N";

/// [DESIGN] D90: a grid of an embedded database open across COMMIT, and
/// one across ROLLBACK, gives the rows read before the end and says its
/// cursor was closed by it, with no error.
pub fn a_grid_across_commit_and_rollback_is_closed(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = open(&manager, &spec(&scratch.path("cursors"), true)).unwrap().connection;
    for end in ["COMMIT", "ROLLBACK"] {
        let Outcome::Rows { result, .. } = run(&manager, id, NUMBERS).unwrap().outcome else { panic!("no rows") };
        run(&manager, id, end).unwrap();
        let past = manager.rows(id, result, (600, 10)).unwrap_or_else(|e| panic!("{end}: {e}"));
        assert!(past.rows.is_empty() && past.complete && past.ended, "{end}: {past:?}");
        assert_eq!(manager.rows(id, result, (0, 1)).unwrap().rows, [[Some("1".to_owned())]]);
        manager.close_result(id, result).unwrap();
    }
    manager.close(id).unwrap();
}
