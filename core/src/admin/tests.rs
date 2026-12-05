//! Administration's statements, written of what the window asks.

use super::{Act, Password, Privilege, SettingValue, View};

/// The statement of `act`.
fn sql(act: &Act) -> String {
    act.statement().unwrap().expose().to_owned()
}

/// [DESIGN] D57: each act is written as Turborel's statement of it
/// ([DOC sql/statements/grant.md SYNOPSIS]), its names as written and its
/// values as literals.
#[test]
fn each_act_is_written() {
    let value = |v: &str, integer: bool| SettingValue::Value { value: v.into(), integer };
    let cases = [
        (Act::EndConnection { id: 7 }, "END CONNECTION 7"),
        (Act::CancelConnection { id: 8 }, "CANCEL CONNECTION 8"),
        (Act::SetSession { name: "STATEMENT.TIMEOUT_MS".into(), value: value("5000", true) }, "SET STATEMENT.TIMEOUT_MS = 5000"),
        (Act::SetSession { name: "locks.wait".into(), value: SettingValue::Default }, "SET locks.wait = DEFAULT"),
        (Act::SetDatabase { name: "LOCKS.WAIT".into(), value: value("it's", false) }, "SET DATABASE LOCKS.WAIT = 'it''s'"),
        (Act::CreateUser { name: "bob".into(), password: Password("pa'ss".into()) }, "CREATE USER bob PASSWORD 'pa''ss'"),
        (Act::ChangePassword { name: "\"Bob\"".into(), password: Password("x".into()) }, "ALTER USER \"Bob\" PASSWORD 'x'"),
        (Act::AllowCreateRole { name: "BOB".into(), allowed: false }, "ALTER USER BOB NO CREATE ROLE"),
        (Act::AllowCreateRole { name: "BOB".into(), allowed: true }, "ALTER USER BOB CREATE ROLE"),
        (Act::DropUser { name: "BOB".into() }, "DROP USER BOB"),
        (Act::CreateRole { name: "AUDITORS".into() }, "CREATE ROLE AUDITORS"),
        (Act::DropRole { name: "AUDITORS".into(), cascade: true }, "DROP ROLE AUDITORS CASCADE"),
        (Act::GrantRole { role: "AUDITORS".into(), grantee: "public".into(), admin: true }, "GRANT AUDITORS TO PUBLIC WITH ADMIN OPTION"),
        (Act::RevokeRole { role: "AUDITORS".into(), grantee: "BOB".into(), cascade: false }, "REVOKE AUDITORS FROM BOB RESTRICT"),
        (
            Act::GrantPrivileges {
                privileges: vec![Privilege::Select, Privilege::Update],
                table: "ANN.STAFF".into(),
                grantee: "BOB".into(),
                grant_option: true,
            },
            "GRANT SELECT, UPDATE ON TABLE ANN.STAFF TO BOB WITH GRANT OPTION",
        ),
        (
            Act::RevokePrivileges {
                privileges: vec![Privilege::Insert, Privilege::Delete, Privilege::References, Privilege::Trigger],
                table: "STAFF".into(),
                grantee: "BOB".into(),
                cascade: true,
            },
            "REVOKE INSERT, DELETE, REFERENCES, TRIGGER ON TABLE STAFF FROM BOB CASCADE",
        ),
    ];
    for (act, written) in cases {
        assert_eq!(sql(&act), written);
    }
}

