//! The managed policy's tests (RULES.md D84): its file read, bounded and
//! never written; its keys, those unknown and values not true or false
//! told and ignored; one that cannot be read locking nothing; and each
//! lock the backend enforces.

use std::sync::Arc;

use super::{LOCKED, Lock, MAX_POLICY_BYTES, Managed, Policy, Setting, read_file};
use crate::connections::manager::ConnectionManager;
use crate::events::{EventSink, KeptEvents};
use crate::guard::policy::{Guards, READ_ONLY_REFUSAL};
use crate::saved::Environment;

/// The policy of `text`, written to a scratch file of the test `name`.
fn policy_of(name: &str, text: &str) -> Managed {
    let path = crate::testing::scratch(name).join("policy.json");
    std::fs::write(&path, text).unwrap();
    read_file(&path)
}

/// [DESIGN] D84 [RULE] R-FMT-2 [STUDIO policy.json]: the manual's example
/// is read, each key it sets false locking its feature off and each it
/// leaves out allowing it; the file is left as it was.
#[test]
fn the_manuals_example_is_read() {
    let text = crate::testing::manual_json("appendix/e-policy.md", "policy.json");
    let read = policy_of("policy/manual", &text);
    let expected = Policy { admin_acts: false, result_export: false, assistant: false, production_writes: false, ..Policy::default() };
    assert_eq!(read, Managed { policy: expected, unreadable: None, logged: Vec::new() });
    let path = crate::testing::scratch("policy/untouched").join("policy.json");
    std::fs::write(&path, &text).unwrap();
    let _ = read_file(&path);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 1);
}

