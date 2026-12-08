//! Rows read whole through a cursor, each large object by its locator
//! read whole, for a script: a table's rows written as INSERTs
//! (RULES.md D65), and the script of a database the server writes,
//! SCRIPT DATABASE (D91), its statements written in order to a file
//! ([DOC sql/statements/script-database.md DESCRIPTION]).

use std::io::Write;

use turborel::value::Value;
use turborel_client::agent::Connected;
use turborel_client::statements::Statement;

use crate::connections::pages::PAGE_ROWS;
use crate::connections::values::CHUNK_BYTES;
use crate::error::{Result, StudioError};

/// The rows of `statement`'s cursor, each large object read whole, given
/// `each` a page at a time.
///
/// # Errors
///
/// The server's failure; a large object too long to read whole.
pub(crate) fn rows_whole(connection: &mut Connected, statement: &Statement, each: &mut dyn FnMut(&[Value])) -> Result<()> {
    let mut batch = connection.open_cursor(statement, &[], PAGE_ROWS)?;
    loop {
        for row in batch.rows {
            let row = row.into_iter().map(|v| whole_value(connection, v)).collect::<Result<Vec<_>>>()?;
            each(&row);
        }
        if !batch.more {
            return Ok(());
        }
        batch = connection.fetch(statement, PAGE_ROWS)?;
    }
}

/// `v`, a large object by its locator read whole, held inline.
fn whole_value(connection: &mut Connected, v: Value) -> Result<Value> {
    let Value::Lob(lob) = &v else { return Ok(v) };
    if lob.inline().is_some() {
        return Ok(v);
    }
    crate::connections::scripted::readable(lob.octets())?;
    let mut bytes = Vec::new();
    while u64::try_from(bytes.len()).unwrap_or(u64::MAX) < lob.octets() {
        let from = u64::try_from(bytes.len()).unwrap_or(u64::MAX);
        let chunk = connection.read_lob(lob, (from, lob.octets().saturating_sub(from).min(CHUNK_BYTES)), false)?;
        if chunk.is_empty() {
            break;
        }
        bytes.extend(chunk);
    }
    Ok(crate::connections::scripted::whole(lob.kind(), &bytes))
}

/// The column of a script's row that holds its statement, after PHASE,
/// OBJECT_KIND, OBJECT_SCHEMA and OBJECT_NAME.
const STATEMENT: usize = 4;

/// What a database's script begins with.
const HEADER: &str = "-- The statements SCRIPT DATABASE gave, in order: run them as the database's owner in an empty database.\n\n";

/// SCRIPT DATABASE of `schemas`, every schema but the system's if none,
/// WITH DATA if `data`.
///
/// # Errors
///
/// SQLCODE -910 of a schema's name that holds a NUL.
pub fn statement(schemas: &[String], data: bool) -> Result<String> {
    let mut sql = "SCRIPT DATABASE".to_owned();
    if !schemas.is_empty() {
        let mut names = Vec::with_capacity(schemas.len());
        for schema in schemas {
            if schema.contains('\0') {
                return Err(StudioError::misuse("[DESIGN] a schema's name holds no NUL"));
            }
            names.push(format!("\"{}\"", schema.replace('"', "\"\"")));
        }
        sql.push_str(" SCHEMA ");
        sql.push_str(&names.join(", "));
    }
    if data {
        sql.push_str(" WITH DATA");
    }
    Ok(sql)
}

/// Whether `statement` sets one of the database's ARCHIVE settings, as
/// a whole database's script writes them as the database was started:
/// run into another database, it would send that one's log to the same
/// archive as the source's.
pub fn sets_archive(statement: &str) -> bool {
    let words: Vec<&str> = statement.split_whitespace().take(3).collect();
    matches!(words.as_slice(), [set, database, name, ..]
        if set.eq_ignore_ascii_case("SET") && database.eq_ignore_ascii_case("DATABASE")
            && name.get(..8).is_some_and(|p| p.eq_ignore_ascii_case("ARCHIVE.")))
}

/// A script's row as the line it is written as: its statement, ended by
/// a semicolon, then a blank line; none of a row with no statement, nor,
/// unless `archive`, of one that sets an ARCHIVE setting.
pub fn line(row: &[Value], archive: bool) -> Option<String> {
    let text = match row.get(STATEMENT)? {
        Value::Null => return None,
        Value::Lob(lob) => String::from_utf8_lossy(lob.inline()?).into_owned(),
        other => other.to_string(),
    };
    let text = text.trim_end();
    if !archive && sets_archive(text) {
        return None;
    }
    Some(if text.ends_with(';') { format!("{text}\n\n") } else { format!("{text};\n\n") })
}

/// Writes to `path` each statement of the rows `read` gives the sink it
/// is handed, in order, after a line that says what they are, those that
/// set an ARCHIVE setting left out unless `archive`: how many.
///
/// # Errors
///
/// The rows' failure, as of a user who is not the owner nor holds
/// BACKUP; the file's.
pub(crate) fn write_with(
    (path, archive): (&std::path::Path, bool),
    read: impl FnOnce(&mut dyn FnMut(&[Value])) -> Result<()>,
) -> Result<u64> {
    let failed = |e: std::io::Error| StudioError::misuse(format!("[DESIGN] cannot write {}: {e}", path.display()));
    let mut file = std::io::BufWriter::new(std::fs::File::create(path).map_err(failed)?);
    file.write_all(HEADER.as_bytes()).map_err(failed)?;
    let mut count = 0_u64;
    let mut wrote: std::io::Result<()> = Ok(());
    read(&mut |row| {
        if let (Ok(()), Some(text)) = (&wrote, line(row, archive)) {
            wrote = file.write_all(text.as_bytes());
            count = count.saturating_add(1);
        }
    })?;
    wrote.map_err(failed)?;
    file.flush().map_err(failed)?;
    Ok(count)
}

/// Runs `sql`, a SCRIPT DATABASE, on `connection` and writes each of its
/// statements to `path`, in order: how many. The server runs it as a
/// direct statement, its rows streamed; a row whose statement came as a
/// large object by its locator, and each after it, is held until the
/// rows end, and its statement then read whole.
///
/// # Errors
///
/// As `write_with`'s.
pub(crate) fn write(connection: &mut Connected, sql: &str, (path, archive): (&std::path::Path, bool)) -> Result<u64> {
    write_with((path, archive), |sink| {
        let mut held = Held { sink, held: Vec::new() };
        connection.query_into(sql, &mut held)?;
        for row in std::mem::take(&mut held.held) {
            let row = row.into_iter().map(|v| whole_value(connection, v)).collect::<Result<Vec<_>>>()?;
            (held.sink)(&row);
        }
        Ok(())
    })
}

/// A script's rows as they stream: each written at once, until one whose
/// statement is a large object by its locator, read only once the rows
/// end, from which each is held, so the order stays.
struct Held<'a> {
    sink: &'a mut dyn FnMut(&[Value]),
    held: Vec<Vec<Value>>,
}

impl turborel_client::connection::Sink for Held<'_> {
    fn columns(&mut self, _: &[turborel_client::Column]) {}

    fn rows(&mut self, rows: &[turborel::storage::Row]) {
        for row in rows {
            let by_locator = matches!(row.get(STATEMENT), Some(Value::Lob(lob)) if lob.inline().is_none());
            if self.held.is_empty() && !by_locator {
                (self.sink)(row);
            } else {
                self.held.push(row.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests;