/// [DESIGN] D57: a name that is no identifier, a value not of its kind, a
/// password out of its bounds, and no privilege are refused.
#[test]
fn what_does_not_fit_is_refused() {
    let refused = [
        Act::DropUser { name: "BOB; DROP TABLE T".into() },
        Act::DropUser { name: String::new() },
        Act::DropUser { name: "A.B".into() },
        Act::DropUser { name: "'BOB'".into() },
        Act::CreateRole { name: "A..B".into() },
        Act::GrantPrivileges { privileges: vec![Privilege::Select], table: "A.B.C.D".into(), grantee: "BOB".into(), grant_option: false },
        Act::GrantPrivileges { privileges: vec![], table: "T".into(), grantee: "BOB".into(), grant_option: false },
        Act::GrantRole { role: "R".into(), grantee: "BOB, EVE".into(), admin: false },
        Act::SetSession { name: "X.".into(), value: SettingValue::Default },
        Act::SetSession { name: "X".into(), value: SettingValue::Value { value: "1; DROP".into(), integer: true } },
        Act::SetSession { name: "X".into(), value: SettingValue::Value { value: "-".into(), integer: true } },
        Act::SetSession { name: "X".into(), value: SettingValue::Value { value: "a\nb".into(), integer: false } },
        Act::CreateUser { name: "BOB".into(), password: Password(String::new()) },
        Act::CreateUser { name: "BOB".into(), password: Password("a\u{0}".into()) },
    ];
    for act in refused {
        assert!(act.statement().is_err(), "{act:?}");
    }
    let made = Act::CreateUser { name: "BOB".into(), password: Password("hidden".into()) };
    assert!(!format!("{made:?}").contains("hidden"));
    assert_eq!(sql(&Act::SetSession { name: "X".into(), value: SettingValue::Value { value: "-5".into(), integer: true } }), "SET X = -5");
}

/// [DOC sql/07-information-schema.md This implementation's own views *(extension)*]:
/// each view's columns are those its query reads.
#[test]
fn each_view_names_its_columns() {
    assert_eq!(&View::Connections.columns()[..6], ["ID", "USER_NAME", "PEER", "SECURE", "STATE", "APPLICATION"]);
    assert_eq!(&View::Connections.columns()[9..], ["WAITING_ON", "LOCK_NAME", "LOCK_HOLDER"]);
    assert_eq!(View::Settings.columns().len(), 10);
    for view in [
        View::ConnectionAttributes,
        View::Server,
        View::Jobs,
        View::Files,
        View::FileFormats,
        View::MemoryReservations,
        View::Backups,
        View::ArchivedSegments,
        View::RestorePoints,
        View::Replicas,
        View::ReplicasLag,
        View::Extensions,
        View::StatementStatistics,
        View::TableStatistics,
        View::IndexStatistics,
    ] {
        assert!(view.query().starts_with("SELECT ") && !view.columns().is_empty(), "{view:?}");
    }
}

/// [DESIGN] D79: REPLICAS read with the lag a newer server tells is
/// REPLICAS's columns at the pinned server, then LAG_LSN and LAG_MS
/// ([DOC sql/07-information-schema.md This implementation's own views *(extension)*]).
#[test]
fn the_lag_is_read_after_replicas_columns() {
    let lag = View::ReplicasLag.columns();
    assert_eq!(View::Replicas.columns(), ["MEMBER", "ADDRESS", "IS_SELF", "ROLE", "EPOCH", "VIEW_NUMBER", "IS_CONNECTED", "LAST_HEARD_MS"]);
    assert_eq!(lag[..8], View::Replicas.columns()[..]);
    assert_eq!(lag[8..], ["LAG_LSN", "LAG_MS"]);
}