/// [DESIGN] D84: no policy, no file, and one of true keys alone, lock
/// nothing and tell nothing.
#[test]
fn no_policy_locks_nothing() {
    let none = read_file(&crate::testing::scratch("policy/none").join("policy.json"));
    assert_eq!(none, Managed::default());
    assert!(Lock::ALL.into_iter().all(|lock| none.policy.allows(lock)));
    let allowing = policy_of("policy/true", r#"{"format": 1, "adminActs": true, "assistant": true}"#);
    assert_eq!(allowing, Managed::default());
}

/// [DESIGN] D84: each key locks its own feature alone, by its name.
#[test]
fn each_key_locks_its_feature() {
    for lock in Lock::ALL {
        let read = Managed::of_entries("test", [(lock.key().to_owned(), Setting::Switch(false))]);
        for other in Lock::ALL {
            assert_eq!(read.policy.allows(other), other != lock, "{} of {}", other.key(), lock.key());
        }
        assert_eq!(Lock::of_key(lock.key()), Some(lock));
    }
}

/// [DESIGN] D84 [DESIGN] D49: a key Studio does not know, and a value not
/// true or false, are told for the failures' log and ignored, the others
/// read.
#[test]
fn unknown_keys_are_told_and_ignored() {
    let read = policy_of("policy/unknown", r#"{"format": 1, "exportRows": false, "assistant": "false", "adminActs": false}"#);
    assert_eq!(read.policy, Policy { admin_acts: false, ..Policy::default() });
    assert_eq!(read.unreadable, None);
    assert_eq!(read.logged.len(), 2, "{:?}", read.logged);
    assert!(read.logged.iter().any(|l| l.contains("exportRows is no key Studio knows")));
    assert!(read.logged.iter().any(|l| l.contains("assistant is text, not true or false")));
    let long = Managed::of_entries("test", [("k".repeat(500), Setting::Switch(false))]);
    assert!(long.logged.iter().all(|l| l.len() < 300));
}

/// [DESIGN] D84 [RULE] R-FMT-1: a policy that is no JSON object, or of
/// another format, cannot be read: it is told, for the window and the
/// log, and locks nothing.
#[test]
fn a_policy_that_cannot_be_read_locks_nothing() {
    for (bad, why) in [
        ("{ not json", "key must be a string"),
        ("[false]", "not a JSON object"),
        (r#"{"adminActs": false}"#, "of format None"),
        (r#"{"format": 2, "adminActs": false}"#, "of format Some(2)"),
    ] {
        let read = policy_of("policy/bad", bad);
        assert_eq!(read.policy, Policy::default(), "{bad}");
        let told = read.unreadable.unwrap();
        assert!(told.contains("could not be read, so it locks nothing") && told.contains(why), "{told}");
        assert_eq!(read.logged.len(), 1);
    }
}

/// [RULE] R-SAFE-3 [DESIGN] D84: a policy longer than its bound is not
/// parsed, and locks nothing; one that cannot be opened, as a folder,
/// neither.
#[test]
fn a_policy_past_its_bound_or_unopened_is_refused() {
    let padding = " ".repeat(usize::try_from(MAX_POLICY_BYTES).unwrap());
    let read = policy_of("policy/bound", &format!(r#"{{"format": 1, "adminActs": false}}{padding}"#));
    assert_eq!(read.policy, Policy::default());
    assert!(read.unreadable.unwrap().contains(&format!("longer than {MAX_POLICY_BYTES} bytes")));
    let folder = read_file(&crate::testing::scratch("policy/folder"));
    assert_eq!(folder.policy, Policy::default());
    assert!(folder.unreadable.is_some());
}

/// [DESIGN] D84 [RULE] R-SEC-7: production writes locked off make a
/// production connection read-only, its refusal saying why; a
/// development connection, or production writes allowed, keep their
/// guards.
#[test]
fn production_writes_locked_make_production_read_only() {
    let locked = Policy { production_writes: false, ..Policy::default() };
    let production = Guards { environment: Environment::Production, ..Guards::default() };
    let guarded = locked.guards(production);
    assert!(guarded.read_only && guarded.locked);
    let refused = guarded.judge("INSERT INTO T VALUES (1)").unwrap_err();
    assert_eq!(refused.sqlstate, READ_ONLY_REFUSAL);
    assert!(refused.message.contains(&LOCKED.to_lowercase()), "{}", refused.message);
    assert_eq!(guarded.judge("SELECT 1 FROM T").unwrap(), None);
    assert_eq!(locked.guards(Guards::default()), Guards::default());
    assert_eq!(Policy::default().guards(production), production);
    let plain = Guards { read_only: true, ..Guards::default() }.judge("DELETE FROM T WHERE A = 1").unwrap_err();
    assert!(plain.message.contains("the connection is read-only"), "{}", plain.message);
}

/// [DESIGN] D84 [DESIGN] D57 [DESIGN] D39: a manager under a policy that
/// locks the acts and exports off refuses each before anything is sent,
/// saying so; one under no policy refuses neither for the policy.
#[test]
fn the_manager_refuses_what_the_policy_locks() {
    let events: Arc<dyn EventSink> = Arc::new(KeptEvents::default());
    let spool = crate::testing::scratch("policy/manager");
    let locked = Policy { admin_acts: false, result_export: false, ..Policy::default() };
    let manager = ConnectionManager::new(spool.clone(), Arc::clone(&events)).under(locked);
    assert_eq!(manager.policy(), locked);
    let act = crate::admin::Act::EndConnection { id: 7 };
    let refused = crate::admin::run(&manager, 1, &act, true).unwrap_err();
    assert!(refused.message.contains(LOCKED) && refused.message.contains("adminActs"), "{}", refused.message);
    let format = turborel_client::export::ExportFormat::Csv;
    let exported = manager.export(1, "VALUES (1)", (&spool.join("rows.csv"), format)).unwrap_err();
    assert!(exported.message.contains(LOCKED) && exported.message.contains("resultExport"), "{}", exported.message);
    assert!(!spool.join("rows.csv").exists());
    let free = ConnectionManager::new(spool.clone(), events);
    assert!(!crate::admin::run(&free, 1, &act, true).unwrap_err().message.contains(LOCKED));
    assert!(!free.export(1, "VALUES (1)", (&spool.join("rows.csv"), format)).unwrap_err().message.contains(LOCKED));
}
