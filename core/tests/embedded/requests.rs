//! Every request a connection takes, answered by an embedded database's
//! worker as a server connection's answers it (`[DOC
//! client/06-embedding.md Cursors]`, `[DOC client/06-embedding.md
//! Prepared statements]`, `[DOC client/06-embedding.md Large objects]`).

use turborel_client::export::ExportFormat;
use turborel_studio_core::admin::{self, View};
use turborel_studio_core::connections::imports::{Format, ImportSpec, Reading};
use turborel_studio_core::connections::manager::{ConnectionManager, EMBEDDED_PREFIX, ImportAnswer, RunAnswer};
use turborel_studio_core::connections::outcome::Outcome;
use turborel_studio_core::connections::pages::PAGE_ROWS;
use turborel_studio_core::connections::values::ValueRead;
use turborel_studio_core::events::ConnectionId;

use crate::{Scratch, open, run, spec};

/// The rows of a query of the numbers 1 to 1234, in order.
const NUMBERS: &str =
    "WITH RECURSIVE T(N) AS (VALUES (CAST(1 AS INTEGER)) UNION ALL SELECT N + 1 FROM T WHERE N < 1234) SELECT N FROM T ORDER BY N";

/// A new database's connection, of `manager`, under autocommit.
fn connected(scratch: &Scratch, manager: &ConnectionManager) -> ConnectionId {
    let id = open(manager, &spec(&scratch.path("db"), true)).unwrap().connection;
    manager.set_autocommit(id, true).unwrap();
    id
}

/// The cells of the first column of `sql`'s rows on `id`, every page read.
fn column(manager: &ConnectionManager, id: ConnectionId, sql: &str) -> Vec<Option<String>> {
    let Outcome::Rows { result, page, .. } = run(manager, id, sql).unwrap().outcome else { panic!("{sql} gave no rows") };
    let mut cells: Vec<Option<String>> = page.rows.into_iter().map(|r| r.into_iter().next().unwrap()).collect();
    if !page.complete {
        let rest = manager.rows(id, result, (page.rows_read, 10_000)).unwrap();
        cells.extend(rest.rows.into_iter().map(|r| r.into_iter().next().unwrap()));
    }
    let _ = manager.close_result(id, result); // One read whole is closed already.
    cells
}

/// [DESIGN] D59 [RULE] R-SAFE-1 [DOC client/06-embedding.md Cursors] A
/// query's rows are read a page at a time through its cursor, earlier
/// ones read back, and the result closed; a statement that cannot be
/// prepared runs directly; a failure is kept whole.
pub fn a_query_is_paged_through_its_cursor(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    let Outcome::Rows { result, columns, page } = run(&manager, id, NUMBERS).unwrap().outcome else { panic!("no rows") };
    assert_eq!(columns.len(), 1);
    assert_eq!(page.rows.len(), usize::try_from(PAGE_ROWS).unwrap());
    assert_eq!((page.rows_read, page.complete), (u64::from(PAGE_ROWS), false));
    let tail = manager.rows(id, result, (1200, 100)).unwrap();
    assert_eq!(tail.rows.len(), 34);
    assert_eq!(tail.rows[0][0].as_deref(), Some("1201"));
    assert_eq!((tail.rows_read, tail.complete), (1234, true));
    let head = manager.rows(id, result, (0, 2)).unwrap();
    assert_eq!(head.rows, [[Some("1".to_owned())], [Some("2".to_owned())]]);
    manager.close_result(id, result).unwrap();
    assert_eq!(manager.rows(id, result, (0, 1)).unwrap_err().sqlstate, "TB910");
    let error = run(&manager, id, "SELECT * FROM NOPE").unwrap_err();
    assert_eq!((error.sqlcode, error.sqlstate.as_str()), (-103, "42000"));
    run(&manager, id, "CREATE TABLE STAFF (ID INTEGER GENERATED ALWAYS AS IDENTITY, NAME VARCHAR(20))").unwrap();
    let ran = run(&manager, id, "INSERT INTO STAFF (NAME) VALUES ('Edsger'), ('Barbara')").unwrap();
    let Outcome::Done { sqlcode, rows_affected, generated, .. } = ran.outcome else { panic!("rows") };
    assert_eq!((sqlcode, rows_affected), (0, Some(2)));
    assert_eq!(generated, ["1", "2"]);
    manager.close(id).unwrap();
}

