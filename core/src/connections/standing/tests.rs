//! The standing as its views' rows give it, and when it is read again.

use super::{Kept, MAX_ROLES, Standing, sql};
use crate::connections::cells::Cell;
use crate::error::{Result, StudioError};

/// The rows of each query, as a server of `users`, `applicable` and
/// `administrable` would give them.
fn reader(users: Vec<Vec<Cell>>, applicable: &[&str], administrable: &[&str]) -> impl FnMut(&str) -> Result<Vec<Vec<Cell>>> {
    let column = |names: &[&str]| names.iter().map(|n| vec![Some((*n).to_owned())]).collect::<Vec<_>>();
    let (applicable, administrable) = (column(applicable), column(administrable));
    move |query| match query {
        sql::USERS => Ok(users.clone()),
        sql::APPLICABLE => Ok(applicable.clone()),
        sql::ADMINISTRABLE => Ok(administrable.clone()),
        other => panic!("not a query of the standing: {other}"),
    }
}

/// [DESIGN] D82 [DOC sql/07-information-schema.md This implementation's own views *(extension)*]:
/// the owner's row of USERS makes it the owner; CREATE_ROLE, MONITOR,
/// BACKUP, USER_ADMIN, OPERATOR and REPLICATION_ADMIN each give their own
/// ([DESIGN] D87), the roles administered are named, and the
/// current role rides on the user's row.
#[test]
fn each_view_gives_its_part_of_the_standing() {
    let yes = |v: &str| Some(v.to_owned());
    let owner = Standing::read(&mut reader(vec![vec![yes("YES"), yes("NO")]], &[], &["AUDITORS"])).unwrap();
    assert_eq!(owner, Standing { owner: true, administers: vec!["AUDITORS".into()], ..Standing::default() });
    let creator = Standing::read(&mut reader(vec![vec![yes("NO "), yes("YES"), yes("CLERK")]], &["MONITOR", "BACKUP"], &[])).unwrap();
    assert_eq!(creator, Standing { create_role: true, monitor: true, backup: true, role: Some("CLERK".into()), ..Standing::default() });
    let admins = Standing::read(&mut reader(vec![vec![yes("NO")]], &["USER_ADMIN", "OPERATOR", "REPLICATION_ADMIN"], &[])).unwrap();
    assert_eq!(admins, Standing { user_admin: true, operator: true, replication_admin: true, ..Standing::default() });
    let plain = Standing::read(&mut reader(vec![vec![None, None]], &[], &[])).unwrap();
    assert_eq!(plain, Standing::default());
    assert_eq!(Standing::read(&mut reader(Vec::new(), &[], &[])).unwrap(), Standing::default(), "no row of the user: nothing");
}

/// [DESIGN] D82: a view the server has not fails the read, and nothing is
/// assumed of it.
#[test]
fn a_view_not_there_fails_the_read() {
    let mut failing = |_: &str| -> Result<Vec<Vec<Cell>>> { Err(StudioError::new(-103, "42000", "no table USERS")) };
    assert_eq!(Standing::read(&mut failing).unwrap_err().sqlcode, -103);
}

/// [DESIGN] D82 [RULE] R-SAFE-3: the roles administered are fetched at
/// most as many as the catalog's lists.
#[test]
fn the_roles_administered_are_bounded() {
    assert!(sql::ADMINISTRABLE.ends_with(&format!("FETCH FIRST {MAX_ROLES} ROWS ONLY")));
}

/// [DESIGN] D82 [DOC sql/statements/set-role.md DESCRIPTION]: the standing
/// is read again after SET ROLE, and after the transaction a read of it
/// was made in ends, which may have rolled back what changed it.
#[test]
fn the_standing_is_read_again_when_it_may_have_changed() {
    let mut kept = Kept::default();
    assert!(kept.wanted("SET ROLE 'CLERK'", false));
    assert!(!kept.wanted("SELECT 1 FROM T", false));
    kept.keep(Some(Standing::default()), true);
    assert_eq!(kept.standing(), Some(Standing::default()));
    assert!(!kept.wanted("SELECT 1 FROM T", true), "the transaction goes on");
    assert!(kept.wanted("ROLLBACK", false), "the transaction it was read in ended");
    kept.keep(None, false);
    assert_eq!(kept.standing(), None);
    assert!(!kept.wanted("COMMIT", false));
}
