//! A watched query against a live server (RULES.md D80): run again as a
//! worksheet runs it, through the guards, a query that reads alone.

use turborel_studio_core::connections::manager::watch::{NOT_A_QUERY, NOT_ONE};
use turborel_studio_core::connections::manager::{ConnectionManager, RunAnswer};
use turborel_studio_core::connections::outcome::Outcome;
use turborel_studio_core::connections::pages::Page;
use turborel_studio_core::events::ConnectionId;
use turborel_studio_core::guard::policy::Guards;
use turborel_studio_core::saved::Environment;

use crate::connect::column;
use crate::{Live, no_environment, run};

/// The query watched: the stock, by its key.
const WATCHED: &str = "SELECT ID, QTY FROM WATCHED_STOCK ORDER BY ID";

/// The first page of the watched query, run again on `id` of `manager`.
fn watched(manager: &ConnectionManager, id: ConnectionId) -> Page {
    let RunAnswer::Ran(ran) = manager.run_watched(id, (WATCHED, &[])).unwrap() else { panic!("the guards asked of a query") };
    let Outcome::Rows { result, page, .. } = ran.outcome else { panic!("no rows") };
    manager.close_result(id, result).unwrap();
    page
}

/// [DESIGN] D80 [RULE] R-SEC-7: a watched query is run again on a
/// production connection without asking, each run giving the rows as they
/// are now; a write, a script of two statements, and a query holding a
/// data change are refused before they run, and change nothing.
pub fn a_watched_query_reads_alone(live: &Live) {
    let (manager, _) = live.manager();
    let guards = Guards { environment: Environment::Production, read_only: false, ..Guards::default() };
    let id = manager.open((&live.spec(), guards), Some(&live.password()), no_environment).unwrap().connection;
    manager.set_autocommit(id, true).unwrap();
    run(&manager, id, "CREATE TABLE WATCHED_STOCK (ID INTEGER PRIMARY KEY, QTY INTEGER)").unwrap();
    run(&manager, id, "INSERT INTO WATCHED_STOCK VALUES (1, 10), (2, 20)").unwrap();
    let before = watched(&manager, id);
    assert_eq!(before.rows, [[Some("1".to_owned()), Some("10".to_owned())], [Some("2".to_owned()), Some("20".to_owned())]]);
    run(&manager, id, "UPDATE WATCHED_STOCK SET QTY = 11 WHERE ID = 1").unwrap();
    run(&manager, id, "INSERT INTO WATCHED_STOCK VALUES (3, 30)").unwrap();
    let after = watched(&manager, id);
    assert_eq!(after.rows.len(), 3);
    assert_eq!(after.rows[0], [Some("1".to_owned()), Some("11".to_owned())]);
    for (sql, why) in [
        ("DELETE FROM WATCHED_STOCK", NOT_A_QUERY),
        ("SELECT * FROM FINAL TABLE (INSERT INTO WATCHED_STOCK VALUES (4, 40))", NOT_A_QUERY),
        ("SELECT 1 FROM WATCHED_STOCK; DELETE FROM WATCHED_STOCK", NOT_ONE),
    ] {
        let error = manager.run_watched(id, (sql, &[])).unwrap_err();
        assert_eq!((error.sqlstate.as_str(), error.message.as_str()), ("TB910", why), "{sql}");
    }
    assert_eq!(column(&manager, id, "SELECT COUNT(*) FROM WATCHED_STOCK"), [Some("3".to_owned())]);
    run(&manager, id, "DROP TABLE WATCHED_STOCK CASCADE").unwrap();
    manager.close(id).unwrap();
}

/// [DESIGN] D80 [RULE] R-SEC-7: on a read-only connection a watched
/// query runs in a transaction begun READ ONLY, as any query there does.
pub fn a_watched_query_runs_read_only_where_its_connection_is(live: &Live) {
    let (manager, _) = live.manager();
    let guards = Guards { environment: Environment::Development, read_only: true, ..Guards::default() };
    let id = manager.open((&live.spec(), guards), Some(&live.password()), no_environment).unwrap().connection;
    let RunAnswer::Ran(ran) = manager.run_watched(id, ("VALUES (1)", &[])).unwrap() else { panic!("asked of a query") };
    assert!(ran.session.transaction.read_only);
    run(&manager, id, "ROLLBACK").unwrap();
    manager.close(id).unwrap();
}