/// [DOC sql/07-information-schema.md Column statistics] [DESIGN] D72: a
/// table's statistics are read of the views, its rows, columns and
/// indexes; with the maintenance paused they are not gathered, and the
/// analyzer finds them missing, its fix setting JOBS.POLICY AUTOMATIC.
pub fn a_tables_statistics_are_read(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    for sql in [
        "SET DATABASE JOBS.POLICY = 'PAUSED'",
        "CREATE TABLE COUNTED (ID INTEGER PRIMARY KEY, KIND VARCHAR(10))",
        "CREATE INDEX COUNTED_KIND ON COUNTED (KIND)",
        "INSERT INTO COUNTED VALUES (1, 'a'), (2, 'a'), (3, 'b')",
        "COMMIT",
    ] {
        run(&manager, id, sql).unwrap();
    }
    let schema = column(&manager, id, "SELECT TABLE_SCHEMA FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_NAME = 'COUNTED'");
    let schema = schema[0].clone().unwrap();
    let catalog = turborel_studio_core::catalog::Catalog::of(&manager, id);
    let read = catalog.statistics(&schema, "COUNTED").unwrap();
    assert_eq!((read.engine.as_deref(), read.rows.as_deref(), read.gathered_rows.as_deref()), (Some("rowstore"), Some("3"), None));
    assert_eq!(read.columns.iter().map(|c| c.name.as_str()).collect::<Vec<_>>(), ["ID", "KIND"]);
    assert!(read.indexes.iter().any(|i| i.name == "COUNTED_KIND"), "{:?}", read.indexes);
    let analysis = catalog.analysis(&schema).unwrap();
    let missing = analysis.findings.iter().find(|f| f.rule == turborel_studio_core::analyzer::STATISTICS_MISSING).unwrap();
    assert_eq!(missing.fix, "SET DATABASE JOBS.POLICY = 'AUTOMATIC';");
    assert!(analysis.indexes.iter().any(|r| r.counted.as_ref().is_some_and(|c| c.name == "COUNTED_KIND")));
    run(&manager, id, "SET DATABASE JOBS.POLICY = 'AUTOMATIC'").unwrap();
    manager.close(id).unwrap();
}

/// [DOC sql/statements/explain.md EXPLAIN of a data change] [DESIGN] D70:
/// plain EXPLAIN of an UPDATE on an embedded database shows its plan and
/// what it would do, as a server's does, running nothing.
pub fn a_data_change_is_explained_running_nothing(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    for sql in [
        "CREATE TABLE EX_PARTS (ID INTEGER PRIMARY KEY, NAME VARCHAR(20))",
        "CREATE INDEX EX_PARTS_NAME ON EX_PARTS (NAME)",
        "INSERT INTO EX_PARTS VALUES (7, 'bolt')",
        "COMMIT",
    ] {
        run(&manager, id, sql).unwrap();
    }
    let lines = column(&manager, id, "EXPLAIN UPDATE EX_PARTS SET NAME = 'nut' WHERE ID = 7");
    let text = lines.iter().flatten().cloned().collect::<Vec<_>>().join("\n");
    assert!(text.contains("Update ") && text.contains("EX_PARTS"), "{text}");
    assert!(text.contains("-- maintains: EX_PARTS_NAME [btree]"), "{text}");
    assert!(text.contains("-- point path: "), "{text}");
    assert_eq!(column(&manager, id, "SELECT NAME FROM EX_PARTS"), [Some("bolt".to_owned())]);
    manager.close(id).unwrap();
}

