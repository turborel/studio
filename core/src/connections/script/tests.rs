//! A database's script, as SCRIPT DATABASE gives it, written.

use turborel::value::Value;

use super::{line, statement};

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
    assert_eq!(line(&row(Value::Char("CREATE SCHEMA ANN".into()))).as_deref(), Some("CREATE SCHEMA ANN;\n\n"));
    assert_eq!(line(&row(Value::Char("COMMIT; ".into()))).as_deref(), Some("COMMIT;\n\n"));
    assert_eq!(line(&row(Value::Null)), None);
    assert_eq!(line(&[Value::Null]), None);
}
