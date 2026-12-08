//! A database's script, as SCRIPT DATABASE gives it, written.

use turborel::value::Value;

use super::{line, sets_archive, statement};

/// [DESIGN] D91 [DOC sql/statements/script-database.md SYNOPSIS]: SCRIPT
/// DATABASE of every schema, of the schemas named, delimited, and WITH
/// DATA.
#[test]
fn the_statement_names_its_schemas_and_data() {
    assert_eq!(statement(&[], false).unwrap(), "SCRIPT DATABASE");
    assert_eq!(statement(&["ANN".into(), "a\"b".into()], true).unwrap(), "SCRIPT DATABASE SCHEMA \"ANN\", \"a\"\"b\" WITH DATA");
    assert!(statement(&["A\0".into()], false).is_err());
}

/// [DESIGN] D91 [DOC sql/statements/script-database.md DESCRIPTION]: each
/// row's statement, its fifth column, is written ended by a semicolon,
/// one already ended so kept; a row of no statement is none.
#[test]
fn each_row_is_its_statement_ended() {
    let row = |s: Value| vec![Value::Null, Value::Null, Value::Null, Value::Null, s];
    assert_eq!(line(&row(Value::Char("CREATE SCHEMA ANN".into())), false).as_deref(), Some("CREATE SCHEMA ANN;\n\n"));
    assert_eq!(line(&row(Value::Char("COMMIT; ".into())), false).as_deref(), Some("COMMIT;\n\n"));
    assert_eq!(line(&row(Value::Null), false), None);
    assert_eq!(line(&[Value::Null], false), None);
}

/// [DESIGN] D91: a whole database's script sets its ARCHIVE settings as
/// they were given at start; run into another database they would send its
/// log to the source's archive, so each is left out unless asked for, and
/// no other setting is.
#[test]
fn the_archives_settings_are_left_out_unless_asked() {
    let row = |s: &str| vec![Value::Null, Value::Null, Value::Null, Value::Null, Value::Char(s.into())];
    let target = "SET DATABASE ARCHIVE.TARGET = 'dir:/srv/archive'";
    assert_eq!(line(&row(target), false), None);
    assert_eq!(line(&row(target), true).as_deref(), Some("SET DATABASE ARCHIVE.TARGET = 'dir:/srv/archive';\n\n"));
    assert!(sets_archive("set  database archive.mode = 'ON'"));
    assert!(!sets_archive("SET DATABASE LOCKS.TIMEOUT_MS = 5000"));
    assert!(!sets_archive("SET ARCHIVE.MODE = 'ON'"));
    assert!(line(&row("SET DATABASE LOCKS.TIMEOUT_MS = 5000"), false).is_some());
}