/// [DESIGN] D87 [DOC sql/statements/alter-user.md SYNOPSIS] [DOC
/// sql/statements/grant.md Privileges on a schema's future objects]: a
/// user protected or not, its log of statements on or off, its
/// certificates refused by when they were issued, and privileges on all or
/// future objects of a schema, every schema or a user's, each written as
/// Turborel's statement; a grant of no privilege, or a scope of no name,
/// refused.
#[test]
fn the_rights_acts_are_written() {
    use super::rights::{Cutoff, ObjectPrivilege, Objects, OnObjects, Protect, Scope, StatementLog};
    let on = |future, objects, scope, option| OnObjects {
        privileges: vec![ObjectPrivilege::Select, ObjectPrivilege::Insert],
        future,
        objects,
        scope,
        grantee: "BOB".into(),
        option,
    };
    let cases = [
        (Act::ProtectUser(Protect { name: "ERIN".into(), protected: true }), "ALTER USER ERIN PROTECTED"),
        (Act::ProtectUser(Protect { name: "ERIN".into(), protected: false }), "ALTER USER ERIN NOT PROTECTED"),
        (Act::StatementLog(StatementLog { name: "CAROL".into(), on: true }), "ALTER USER CAROL SET STATEMENT LOG ON"),
        (Act::StatementLog(StatementLog { name: "CAROL".into(), on: false }), "ALTER USER CAROL SET STATEMENT LOG OFF"),
        (
            Act::CertificateCutoff(Cutoff { name: "SVC".into(), refuse: true }),
            "ALTER USER SVC REFUSE CERTIFICATES ISSUED BEFORE CURRENT_TIMESTAMP",
        ),
        (Act::CertificateCutoff(Cutoff { name: "SVC".into(), refuse: false }), "ALTER USER SVC REFUSE NO CERTIFICATES"),
        (
            Act::GrantOnObjects(on(true, Objects::Tables, Scope::Schema { name: "ANN".into() }, true)),
            "GRANT SELECT, INSERT ON FUTURE TABLES IN SCHEMA ANN TO BOB WITH GRANT OPTION",
        ),
        (
            Act::GrantOnObjects(on(false, Objects::Views, Scope::AllSchemas, false)),
            "GRANT SELECT, INSERT ON ALL VIEWS IN ALL SCHEMAS TO BOB",
        ),
        (
            Act::RevokeOnObjects(on(true, Objects::Sequences, Scope::OwnedBy { user: "ANN".into() }, true)),
            "REVOKE SELECT, INSERT ON FUTURE SEQUENCES IN SCHEMAS OWNED BY ANN FROM BOB CASCADE",
        ),
    ];
    for (act, want) in cases {
        assert_eq!(sql(&act), want);
    }
    let none = OnObjects { privileges: Vec::new(), ..on(true, Objects::Tables, Scope::AllSchemas, false) };
    assert!(Act::GrantOnObjects(none).statement().is_err());
    assert!(Act::GrantOnObjects(on(true, Objects::Tables, Scope::Schema { name: "1bad".into() }, false)).statement().is_err());
    assert!(Act::ProtectUser(Protect { name: "a b".into(), protected: true }).statement().is_err());
    let usage: ObjectPrivilege = serde_json::from_str("\"usage\"").unwrap();
    assert_eq!(usage, ObjectPrivilege::Usage);
}

/// [DESIGN] D88
/// [DOC sql/statements/create-database-copy.md SYNOPSIS]
/// [DOC sql/statements/drop-database-copy.md SYNOPSIS]
/// [DOC sql/statements/alter-database.md SYNOPSIS]: a copy made as of each
/// point, one dropped, which destroys and asks first, and a group's members
/// named, which ends every session and asks first; a location of a control
/// character, or no members, refused.
#[test]
fn the_store_acts_are_written() {
    use super::stores::{CopyPoint, CreateCopy};
    let copy = |point| Act::CreateCopy(CreateCopy { location: "copies/it's".into(), point });
    assert_eq!(sql(&copy(CopyPoint::End)), "CREATE DATABASE COPY 'copies/it''s'");
    assert_eq!(
        sql(&copy(CopyPoint::RestorePoint { name: "BEFORE_SALE".into() })),
        "CREATE DATABASE COPY 'copies/it''s' AS OF RESTORE POINT BEFORE_SALE"
    );
    assert_eq!(sql(&copy(CopyPoint::Position { position: 4096 })), "CREATE DATABASE COPY 'copies/it''s' AS OF POSITION 4096");
    assert_eq!(
        sql(&copy(CopyPoint::Timestamp { timestamp: "2026-12-01 10:00:00+00:00".into() })),
        "CREATE DATABASE COPY 'copies/it''s' AS OF TIMESTAMP '2026-12-01 10:00:00+00:00'"
    );
    let drop = Act::DropCopy { location: "copies/a".into() };
    assert_eq!(sql(&drop), "DROP DATABASE COPY 'copies/a'");
    assert!(drop.destroys().is_some());
    let members = Act::ReplicationMembers { members: " 1=db1:7423,2=db2:7423 ".into() };
    assert_eq!(sql(&members), "ALTER DATABASE REPLICATION MEMBERS '1=db1:7423,2=db2:7423'");
    assert!(members.destroys().is_some());
    assert!(Act::DropCopy { location: "a\nb".into() }.statement().is_err());
    assert!(Act::ReplicationMembers { members: " ".into() }.statement().is_err());
    assert!(Act::CreateCopy(CreateCopy { location: String::new(), point: CopyPoint::End }).statement().is_err());
    assert_eq!(View::OwnerRecovery.columns(), ["STATE", "STAGED_AT", "ENDED_AT", "RECOVERED_LSN"]);
    assert_eq!(View::DatabaseCopies.columns().len(), 7);
}
