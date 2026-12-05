//! The session's standing (RULES.md D82): what the server would let the
//! session do, read of the server's own views as the connection opens and
//! after a statement that may change it, so the window offers what the
//! server would allow and nothing only to fail. It is never a boundary of
//! its own: the server decides each statement.
//!
//! Three small reads, each of one view: USERS's row of the session's
//! user, IS_OWNER and CREATE_ROLE, which a user sees of itself, and with
//! them the session's CURRENT_ROLE
//! (`[DOC sql/07-information-schema.md This implementation's own views *(extension)*]`);
//! APPLICABLE_ROLES, whether the roles of every database, MONITOR,
//! BACKUP, USER_ADMIN, OPERATOR and REPLICATION_ADMIN, are applicable
//! (`[DOC operator/11-monitoring.md Who sees what]`,
//! `[DOC operator/05-users.md Managing users without the owner]`,
//! `[DOC operator/05-users.md Running the database without the owner]`,
//! `[DOC operator/05-users.md Managing replication without the owner]`); and
//! ADMINISTRABLE_ROLE_AUTHORIZATIONS, the roles the session may grant,
//! revoke and drop (`[DOC sql/07-information-schema.md The views]`).

use serde::Serialize;

use crate::connections::cells::Cell;
use crate::error::Result;
use crate::guard::classify::changes_standing;

/// The queries of the standing, each a read of one view of the
/// Information Schema.
pub mod sql {
    /// The session's user's row of USERS: whether it owns the database,
    /// and whether it may create a role. A user other than the owner sees
    /// its own row alone; CURRENT_USER is still the user after SET ROLE
    /// (`[DOC sql/statements/set-role.md DESCRIPTION]`).
    /// CURRENT_ROLE, the role SET ROLE set, or null, rides on the same row.
    pub const USERS: &str = "SELECT IS_OWNER, CREATE_ROLE, CURRENT_ROLE FROM INFORMATION_SCHEMA.USERS WHERE USER_NAME = CURRENT_USER";
    /// Which of the roles of every database are applicable to the
    /// session: MONITOR, BACKUP, USER_ADMIN, OPERATOR and
    /// REPLICATION_ADMIN.
    pub const APPLICABLE: &str = "SELECT DISTINCT ROLE_NAME FROM INFORMATION_SCHEMA.APPLICABLE_ROLES \
         WHERE ROLE_NAME IN ('MONITOR', 'BACKUP', 'USER_ADMIN', 'OPERATOR', 'REPLICATION_ADMIN')";
    /// The roles the session may grant, revoke and drop, at most
    /// `MAX_ROLES` of them.
    pub const ADMINISTRABLE: &str = "SELECT DISTINCT ROLE_NAME FROM INFORMATION_SCHEMA.ADMINISTRABLE_ROLE_AUTHORIZATIONS ORDER BY ROLE_NAME FETCH FIRST 20000 ROWS ONLY";
}

/// The most roles the standing names as administered, as its query
/// fetches them: the catalog's bound of a list (RULES.md D33).
pub const MAX_ROLES: u32 = crate::catalog::MAX_ROWS;
/// The role that shows every session and statement, if the owner created
/// it (`[DOC operator/11-monitoring.md Who sees what]`).
pub const MONITOR: &str = "MONITOR";
/// The role of backups, of every database.
pub const BACKUP: &str = "BACKUP";
/// The role that manages users but the owner, the holders and those
/// beyond its reach (RULES.md D87).
pub const USER_ADMIN: &str = "USER_ADMIN";
/// The role that runs the database for its owner: the operator's
/// settings, the primary moved, copies made and dropped (RULES.md D87).
pub const OPERATOR: &str = "OPERATOR";
/// The role that changes the replica group's members and moves its
/// primary (RULES.md D87).
pub const REPLICATION_ADMIN: &str = "REPLICATION_ADMIN";
/// The value of a column of USERS that is true.
const YES: &str = "YES";

/// What the server would let the session do, as its views tell it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
#[expect(clippy::struct_excessive_bools, reason = "each a YES or NO of a view of the server, apart from the others")]
pub struct Standing {
    /// Whether the session's user owns the database: USERS's IS_OWNER.
    pub owner: bool,
    /// Whether it may create a role: USERS's CREATE_ROLE.
    pub create_role: bool,
    /// Whether the role MONITOR is applicable to it. One another user
    /// created gives nothing on the server, which a non-owner cannot
    /// tell, so the window offers what MONITOR would show.
    pub monitor: bool,
    /// Whether the role BACKUP is applicable to it.
    pub backup: bool,
    /// Whether the role USER_ADMIN is applicable to it.
    pub user_admin: bool,
    /// Whether the role OPERATOR is applicable to it.
    pub operator: bool,
    /// Whether the role REPLICATION_ADMIN is applicable to it.
    pub replication_admin: bool,
    /// The roles it may grant, revoke and drop, by name, in order.
    pub administers: Vec<String>,
    /// The session's current role, the one SET ROLE set, if any
    /// (`[DOC sql/statements/set-role.md DESCRIPTION]`).
    pub role: Option<String>,
}

impl Standing {
    /// The standing read by `rows`, which gives the rows of each query of
    /// [`sql`] in the session.
    ///
    /// # Errors
    ///
    /// The first read's failure, as of a server that has not the view.
    pub fn read(rows: &mut dyn FnMut(&str) -> Result<Vec<Vec<Cell>>>) -> Result<Standing> {
        let users = rows(sql::USERS)?;
        let applicable = names(rows(sql::APPLICABLE)?);
        let administers = names(rows(sql::ADMINISTRABLE)?);
        let user = users.first();
        let yes = |at: usize| user.and_then(|row| row.get(at)).and_then(Option::as_deref).is_some_and(|v| v.trim() == YES);
        Ok(Standing {
            owner: yes(0),
            create_role: yes(1),
            monitor: applicable.iter().any(|r| r == MONITOR),
            backup: applicable.iter().any(|r| r == BACKUP),
            user_admin: applicable.iter().any(|r| r == USER_ADMIN),
            operator: applicable.iter().any(|r| r == OPERATOR),
            replication_admin: applicable.iter().any(|r| r == REPLICATION_ADMIN),
            administers,
            role: user.and_then(|row| row.get(2)).cloned().flatten(),
        })
    }
}

/// The first cell of each row, of those not null.
fn names(rows: Vec<Vec<Cell>>) -> Vec<String> {
    rows.into_iter().filter_map(|row| row.into_iter().next().flatten()).collect()
}

/// The standing a worker keeps of its session, and when it is read again.
#[derive(Debug, Default)]
pub(crate) struct Kept {
    /// The standing last read; none if it could not be read, as of a
    /// server that has not the views, so the window offers everything and
    /// the server decides.
    standing: Option<Standing>,
    /// Whether it was read in a transaction, which may yet roll back what
    /// changed it, so it is read again once the transaction ends.
    in_transaction: bool,
}

impl Kept {
    /// The standing last read.
    pub(crate) fn standing(&self) -> Option<Standing> {
        self.standing.clone()
    }

    /// Whether the standing is read again after the statement `sql` ran,
    /// `active` whether a transaction is active after it: a statement that
    /// may change it, or the end of the transaction it was read in.
    pub(crate) fn wanted(&self, sql: &str, active: bool) -> bool {
        (self.in_transaction && !active) || changes_standing(sql)
    }

    /// Keeps `read`, the standing read, `active` whether it was read in a
    /// transaction.
    pub(crate) fn keep(&mut self, read: Option<Standing>, active: bool) {
        self.standing = read;
        self.in_transaction = active;
    }
}

#[cfg(test)]
mod tests;
