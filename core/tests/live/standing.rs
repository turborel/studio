//! The live tests of the session's standing (RULES.md D82): read of the
//! server's own views as a connection opens and after a statement that
//! may change it, for the owner, a holder of MONITOR, a user who may
//! create roles and a user of neither.

use turborel_studio_core::catalog::Catalog;
use turborel_studio_core::connections::manager::ConnectionManager;
use turborel_studio_core::connections::standing::Standing;
use turborel_studio_core::events::ConnectionId;
use turborel_studio_core::guard::policy::Guards;
use turborel_studio_core::secret::Secret;

use crate::{Live, no_environment, run};

/// The password of each user these tests make.
const PASSWORD: &str = "a users secret";

/// Runs each of `statements` as the owner, each its own transaction.
fn as_owner(live: &Live, statements: &[&str]) {
    let (manager, _) = live.manager();
    let id = live.owner(&manager);
    manager.set_autocommit(id, true).unwrap();
    for sql in statements {
        run(&manager, id, sql).unwrap_or_else(|e| panic!("{sql}: {}", e.message));
    }
    manager.close(id).unwrap();
}

/// Makes the user `name`, of `PASSWORD`, as the owner.
fn user(name: &str) -> String {
    format!("CREATE USER {name} PASSWORD '{PASSWORD}'")
}

/// A connection of `manager`'s as `name` over TLS.
fn connect_as(live: &Live, manager: &ConnectionManager, name: &str) -> ConnectionId {
    let spec = turborel_studio_core::connections::spec::ConnectionSpec { user: Some(name.into()), ..live.spec() };
    manager.open((&spec, Guards::default()), Some(&Secret::new(PASSWORD)), no_environment).unwrap().connection
}

/// The standing of `id`, as last read.
fn standing(manager: &ConnectionManager, id: ConnectionId) -> Standing {
    manager.session(id).unwrap().standing.expect("the standing is read")
}

/// [DESIGN] D82 [DOC sql/07-information-schema.md This implementation's own views *(extension)*]:
/// the owner's standing is read as its connection opens, and the read
/// leaves no transaction behind, so SET ROLE may follow it.
pub fn the_owners_standing_is_read(live: &Live) {
    let (manager, _) = live.manager();
    let opened = manager.open((&live.spec(), Guards::default()), Some(&live.password()), no_environment).unwrap();
    let read = opened.session.standing.expect("the standing is read");
    assert!(read.owner, "{read:?}");
    assert!(!opened.session.transaction.active, "the read leaves no transaction");
    assert!(!opened.session.transaction.autocommit, "nor autocommit on");
    manager.close(opened.connection).unwrap();
}

/// [DESIGN] D82 [DOC operator/11-monitoring.md Who sees what]: a user
/// granted the role MONITOR the owner created has it applicable, and
/// nothing else.
pub fn a_monitor_holders_standing_is_read(live: &Live) {
    as_owner(live, &["CREATE ROLE MONITOR", &user("ST_WATCHER"), "GRANT MONITOR TO ST_WATCHER"]);
    let (manager, _) = live.manager();
    let id = connect_as(live, &manager, "ST_WATCHER");
    assert_eq!(standing(&manager, id), Standing { monitor: true, ..Standing::default() });
    manager.close(id).unwrap();
}

/// [DESIGN] D82 [DOC sql/07-information-schema.md The views]: a user who
/// may create roles is told so; a role it creates it administers, read
/// again after CREATE ROLE, and no longer once a rollback undoes it.
pub fn a_role_creators_standing_is_read(live: &Live) {
    as_owner(live, &[&user("ST_MAKER"), "ALTER USER ST_MAKER CREATE ROLE"]);
    let (manager, _) = live.manager();
    let id = connect_as(live, &manager, "ST_MAKER");
    assert_eq!(standing(&manager, id), Standing { create_role: true, ..Standing::default() });
    let made = run(&manager, id, "CREATE ROLE ST_UNDONE").unwrap().session.standing.unwrap();
    assert_eq!(made.administers, ["ST_UNDONE"], "read again in the transaction");
    let undone = run(&manager, id, "ROLLBACK").unwrap().session.standing.unwrap();
    assert!(undone.administers.is_empty(), "read again as the transaction ends: {undone:?}");
    manager.set_autocommit(id, true).unwrap();
    let kept = run(&manager, id, "CREATE ROLE ST_MADE").unwrap().session.standing.unwrap();
    assert_eq!(kept, Standing { create_role: true, administers: vec!["ST_MADE".into()], ..Standing::default() });
    manager.close(id).unwrap();
}

/// [DESIGN] D82: a user of neither MONITOR nor CREATE ROLE, who owns
/// nothing, has nothing of the standing.
pub fn a_plain_users_standing_is_read(live: &Live) {
    as_owner(live, &[&user("ST_PLAIN")]);
    let (manager, _) = live.manager();
    let id = connect_as(live, &manager, "ST_PLAIN");
    assert_eq!(standing(&manager, id), Standing::default());
    manager.close(id).unwrap();
}

