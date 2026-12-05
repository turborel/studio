//! The live tests of users' standing and privileges on many objects
//! (RULES.md D87), and of a database's copies and its cluster (D88): each
//! act run through the guards as the window runs it, and what the views
//! then show.

use turborel_studio_core::admin::rights::{Cutoff, ObjectPrivilege, Objects, OnObjects, Protect, Scope, StatementLog};
use turborel_studio_core::admin::{self, Act, View};
use turborel_studio_core::catalog::Catalog;
use turborel_studio_core::connections::manager::{ConnectionManager, RunAnswer};
use turborel_studio_core::events::ConnectionId;
use turborel_studio_core::guard::policy::Guards;
use turborel_studio_core::secret::Secret;

use crate::{Live, no_environment, run};

/// The password of the users these tests make.
const PASSWORD: &str = "a rights secret";

/// Runs `act` on `id`, confirmed.
fn act(manager: &ConnectionManager, id: ConnectionId, act: &Act) {
    match admin::run(manager, id, act, true).unwrap_or_else(|e| panic!("{act:?}: {}", e.message)) {
        RunAnswer::Ran(_) => {}
        RunAnswer::Confirm(c) => panic!("{act:?} asked to confirm: {c:?}"),
    }
}

/// A connection of `manager`'s as `name`.
fn connect_as(live: &Live, manager: &ConnectionManager, name: &str) -> ConnectionId {
    let spec = turborel_studio_core::connections::spec::ConnectionSpec { user: Some(name.into()), ..live.spec() };
    manager.open((&spec, Guards::default()), Some(&Secret::new(PASSWORD)), no_environment).unwrap().connection
}

/// [DESIGN] D87
/// [DOC operator/05-users.md Protected users]
/// [DOC operator/05-users.md A user's log of statements]
/// [DOC operator/05-users.md Managing users without the owner]: the owner
/// protects a user and turns its log on, and USERS says so; a holder of
/// USER_ADMIN reads its standing so, and sees the protected user no more;
/// the user's statements are logged and read back one user's alone; its
/// certificates are refused by when they were issued, and then none,
/// those undone while a transaction is open on the owner's session.
pub fn a_users_standing_is_changed(live: &Live) {
    let (manager, _) = live.manager();
    let owner = live.owner(&manager);
    manager.set_autocommit(owner, true).unwrap();
    for user in ["RT_ERIN", "RT_ADMIN"] {
        run(&manager, owner, &format!("CREATE USER {user} PASSWORD '{PASSWORD}'")).unwrap();
    }
    run(&manager, owner, "GRANT USER_ADMIN TO RT_ADMIN").unwrap();
    act(&manager, owner, &Act::ProtectUser(Protect { name: "RT_ERIN".into(), protected: true }));
    act(&manager, owner, &Act::StatementLog(StatementLog { name: "RT_ERIN".into(), on: true }));
    act(&manager, owner, &Act::CertificateCutoff(Cutoff { name: "RT_ERIN".into(), refuse: true }));
    let security = Catalog::of(&manager, owner).security().unwrap();
    let erin = security.users.iter().find(|u| u.name == "RT_ERIN").unwrap();
    assert!(erin.protected && erin.statement_log && erin.certificate_cutoff.is_some(), "{erin:?}");
    assert_eq!(erin.sign_in.as_deref(), Some("PASSWORD"));
    let erin_id = connect_as(live, &manager, "RT_ERIN");
    run(&manager, erin_id, "VALUES (42)").unwrap();
    manager.close(erin_id).unwrap();
    let log = admin::statement_log(&manager, owner, "rt_erin").unwrap();
    assert!(log.rows.iter().any(|r| r.get(6).cloned().flatten().is_some_and(|s| s.contains("VALUES (42)"))), "{log:?}");
    let holder = connect_as(live, &manager, "RT_ADMIN");
    assert!(manager.session(holder).unwrap().standing.unwrap().user_admin);
    let seen = Catalog::of(&manager, holder).security().unwrap();
    assert!(!seen.users.iter().any(|u| u.name == "RT_ERIN"), "a protected user is beyond the holder's reach");
    manager.close(holder).unwrap();
    // [DESIGN] D89: with a transaction open on the user's session, as the
    // explorer's reads leave one, the acts run apart and it stays open.
    manager.set_autocommit(owner, false).unwrap();
    run(&manager, owner, "VALUES (1)").unwrap();
    assert!(manager.session(owner).unwrap().transaction.active);
    act(&manager, owner, &Act::CertificateCutoff(Cutoff { name: "RT_ERIN".into(), refuse: false }));
    act(&manager, owner, &Act::ProtectUser(Protect { name: "RT_ERIN".into(), protected: false }));
    act(&manager, owner, &Act::StatementLog(StatementLog { name: "RT_ERIN".into(), on: false }));
    assert!(manager.session(owner).unwrap().transaction.active, "the user's transaction is its own");
    run(&manager, owner, "ROLLBACK").unwrap();
    manager.set_autocommit(owner, true).unwrap();
    let erin = Catalog::of(&manager, owner).security().unwrap().users.into_iter().find(|u| u.name == "RT_ERIN").unwrap();
    assert!(!erin.protected && !erin.statement_log && erin.certificate_cutoff.is_none(), "{erin:?}");
    for sql in ["REVOKE USER_ADMIN FROM RT_ADMIN RESTRICT", "DROP USER RT_ADMIN", "DROP USER RT_ERIN"] {
        run(&manager, owner, sql).unwrap();
    }
    manager.close(owner).unwrap();
}