/// [CLIENT Prepared statements] [DESIGN] D71: each `?` of a CALL is
/// described with its procedure parameter's mode and position, as a
/// server's are; the IN and INOUT ones alone are given values, and the OUT
/// and INOUT ones' values come back as the CALL's row; a parameter's
/// default is read of the catalog, and taken by DEFAULT.
pub fn a_calls_parameters_have_their_modes(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    for sql in [
        "CREATE TABLE MODED (N INTEGER)",
        "INSERT INTO MODED VALUES (2), (3)",
        "CREATE PROCEDURE MIXED (OUT TOTAL INTEGER, IN TIMES INTEGER, INOUT TAG VARCHAR(10)) READS SQL DATA \
         SELECT SUM(N) * TIMES, TAG || 'X' INTO TOTAL, TAG FROM MODED",
        "COMMIT",
    ] {
        run(&manager, id, sql).unwrap();
    }
    let call = "CALL MIXED(?, ?, ?)";
    let modes: Vec<_> = manager.parameters(id, call).unwrap().into_iter().map(|p| (p.mode, p.ordinal)).collect();
    assert_eq!(modes, [("OUT", Some(1)), ("IN", Some(2)), ("INOUT", Some(3))]);
    let values = [Some("2".to_owned()), Some("A".to_owned())];
    let RunAnswer::Ran(ran) = manager.run_with(id, (call, &values), true).unwrap() else { panic!("asked") };
    let Outcome::Rows { page, .. } = ran.outcome else { panic!("no row of its outputs: {:?}", ran.outcome) };
    assert_eq!(page.rows, [[Some("10".to_owned()), Some("AX".to_owned())]]);
    // An IN parameter of a default is left to it by DEFAULT, as the routine runner writes it (Turborel's D979).
    run(
        &manager,
        id,
        "CREATE PROCEDURE TIMED (OUT TOTAL INTEGER, IN TIMES INTEGER DEFAULT 5) READS SQL DATA SELECT SUM(N) * TIMES INTO TOTAL FROM MODED",
    )
    .unwrap();
    let schema = column(&manager, id, "SELECT SPECIFIC_SCHEMA FROM INFORMATION_SCHEMA.ROUTINES WHERE ROUTINE_NAME = 'TIMED'");
    let specific = column(&manager, id, "SELECT SPECIFIC_NAME FROM INFORMATION_SCHEMA.ROUTINES WHERE ROUTINE_NAME = 'TIMED'");
    let (schema, specific) = (schema[0].clone().unwrap(), specific[0].clone().unwrap());
    let detail = turborel_studio_core::catalog::Catalog::of(&manager, id).routine(&schema, &specific).unwrap();
    let defaults: Vec<_> = detail.parameters.iter().map(|p| p.default.clone()).collect();
    assert_eq!(defaults, [None, Some("5".to_owned())]);
    let RunAnswer::Ran(ran) = manager.run_with(id, ("CALL TIMED(?, DEFAULT /* 5 */)", &[]), true).unwrap() else { panic!("asked") };
    let Outcome::Rows { page, .. } = ran.outcome else { panic!("no row of its outputs: {:?}", ran.outcome) };
    assert_eq!(page.rows, [[Some("25".to_owned())]]);
    manager.close(id).unwrap();
}

/// [DESIGN] D59 [DOC client/06-embedding.md Parameters] [DOC
/// client/06-embedding.md Large objects] Parameters are given values as
/// text, cast to their types; a parameter compared with a string is
/// compared whole, and one past the longest string is refused, 07006; a
/// large object longer than a row holds is written by its locator and
/// read back whole.
pub fn parameters_and_large_objects(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    run(&manager, id, "CREATE TABLE BOUND (I INTEGER, S VARCHAR(10), BODY CLOB(1M), SCAN BLOB(1M))").unwrap();
    let insert = "INSERT INTO BOUND (I, S) VALUES (?, ?)";
    assert_eq!(manager.parameters(id, insert).unwrap().len(), 2);
    let RunAnswer::Ran(ran) = manager.run_with(id, (insert, &[Some("42".to_owned()), None]), false).unwrap() else { panic!("asked") };
    assert!(matches!(ran.outcome, Outcome::Done { rows_affected: Some(1), .. }), "{:?}", ran.outcome);
    let query = "SELECT S FROM BOUND WHERE I = ?";
    assert_eq!(manager.run_with(id, (query, &[Some("x".to_owned())]), false).unwrap_err().sqlstate, "22018");
    assert_eq!(manager.run_with(id, (query, &[]), false).unwrap_err().sqlstate, "TB910");
    compared_whole(&manager, id);
    manager.set_autocommit(id, false).unwrap();
    let text = "abc".repeat(30_000);
    let values = [Some(text.clone()), Some("78".repeat(70_000))];
    let RunAnswer::Ran(_) = manager.run_with(id, ("UPDATE BOUND SET BODY = ?, SCAN = ? WHERE I = 42", &values), false).unwrap() else {
        panic!("asked")
    };
    run(&manager, id, "COMMIT").unwrap();
    let Outcome::Rows { result, page, .. } = run(&manager, id, "SELECT BODY, SCAN FROM BOUND").unwrap().outcome else { panic!("no rows") };
    assert_eq!(page.rows[0][0].as_deref(), Some("<CHARACTER LARGE OBJECT of 90000 characters>"));
    assert_eq!(page.lobs, [(0, 0), (0, 1)]);
    let ValueRead::Text { text: read, octets, cut } = manager.value(id, result, (0, 0)).unwrap() else { panic!("not text") };
    assert_eq!((octets, cut), (90_000, false));
    assert_eq!(read, text);
    let ValueRead::Binary { octets, .. } = manager.value(id, result, (0, 1)).unwrap() else { panic!("not binary") };
    assert_eq!(octets, 70_000);
    run(&manager, id, "COMMIT").unwrap();
    manager.close(id).unwrap();
}