/// [DESIGN] D82 [DOC sql/statements/set-role.md DESCRIPTION]: SET ROLE
/// reads the standing again, so MONITOR granted since the connection
/// opened is seen; SET SESSION AUTHORIZATION reads it of the user set.
pub fn set_role_reads_the_standing_again(live: &Live) {
    as_owner(live, &[&user("ST_LATE"), "CREATE ROLE ST_DESK", "GRANT ST_DESK TO ST_LATE"]);
    let (manager, _) = live.manager();
    let late = connect_as(live, &manager, "ST_LATE");
    assert!(!standing(&manager, late).monitor);
    as_owner(live, &["GRANT MONITOR TO ST_LATE"]);
    assert!(!standing(&manager, late).monitor, "nothing on a timer");
    let set = run(&manager, late, "SET ROLE 'ST_DESK'").unwrap().session;
    assert!(set.standing.unwrap().monitor, "read again after SET ROLE");
    assert!(!set.transaction.active);
    let owner = live.owner(&manager);
    let became = run(&manager, owner, "SET SESSION AUTHORIZATION 'ST_LATE'").unwrap().session;
    assert_eq!(became.standing.unwrap(), Standing { monitor: true, ..Standing::default() });
    manager.close(late).unwrap();
    manager.close(owner).unwrap();
}

/// [DESIGN] D82 [DOC sql/statements/grant.md SYNOPSIS]: the privileges
/// read with a table's catalog say what its grant and revoke follow: the
/// table's owner holds each grantable, a user granted one WITH GRANT
/// OPTION sees it held grantable, and what that user grants it sees
/// granted by itself.
pub fn a_tables_privileges_tell_who_may_grant(live: &Live) {
    as_owner(
        live,
        &["CREATE TABLE ANN.ST_LEDGER (ID INTEGER)", &user("ST_CLERK"), "GRANT SELECT ON ANN.ST_LEDGER TO ST_CLERK WITH GRANT OPTION"],
    );
    let (manager, _) = live.manager();
    let owner = live.owner(&manager);
    let mine = Catalog::of(&manager, owner).table("ANN", "ST_LEDGER").unwrap().privileges;
    assert!(mine.iter().any(|p| p.grantee == "ANN" && p.privilege == "INSERT" && p.grantable), "{mine:?}");
    let clerk = connect_as(live, &manager, "ST_CLERK");
    manager.set_autocommit(clerk, true).unwrap();
    run(&manager, clerk, "GRANT SELECT ON ANN.ST_LEDGER TO PUBLIC").unwrap();
    let seen = Catalog::of(&manager, clerk).table("ANN", "ST_LEDGER").unwrap().privileges;
    assert!(seen.iter().any(|p| p.grantee == "ST_CLERK" && p.privilege == "SELECT" && p.grantable), "{seen:?}");
    assert!(seen.iter().any(|p| p.grantor == "ST_CLERK" && p.grantee == "PUBLIC"), "{seen:?}");
    assert!(!seen.iter().any(|p| p.grantee == "ST_CLERK" && p.privilege == "INSERT"), "{seen:?}");
    manager.close(clerk).unwrap();
    manager.close(owner).unwrap();
}

/// [DESIGN] D82 [DOC client/05-protocol.md Status 'T'] [DOC sql/statements/set-role.md DESCRIPTION]:
/// after SET SESSION AUTHORIZATION the session's user is the one set, the
/// signed-in user kept apart; after SET ROLE its role is read with the
/// standing.
pub fn who_the_session_is_is_shown(live: &Live) {
    as_owner(live, &[&user("ST_WHO"), "CREATE ROLE ST_WHO_DESK", "GRANT ST_WHO_DESK TO ST_WHO"]);
    let (manager, _) = live.manager();
    let id = live.owner(&manager);
    let before = manager.session(id).unwrap();
    assert_eq!((before.user.as_str(), before.signed_in_as.as_str()), ("ANN", "ANN"));
    assert_eq!(before.standing.unwrap().role, None);
    let became = run(&manager, id, "SET SESSION AUTHORIZATION 'ST_WHO'").unwrap().session;
    assert_eq!((became.user.as_str(), became.signed_in_as.as_str()), ("ST_WHO", "ANN"));
    assert_eq!(became.standing.unwrap().role, None);
    let set = run(&manager, id, "SET ROLE 'ST_WHO_DESK'").unwrap().session;
    assert_eq!(set.user, "ST_WHO");
    assert_eq!(set.standing.unwrap().role.as_deref(), Some("ST_WHO_DESK"));
    manager.close(id).unwrap();
}

/// [DESIGN] D82 D76 [DOC operator/11-monitoring.md Who sees what]: a plain
/// user's activity recording reads no SERVER, which the owner alone sees,
/// so no probe of it runs, and is told it may not; it still reads its own
/// sessions and every statement's calls.
pub fn a_plain_users_recording_reads_no_server(live: &Live) {
    as_owner(live, &[&user("ST_RECORDER")]);
    let (manager, _) = live.manager();
    let id = connect_as(live, &manager, "ST_RECORDER");
    let activity = turborel_studio_core::activity::Activity::new();
    let sources = activity.start(&manager, id).unwrap();
    assert!(!sources.server && sources.sessions, "{sources:?}");
    activity.sample(&manager, id, 1_000).unwrap();
    activity.sample(&manager, id, 2_000).unwrap();
    activity.stop(&manager, id);
    manager.close(id).unwrap();
    let owner = live.owner(&manager);
    let read = run(
        &manager,
        owner,
        "SELECT COUNT(*) FROM INFORMATION_SCHEMA.STATEMENT_STATISTICS \
         WHERE USER_NAME = 'ST_RECORDER' AND STATEMENT_TEXT LIKE '%INFORMATION_SCHEMA.SERVER%'",
    )
    .unwrap();
    let turborel_studio_core::connections::outcome::Outcome::Rows { page, .. } = read.outcome else { panic!("no rows") };
    assert_eq!(page.rows[0][0].as_deref(), Some("0"), "no probe of SERVER ran");
    manager.close(owner).unwrap();
}