/// [DESIGN] D87 [DOC sql/statements/grant.md Privileges on a schema's
/// future objects]: SELECT on a schema's future tables granted shows in
/// FUTURE_PRIVILEGES, and a table made after holds it; revoked, it shows
/// no more.
pub fn future_privileges_are_granted(live: &Live) {
    let (manager, _) = live.manager();
    let owner = live.owner(&manager);
    manager.set_autocommit(owner, true).unwrap();
    run(&manager, owner, &format!("CREATE USER RT_READER PASSWORD '{PASSWORD}'")).unwrap();
    let on = OnObjects {
        privileges: vec![ObjectPrivilege::Select],
        future: true,
        objects: Objects::Tables,
        scope: Scope::Schema { name: "ANN".into() },
        grantee: "RT_READER".into(),
        option: false,
    };
    act(&manager, owner, &Act::GrantOnObjects(on.clone()));
    let future = Catalog::of(&manager, owner).security().unwrap().future;
    assert!(future.iter().any(|f| f.grantee == "RT_READER" && f.privilege == "SELECT" && f.scope == "SCHEMA"), "{future:?}");
    run(&manager, owner, "CREATE TABLE ANN.RT_LATER (ID INTEGER)").unwrap();
    let reader = connect_as(live, &manager, "RT_READER");
    run(&manager, reader, "SELECT COUNT(*) FROM ANN.RT_LATER").unwrap();
    manager.close(reader).unwrap();
    act(&manager, owner, &Act::RevokeOnObjects(OnObjects { option: true, ..on }));
    let future = Catalog::of(&manager, owner).security().unwrap().future;
    assert!(!future.iter().any(|f| f.grantee == "RT_READER"), "{future:?}");
    for sql in ["DROP TABLE ANN.RT_LATER CASCADE", "DROP USER RT_READER"] {
        run(&manager, owner, sql).unwrap();
    }
    manager.close(owner).unwrap();
}

/// [DESIGN] D88
/// [DOC operator/12-stores.md Monitoring]
/// [DOC operator/09-replication.md Where a recovery stands]
/// [DOC operator/14-cluster.md Settings]: a server kept in no store has no
/// copies, no owner recovery staged, and its cluster role NONE; a copy
/// asked of it is refused with the server's own reason.
pub fn copies_recovery_and_cluster_are_read(live: &Live) {
    let (manager, _) = live.manager();
    let owner = live.owner(&manager);
    manager.set_autocommit(owner, true).unwrap();
    let copies = admin::read(&manager, owner, View::DatabaseCopies).unwrap();
    assert!(copies.rows.is_empty(), "{copies:?}");
    let recovery = admin::read(&manager, owner, View::OwnerRecovery).unwrap();
    assert!(recovery.absent || recovery.rows.is_empty(), "{recovery:?}");
    let settings = admin::read(&manager, owner, View::Settings).unwrap();
    let role = settings.rows.iter().find(|r| r.first().cloned().flatten().as_deref() == Some("CLUSTER.ROLE"));
    assert_eq!(role.and_then(|r| r.get(1).cloned().flatten()).as_deref(), Some("NONE"));
    let made = admin::run(
        &manager,
        owner,
        &Act::CreateCopy(admin::stores::CreateCopy { location: "rt-copy".into(), point: admin::stores::CopyPoint::End }),
        true,
    );
    assert!(made.is_err(), "a database kept in no store makes no copy");
    manager.close(owner).unwrap();
}
