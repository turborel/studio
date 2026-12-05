//! The acts of a database kept in a store (RULES.md D88): a copy made of
//! it, as of the log's end, a restore point, a position or a time, and a
//! copy dropped, every object of its own with it
//! (`[DOC operator/12-stores.md Copies]`,
//! `[DOC operator/12-stores.md Dropping copies and sweeping]`).

use serde::{Deserialize, Serialize};

use super::{literal, name, refused};
use crate::error::Result;

/// The longest location of a copy, in characters.
const MAX_LOCATION_CHARS: usize = 4096;

/// The point a copy is made as of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "at", deny_unknown_fields)]
pub enum CopyPoint {
    /// The log's end.
    End,
    /// A restore point, by its name.
    RestorePoint {
        /// Its name.
        name: String,
    },
    /// A position of the log.
    Position {
        /// The position.
        position: u64,
    },
    /// A time, as TIMESTAMP's literal writes it.
    Timestamp {
        /// The time.
        timestamp: String,
    },
}

/// A copy made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CreateCopy {
    /// Its directory, relative to the database's or whole.
    pub location: String,
    /// As of when.
    pub point: CopyPoint,
}

/// `location`, checked: of 1 to `MAX_LOCATION_CHARS` characters, none
/// control, as a literal.
fn location(location: &str) -> Result<String> {
    let count = location.chars().count();
    if !(1..=MAX_LOCATION_CHARS).contains(&count) || location.chars().any(char::is_control) {
        return Err(refused("a copy's location is 1 to 4096 characters, none of them control"));
    }
    Ok(literal(location))
}

/// The CREATE DATABASE COPY of `c`.
pub(super) fn create(c: &CreateCopy) -> Result<String> {
    let at = match &c.point {
        CopyPoint::End => String::new(),
        CopyPoint::RestorePoint { name: n } => format!(" AS OF RESTORE POINT {}", name(n, 1)?),
        CopyPoint::Position { position } => format!(" AS OF POSITION {position}"),
        CopyPoint::Timestamp { timestamp } => format!(" AS OF TIMESTAMP {}", location(timestamp)?),
    };
    Ok(format!("CREATE DATABASE COPY {}{at}", location(&c.location)?))
}

/// The DROP DATABASE COPY of `copy`.
pub(super) fn drop(copy: &str) -> Result<String> {
    Ok(format!("DROP DATABASE COPY {}", location(copy)?))
}

/// The ALTER DATABASE REPLICATION MEMBERS of `members`, each
/// `<n>=<host>:<port>` by commas, written as a literal, the server reading
/// it.
pub(super) fn members(members: &str) -> Result<String> {
    if members.trim().is_empty() || members.chars().any(char::is_control) || members.chars().count() > MAX_LOCATION_CHARS {
        return Err(refused("name the members as 1=host:port,2=host:port"));
    }
    Ok(format!("ALTER DATABASE REPLICATION MEMBERS {}", literal(members.trim())))
}