/// A parameter compared with BOUND's VARCHAR(10) column is compared whole,
/// never cut to the column's length, so a value one longer finds no row;
/// one past 32767 characters is refused, SQLSTATE 07006, never cut.
fn compared_whole(manager: &ConnectionManager, id: ConnectionId) {
    run(manager, id, "UPDATE BOUND SET S = 'abcdefghij' WHERE I = 42").unwrap();
    let query = "SELECT I FROM BOUND WHERE S = ?";
    for (value, rows) in [("abcdefghij", 1), ("abcdefghijK", 0)] {
        let RunAnswer::Ran(ran) = manager.run_with(id, (query, &[Some(value.to_owned())]), false).unwrap() else { panic!("asked") };
        let Outcome::Rows { page, .. } = ran.outcome else { panic!("no rows") };
        assert_eq!(page.rows.len(), rows, "{value}");
    }
    let longest = "a".repeat(32_768);
    assert_eq!(manager.run_with(id, (query, &[Some(longest)]), false).unwrap_err().sqlstate, "07006");
}

/// [DESIGN] D59 [DOC client/06-embedding.md Sessions] The session's
/// transaction is followed, autocommit committing each statement, a
/// query's once its cursor is read through; a read-only run makes its
/// transaction READ ONLY.
pub fn the_transaction_is_followed(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    run(&manager, id, "CREATE TABLE T1 (A INTEGER)").unwrap();
    assert!(!run(&manager, id, "VALUES (1)").unwrap().session.transaction.active);
    let ran = run(&manager, id, NUMBERS).unwrap();
    assert!(ran.session.transaction.active, "a cursor still reading holds its transaction");
    let Outcome::Rows { result, .. } = ran.outcome else { panic!("no rows") };
    manager.close_result(id, result).unwrap();
    assert!(!manager.session(id).unwrap().transaction.active);
    assert!(!manager.set_autocommit(id, false).unwrap().transaction.autocommit);
    let ran = run(&manager, id, "INSERT INTO T1 VALUES (1)").unwrap();
    assert!(ran.session.transaction.active);
    assert!(!run(&manager, id, "ROLLBACK").unwrap().session.transaction.active);
    assert_eq!(column(&manager, id, "SELECT COUNT(*) FROM T1"), [Some("0".to_owned())]);
    run(&manager, id, "ROLLBACK").unwrap();
    let RunAnswer::Ran(ran) = manager.run_with(id, ("VALUES (2)", &[]), false).unwrap() else { panic!("asked") };
    assert!(!ran.session.transaction.read_only);
    manager.close(id).unwrap();
}

/// What imports `file`'s fields into IMPORTED, as `fields` say.
fn import_spec(file: &std::path::Path, fields: &[Option<&str>], (batch, skip): (u64, bool)) -> ImportSpec {
    ImportSpec {
        path: file.to_owned(),
        reading: Reading { format: Format::Csv, header: true, delimiter: None, null: None, sheet: None },
        table: "IMPORTED".into(),
        fields: fields.iter().map(|f| f.map(str::to_owned)).collect(),
        batch,
        skip,
        limit: None,
        binary: Vec::new(),
    }
}

