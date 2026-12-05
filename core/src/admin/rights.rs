//! The acts of a user's standing and of privileges on many objects at
//! once (RULES.md D87): a user protected from every holder of USER_ADMIN,
//! or no more; the log of its statements turned on or off; its
//! certificates issued before now refused, or none; and privileges granted
//! or revoked on all, or the future, tables, views or sequences of a
//! schema, of every schema, or of the schemas a user owns
//! (`[DOC operator/05-users.md Protected users]`,
//! `[DOC operator/05-users.md A user's log of statements]`,
//! `[DOC operator/05-users.md Certificates issued before a time]`,
//! `[DOC sql/statements/grant.md Privileges on a schema's future objects]`).

use serde::{Deserialize, Serialize};

use super::{behaviour, grantee, name, refused};
use crate::error::Result;

/// A user protected, or no more.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Protect {
    /// The user.
    pub name: String,
    /// Whether it is protected.
    pub protected: bool,
}

/// A user's log of statements turned on or off.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StatementLog {
    /// The user.
    pub name: String,
    /// Whether it is on.
    pub on: bool,
}

/// A user's certificates issued before now refused, or none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Cutoff {
    /// The user.
    pub name: String,
    /// Whether those issued before now are refused; else none is.
    pub refuse: bool,
}

/// A privilege on objects of a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ObjectPrivilege {
    /// SELECT.
    Select,
    /// INSERT.
    Insert,
    /// UPDATE.
    Update,
    /// DELETE.
    Delete,
    /// REFERENCES.
    References,
    /// TRIGGER.
    Trigger,
    /// USAGE, of sequences.
    Usage,
}

impl ObjectPrivilege {
    /// The privilege as written.
    fn sql(self) -> &'static str {
        match self {
            ObjectPrivilege::Select => "SELECT",
            ObjectPrivilege::Insert => "INSERT",
            ObjectPrivilege::Update => "UPDATE",
            ObjectPrivilege::Delete => "DELETE",
            ObjectPrivilege::References => "REFERENCES",
            ObjectPrivilege::Trigger => "TRIGGER",
            ObjectPrivilege::Usage => "USAGE",
        }
    }
}

/// The kind of objects a grant on many is of.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Objects {
    /// TABLES.
    Tables,
    /// VIEWS.
    Views,
    /// SEQUENCES.
    Sequences,
}

/// The schemas a grant on many objects is of.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", tag = "of", deny_unknown_fields)]
pub enum Scope {
    /// One schema.
    Schema {
        /// Its name.
        name: String,
    },
    /// Every schema of the database.
    AllSchemas,
    /// The schemas a user owns.
    OwnedBy {
        /// The user.
        user: String,
    },
}

/// Privileges on all, or the future, objects of a kind of some schemas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OnObjects {
    /// The privileges.
    pub privileges: Vec<ObjectPrivilege>,
    /// Whether of the objects created from now on; else of those there.
    pub future: bool,
    /// Their kind.
    pub objects: Objects,
    /// Their schemas.
    pub scope: Scope,
    /// To or from whom: a user, a role or PUBLIC.
    pub grantee: String,
    /// Of a grant, WITH GRANT OPTION; of a revoke, CASCADE.
    pub option: bool,
}

/// `ALTER USER` of `name`, then `rest`.
fn alter(user: &str, rest: &str) -> Result<String> {
    Ok(format!("ALTER USER {} {rest}", name(user, 1)?))
}

/// The statement of `p`.
pub(super) fn protect(p: &Protect) -> Result<String> {
    alter(&p.name, if p.protected { "PROTECTED" } else { "NOT PROTECTED" })
}

/// The statement of `l`.
pub(super) fn statement_log(l: &StatementLog) -> Result<String> {
    alter(&l.name, if l.on { "SET STATEMENT LOG ON" } else { "SET STATEMENT LOG OFF" })
}

/// The statement of `c`.
pub(super) fn cutoff(c: &Cutoff) -> Result<String> {
    alter(&c.name, if c.refuse { "REFUSE CERTIFICATES ISSUED BEFORE CURRENT_TIMESTAMP" } else { "REFUSE NO CERTIFICATES" })
}

/// `<schema object set>`'s text of `o`: ALL or FUTURE objects IN a scope.
fn object_set(o: &OnObjects) -> Result<String> {
    if o.privileges.is_empty() {
        return Err(refused("choose a privilege at least"));
    }
    let kind = match o.objects {
        Objects::Tables => "TABLES",
        Objects::Views => "VIEWS",
        Objects::Sequences => "SEQUENCES",
    };
    let scope = match &o.scope {
        Scope::Schema { name: n } => format!("SCHEMA {}", name(n, 2)?),
        Scope::AllSchemas => "ALL SCHEMAS".to_owned(),
        Scope::OwnedBy { user } => format!("SCHEMAS OWNED BY {}", name(user, 1)?),
    };
    let privileges: Vec<&str> = o.privileges.iter().map(|p| p.sql()).collect();
    Ok(format!("{} ON {} {kind} IN {scope}", privileges.join(", "), if o.future { "FUTURE" } else { "ALL" }))
}

/// The GRANT of `o`.
pub(super) fn grant(o: &OnObjects) -> Result<String> {
    Ok(format!("GRANT {} TO {}{}", object_set(o)?, grantee(&o.grantee)?, if o.option { " WITH GRANT OPTION" } else { "" }))
}

/// The REVOKE of `o`.
pub(super) fn revoke(o: &OnObjects) -> Result<String> {
    Ok(format!("REVOKE {} FROM {} {}", object_set(o)?, grantee(&o.grantee)?, behaviour(o.option)))
}
