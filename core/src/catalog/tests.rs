//! The catalog's own helpers.

use super::type_text;

/// [DOC sql/02-data-types.md Data Types] A type of the Information Schema's
/// parts is written as SQL writes it.
#[test]
fn types_are_written_as_sql_writes_them() {
    assert_eq!(type_text("CHARACTER VARYING", Some("20"), None, None), "CHARACTER VARYING(20)");
    assert_eq!(type_text("DECIMAL", None, Some("9"), Some("2")), "DECIMAL(9,2)");
    assert_eq!(type_text("INTEGER", None, Some("10"), Some("0")), "INTEGER");
    assert_eq!(type_text("DATE", None, None, None), "DATE");
}

/// [DESIGN] D87 [DOC operator/05-users.md Pinned users]: the users
/// USERS.PINNED names, by commas, are read as SQL writes names: a regular
/// one folded to upper case, a delimited one as written, empties left out.
#[test]
fn the_pinned_users_are_read_as_names() {
    assert_eq!(super::read::pinned_names(" svc, \"Svc\" ,,\"a\"\"b\""), ["SVC", "Svc", "a\"b"]);
    assert_eq!(super::read::pinned_names(""), Vec::<String>::new());
}