/// [DESIGN] D59 [CLIENT Copying and exporting] A large object is exported
/// as its value, as turborel-client exports a server's: a character one of
/// more than 64 KiB as its text, a binary one as upper-case hexits, each
/// whole in native rows; the CSV is imported back, the hexits read again.
pub fn large_objects_are_exported_as_their_values(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    for sql in [
        "CREATE TABLE LOBS (ID INTEGER PRIMARY KEY, DOC CLOB, PIC BLOB)",
        "CREATE TABLE IMPORTED (ID INTEGER PRIMARY KEY, DOC CLOB, PIC BLOB)",
        "INSERT INTO LOBS VALUES (1, LPAD(CAST('' AS CLOB), 90000, 'ab'), CAST(X'00FF10ab' AS BLOB))",
        "COMMIT",
    ] {
        run(&manager, id, sql).unwrap();
    }
    let dir = scratch.path("lobs");
    std::fs::create_dir_all(&dir).unwrap();
    let csv = dir.join("lobs.csv");
    assert_eq!(manager.export(id, "SELECT ID, DOC, PIC FROM LOBS", (&csv, ExportFormat::Csv)).unwrap(), 1);
    let written = std::fs::read_to_string(&csv).unwrap();
    assert_eq!(written.lines().nth(1), Some(&*format!("1,\"{}\",00FF10AB", "ab".repeat(45_000))));
    let native = dir.join("lobs.native");
    assert_eq!(manager.export(id, "SELECT DOC FROM LOBS", (&native, ExportFormat::Native)).unwrap(), 1);
    let (_, rows) = turborel_client::export::read_native(&mut std::fs::File::open(&native).unwrap()).unwrap();
    let doc = rows.first().and_then(|r| r.first()).map(ToString::to_string).unwrap_or_default();
    assert_eq!(doc, "ab".repeat(45_000));
    run(&manager, id, "COMMIT").unwrap();
    let ImportAnswer::Imported(done) =
        manager.import(id, import_spec(&csv, &[Some("ID"), Some("DOC"), Some("PIC")], (1000, false)), false).unwrap()
    else {
        panic!("asked")
    };
    assert_eq!(done.rows, 1);
    let back = column(&manager, id, "SELECT CAST(CHAR_LENGTH(DOC) AS VARCHAR(9)) || CAST(PIC = X'00FF10AB' AS VARCHAR(5)) FROM IMPORTED");
    assert_eq!(back, [Some("90000TRUE".to_owned())]);
    manager.close(id).unwrap();
}

