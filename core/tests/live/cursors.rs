//! Results across their transaction's end (RULES.md D90, `[DOC
//! client/05-protocol.md Fetch 'F']`).

use turborel_studio_core::connections::manager::{ConnectionManager, RunAnswer};
use turborel_studio_core::connections::outcome::Outcome;
use turborel_studio_core::connections::values::ValueRead;
use turborel_studio_core::events::ConnectionId;

use crate::Live;

/// The rows of a query of the numbers 1 to 1234, in order: more than a
/// page, so its cursor stays open after the first.
const NUMBERS: &str =
    "WITH RECURSIVE T(N) AS (VALUES (CAST(1 AS INTEGER)) UNION ALL SELECT N + 1 FROM T WHERE N < 1234) SELECT N FROM T ORDER BY N";

/// The result of `NUMBERS` on `id`, its first page read.
fn opened(manager: &ConnectionManager, id: ConnectionId) -> u64 {
    let Outcome::Rows { result, page, .. } = crate::run(manager, id, NUMBERS).unwrap().outcome else { panic!("no rows") };
    assert!(!page.complete && !page.ended, "{page:?}");
    result
}

/// [DESIGN] D90 [DOC client/05-protocol.md Fetch 'F']: a grid open across
/// COMMIT, and one across ROLLBACK, gives the rows read before the end and
/// says its cursor was closed by it, with no error; its earlier rows are
/// read back, it closes, and the statement run again reads every row.
pub fn a_grid_across_commit_and_rollback_is_closed(live: &Live) {
    let (manager, _) = live.manager();
    let id = live.owner(&manager);
    for end in ["COMMIT", "ROLLBACK"] {
        let result = opened(&manager, id);
        crate::run(&manager, id, end).unwrap();
        let past = manager.rows(id, result, (600, 10)).unwrap_or_else(|e| panic!("{end}: {e}"));
        assert!(past.rows.is_empty() && past.complete && past.ended, "{end}: {past:?}");
        assert_eq!(past.rows_read, 500, "{end}: the rows read before it");
        let head = manager.rows(id, result, (0, 2)).unwrap();
        assert_eq!(head.rows, [[Some("1".to_owned())], [Some("2".to_owned())]], "{end}");
        manager.close_result(id, result).unwrap();
        let again = opened(&manager, id);
        let tail = manager.rows(id, again, (1200, 100)).unwrap();
        assert_eq!((tail.rows_read, tail.complete, tail.ended), (1234, true, false), "{end}: run again, it reads to the end");
        manager.close_result(id, again).unwrap();
        crate::run(&manager, id, "COMMIT").unwrap();
    }
    manager.close(id).unwrap();
}

/// [DESIGN] D90: under autocommit, Studio's own reads on the connection,
/// as the explorer's, leave a grid's cursor open; the user's next statement
/// ends its transaction, and the grid then says so.
pub fn studios_reads_keep_a_grids_cursor(live: &Live) {
    let (manager, _) = live.manager();
    let id = live.owner(&manager);
    manager.set_autocommit(id, true).unwrap();
    let result = opened(&manager, id);
    manager.catalog(id, "SELECT TABLE_NAME FROM INFORMATION_SCHEMA.TABLES", (&[], 5)).unwrap();
    manager.describe(id, "SELECT TABLE_NAME FROM INFORMATION_SCHEMA.TABLES").unwrap();
    manager.parameters(id, "SELECT TABLE_NAME FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_NAME = ?").unwrap();
    let more = manager.rows(id, result, (600, 10)).unwrap();
    assert_eq!((more.rows.len(), more.ended), (10, false), "{more:?}");
    assert_eq!(more.rows[0][0].as_deref(), Some("601"));
    assert!(manager.session(id).unwrap().transaction.autocommit, "autocommit as the user left it");
    crate::run(&manager, id, "VALUES (1)").unwrap();
    let past = manager.rows(id, result, (1100, 10)).unwrap();
    assert!(past.ended && past.complete && past.rows.is_empty(), "{past:?}");
    manager.close_result(id, result).unwrap();
    manager.close(id).unwrap();
}

/// [DESIGN] D90 [DOC client/03-library.md Large objects]: a large object
/// of a grid is held past its transaction's commit, so it is read after;
/// a rollback lets it go, and its read says to run the statement again.
pub fn a_large_object_outlives_a_commit(live: &Live) {
    let (manager, _) = live.manager();
    let id = live.owner(&manager);
    manager.set_autocommit(id, true).unwrap();
    crate::run(&manager, id, "CREATE TABLE HELD_DOCS (ID INTEGER, BODY CLOB(1M))").unwrap();
    manager.set_autocommit(id, false).unwrap();
    let values = [Some("abc".repeat(30_000))];
    let RunAnswer::Ran(_) = manager.run_with(id, ("INSERT INTO HELD_DOCS VALUES (1, ?)", &values), false).unwrap() else { panic!("asked") };
    crate::run(&manager, id, "COMMIT").unwrap();
    for (end, kept) in [("COMMIT", true), ("ROLLBACK", false)] {
        let Outcome::Rows { result, page, .. } = crate::run(&manager, id, "SELECT BODY FROM HELD_DOCS").unwrap().outcome else {
            panic!("no rows")
        };
        assert_eq!(page.lobs, [(0, 0)]);
        crate::run(&manager, id, end).unwrap();
        let read = manager.value(id, result, (0, 0));
        if kept {
            assert!(matches!(read, Ok(ValueRead::Text { octets: 90_000, .. })), "{end}: {read:?}");
        } else {
            let gone = read.unwrap_err();
            assert_eq!(gone.sqlstate, "0F001");
            assert!(gone.message.contains("run the statement again"), "{gone}");
        }
        manager.close_result(id, result).unwrap();
    }
    manager.set_autocommit(id, true).unwrap();
    crate::run(&manager, id, "DROP TABLE HELD_DOCS CASCADE").unwrap();
    manager.close(id).unwrap();
}