/// [DESIGN] D59 [DOC client/06-embedding.md Reading rows] A query's rows
/// are exported as CSV and as native frames; a file's rows are imported a
/// batch at a time, a row refused skipped where asked, else the import
/// stopped with what was kept told.
pub fn rows_are_exported_and_imported(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    let dir = scratch.path("files");
    std::fs::create_dir_all(&dir).unwrap();
    let csv = dir.join("rows.csv");
    let query = "VALUES (1, 'a, b'), (2, CAST(NULL AS VARCHAR(4)))";
    assert_eq!(manager.export(id, query, (&csv, ExportFormat::Csv)).unwrap(), 2);
    assert_eq!(std::fs::read_to_string(&csv).unwrap().lines().nth(1), Some("1,\"a, b\""));
    let native = dir.join("rows.native");
    assert_eq!(manager.export(id, query, (&native, ExportFormat::Native)).unwrap(), 2);
    let (columns, rows) = turborel_client::export::read_native(&mut std::fs::File::open(&native).unwrap()).unwrap();
    assert_eq!((columns.len(), rows.len()), (2, 2));
    run(&manager, id, "CREATE TABLE IMPORTED (ID INTEGER PRIMARY KEY, NAME VARCHAR(20))").unwrap();
    let file = dir.join("staff.csv");
    std::fs::write(&file, "NAME,ID,EXTRA\n\"Ada, Countess\",1,x\nGrace,2,y\n").unwrap();
    let fields = [Some("NAME"), Some("ID"), None];
    let ImportAnswer::Imported(done) = manager.import(id, import_spec(&file, &fields, (1000, false)), false).unwrap() else {
        panic!("asked")
    };
    assert_eq!((done.rows, done.rejected), (2, 0));
    let again = dir.join("again.csv");
    std::fs::write(&again, "NAME,ID,EXTRA\nAlan,3,z\nDup,1,z\nEdsger,4,z\n").unwrap();
    let ImportAnswer::Imported(skipped) = manager.import(id, import_spec(&again, &fields, (1, true)), false).unwrap() else {
        panic!("asked")
    };
    assert_eq!((skipped.rows, skipped.rejected), (2, 1));
    assert!(skipped.skipped[0].starts_with("record 2, line 3:"), "{:?}", skipped.skipped);
    run(&manager, id, "DELETE FROM IMPORTED WHERE ID > 2").unwrap();
    let stopped = manager.import(id, import_spec(&again, &fields, (1, false)), false).unwrap_err();
    assert!(stopped.message.contains("1 row committed"), "{}", stopped.message);
    assert_eq!(column(&manager, id, "SELECT ID FROM IMPORTED ORDER BY ID").len(), 3);
    manager.set_autocommit(id, false).unwrap();
    run(&manager, id, "INSERT INTO IMPORTED VALUES (9, 'open')").unwrap();
    assert!(manager.import(id, import_spec(&file, &fields, (1, false)), false).unwrap_err().message.contains("no transaction active"));
    run(&manager, id, "ROLLBACK").unwrap();
    manager.close(id).unwrap();
}

/// [DESIGN] D59 [DOC client/06-embedding.md Prepared statements] The
/// catalog's queries, a statement's columns and its plan, explained and
/// analyzed, are read as of a server.
pub fn the_catalog_and_plans_are_read(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    run(&manager, id, "CREATE TABLE PLANNED (ID INTEGER PRIMARY KEY, NAME VARCHAR(20))").unwrap();
    run(&manager, id, "INSERT INTO PLANNED VALUES (1, 'a'), (2, 'b')").unwrap();
    let tables = manager
        .catalog(
            id,
            "SELECT TABLE_NAME FROM INFORMATION_SCHEMA.TABLES WHERE TABLE_SCHEMA = ? ORDER BY TABLE_NAME",
            (&[crate::OWNER.to_owned()], 100),
        )
        .unwrap();
    assert_eq!(tables.len(), 1);
    assert!(!manager.session(id).unwrap().transaction.active, "a catalog read ends the transaction it began");
    let described = manager.describe(id, "SELECT ID, NAME FROM PLANNED").unwrap();
    assert_eq!(described.iter().map(|c| c.name.as_deref()).collect::<Vec<_>>(), [Some("ID"), Some("NAME")]);
    let plan = column(&manager, id, "EXPLAIN ANALYZE SELECT ID FROM PLANNED");
    assert!(plan.iter().flatten().any(|l| l.trim().starts_with("-- ran: 2 rows")), "{plan:?}");
    manager.close(id).unwrap();
}

/// [DESIGN] D59 [DOC operator/04-settings.md SET DATABASE] The database's
/// settings are read and changed as on a server, SET DATABASE kept with
/// it; the server's own views are absent, not failed.
pub fn settings_change_as_on_a_server(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    let settings = admin::read(&manager, id, View::Settings).unwrap();
    assert!(settings.rows.len() > 10);
    run(&manager, id, "SET DATABASE CHECKPOINT.AFTER_BYTES = 33554432").unwrap();
    let after = column(&manager, id, "SELECT SETTING_VALUE FROM INFORMATION_SCHEMA.SETTINGS WHERE SETTING_NAME = 'CHECKPOINT.AFTER_BYTES'");
    assert_eq!(after, [Some("33554432".to_owned())]);
    assert!(admin::read(&manager, id, View::Connections).unwrap().absent);
    assert!(!admin::read(&manager, id, View::Extensions).unwrap().absent);
    manager.close(id).unwrap();
}

/// [DESIGN] D59 [RULE] R-SAFE-5 Each embedded database's session has a
/// worker of its own, named as one, held by the manager; reconnecting
/// starts a new session of the same database; cancelling with nothing
/// running harms nothing.
pub fn each_database_has_a_named_worker(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let (a, b) = (connected(scratch, &manager), connected(scratch, &manager));
    let names: Vec<String> = manager.threads().into_iter().map(|t| t.name).collect();
    assert_eq!(names, [format!("{EMBEDDED_PREFIX}{a}"), format!("{EMBEDDED_PREFIX}{b}")]);
    run(&manager, a, "CREATE TABLE KEPT (N INTEGER)").unwrap();
    manager.cancel(a).unwrap();
    manager.ping(a).unwrap();
    let session = manager.reconnect(a).unwrap();
    assert!(!session.transaction.active);
    assert_eq!(column(&manager, a, "SELECT COUNT(*) FROM KEPT"), [Some("0".to_owned())]);
    manager.close_all();
    assert_eq!(manager.threads(), []);
}

/// [DESIGN] D59 [DOC client/06-embedding.md Prepared statements] A
/// read-only connection's transactions begin READ ONLY, and it explains a
/// data change, which runs nothing (D70); a procedure's output
/// parameters come as a row; a statement's columns and parameters are
/// described, never run.
pub fn read_only_runs_and_a_procedures_outputs(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let dir = scratch.path("outputs");
    let id = open(&manager, &spec(&dir, true)).unwrap().connection;
    manager.set_autocommit(id, true).unwrap();
    run(&manager, id, "CREATE TABLE ORDERS (ID INTEGER, QUANTITY INTEGER)").unwrap();
    run(&manager, id, "INSERT INTO ORDERS VALUES (1, 5), (2, 7)").unwrap();
    run(&manager, id, "CREATE PROCEDURE PLACED (OUT N INTEGER) READS SQL DATA SELECT COUNT(*) INTO N FROM ORDERS").unwrap();
    let RunAnswer::Ran(ran) = manager.run_with(id, ("CALL PLACED(?)", &[]), true).unwrap() else { panic!("asked") };
    let Outcome::Rows { page, .. } = ran.outcome else { panic!("no outputs: {:?}", ran.outcome) };
    assert_eq!(page.rows, [[Some("2".to_owned())]]);
    manager.close(id).unwrap();
    let guards = turborel_studio_core::guard::policy::Guards { read_only: true, ..Default::default() };
    let reader = manager.open_embedded(&spec(&dir, false), guards).unwrap().connection;
    let ran = run(&manager, reader, "SELECT COUNT(*) FROM ORDERS").unwrap();
    assert!(ran.session.transaction.read_only, "{:?}", ran.session.transaction);
    // Plain EXPLAIN of a change runs nothing, so a read-only connection runs it (D70).
    let plan = column(&manager, reader, "EXPLAIN DELETE FROM ORDERS WHERE ID = 1");
    assert!(plan.iter().flatten().any(|l| l.starts_with("Delete from")), "{plan:?}");
    manager.ping(reader).unwrap();
    manager.close(reader).unwrap();
}

/// [DESIGN] D59 [RULE] R-ERR-2 Each request refused is told as of a
/// server's connection: a statement that cannot be prepared, a result or
/// value not open, a file not written; a connection closed with its
/// transaction open rolls it back.
pub fn refusals_are_told_and_an_open_transaction_undone(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let dir = scratch.path("refusals");
    let id = open(&manager, &spec(&dir, true)).unwrap().connection;
    assert!(manager.describe(id, "SELECT * FROM NOPE").is_err());
    assert!(manager.parameters(id, "SELEC 1").is_err());
    assert_eq!(manager.value(id, 99, (0, 0)).unwrap_err().sqlstate, "TB910");
    assert_eq!(manager.close_result(id, 99).unwrap_err().sqlstate, "TB910");
    let Outcome::Rows { result, .. } = run(&manager, id, "VALUES (1)").unwrap().outcome else { panic!("no rows") };
    assert_eq!(manager.value(id, result, (0, 0)).unwrap_err().sqlstate, "TB910");
    let missing = scratch.path("none").join("rows.csv");
    assert_eq!(manager.export(id, "VALUES (1)", (&missing, ExportFormat::Csv)).unwrap_err().sqlstate, "TB910");
    assert!(manager.import(id, import_spec(&missing, &[None], (1, false)), false).is_err());
    run(&manager, id, "CREATE TABLE KEPT (N INTEGER)").unwrap();
    run(&manager, id, "COMMIT").unwrap();
    run(&manager, id, "INSERT INTO KEPT VALUES (1)").unwrap();
    manager.close(id).unwrap();
    let again = open(&manager, &spec(&dir, false)).unwrap().connection;
    assert_eq!(column(&manager, again, "SELECT COUNT(*) FROM KEPT"), [Some("0".to_owned())]);
    manager.close(again).unwrap();
}

/// [DESIGN] D61 [DOC sql/statements/explain.md EXPLAIN ANALYZE of a data
/// change] EXPLAIN ANALYZE runs a data change for real; rolled back to a
/// savepoint set before it, as Studio rolls it back, it leaves nothing.
pub fn an_analyzed_change_is_rolled_back(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    run(&manager, id, "CREATE TABLE OFFERS (ID INTEGER, PRICE INTEGER)").unwrap();
    run(&manager, id, "INSERT INTO OFFERS VALUES (1, 10), (2, 60)").unwrap();
    manager.set_autocommit(id, false).unwrap();
    run(&manager, id, "SAVEPOINT STUDIO_ANALYZE").unwrap();
    let plan = column(&manager, id, "EXPLAIN ANALYZE UPDATE OFFERS SET PRICE = PRICE + 1 WHERE PRICE <= 50");
    assert!(plan.iter().flatten().any(|l| l.contains("actual rows changed=1")), "{plan:?}");
    run(&manager, id, "ROLLBACK TO SAVEPOINT STUDIO_ANALYZE").unwrap();
    run(&manager, id, "ROLLBACK").unwrap();
    assert_eq!(column(&manager, id, "SELECT PRICE FROM OFFERS WHERE ID = 1"), [Some("10".to_owned())]);
    manager.close(id).unwrap();
}

/// The number of 38 digits, Turborel's most, of the round trips.
const WIDE: &str = "12345678901234567890123456789012345678";

/// [DESIGN] D59 [DOC sql/02-data-types.md Numbers] A number of 38 digits
/// round-trips exactly through the grid, an edit by parameters and an
/// export, never through a float.
pub fn a_38_digit_number_round_trips(scratch: &Scratch) {
    let (manager, _) = scratch.manager();
    let id = connected(scratch, &manager);
    run(&manager, id, "CREATE TABLE WIDE (ID INTEGER PRIMARY KEY, N NUMERIC(38,0), D DECIMAL(38,10))").unwrap();
    let fraction = "1234567890123456789012345678.0123456789";
    let values = [Some("1".to_owned()), Some(WIDE.to_owned()), Some(fraction.to_owned())];
    let RunAnswer::Ran(_) = manager.run_with(id, ("INSERT INTO WIDE VALUES (?, ?, ?)", &values), false).unwrap() else { panic!("asked") };
    let Outcome::Rows { page, columns, .. } = run(&manager, id, "SELECT N, D FROM WIDE").unwrap().outcome else { panic!("no rows") };
    assert_eq!(page.rows, [[Some(WIDE.to_owned()), Some(fraction.to_owned())]]);
    assert_eq!(columns[0].type_written, "NUMERIC(38,0)");
    let edited = "-99999999999999999999999999999999999999";
    let RunAnswer::Ran(_) =
        manager.run_with(id, ("UPDATE WIDE SET N = ? WHERE ID = ?", &[Some(edited.to_owned()), Some("1".to_owned())]), false).unwrap()
    else {
        panic!("asked")
    };
    assert_eq!(column(&manager, id, "SELECT N FROM WIDE"), [Some(edited.to_owned())]);
    let csv = scratch.path("wide").with_extension("csv");
    assert_eq!(manager.export(id, "SELECT N, D FROM WIDE", (&csv, ExportFormat::Csv)).unwrap(), 1);
    assert_eq!(std::fs::read_to_string(&csv).unwrap().lines().nth(1), Some(format!("{edited},{fraction}").as_str()));
    manager.close(id).unwrap();
}
