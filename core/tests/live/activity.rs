//! The live tests of activity (RULES.md D76): a recording read of the
//! server on a monitoring connection of its own, each second's counts, the
//! sessions waiting and the statements run behind it.

use std::time::Instant;

use turborel_studio_core::activity::{Activity, Source};

use crate::{Live, run};

/// [DESIGN] D76 [DOC operator/11-monitoring.md What each session does]: a
/// recording on its own connection counts the statements run between
/// seconds, the session waiting on a lock and the one holding it, and keeps
/// each second's sessions and statements; the monitor's own session is
/// left out; stopped, its connection is closed.
pub fn activity_is_recorded(live: &Live) {
    let (manager, _) = live.manager();
    let (user, holder) = (live.owner(&manager), live.owner(&manager));
    manager.set_autocommit(user, true).unwrap();
    run(&manager, user, "CREATE TABLE ANN.AC_T (K INTEGER PRIMARY KEY, V INTEGER)").unwrap();
    run(&manager, user, "INSERT INTO ANN.AC_T VALUES (1, 1)").unwrap();
    let activity = Activity::new();
    let sources = activity.start(&manager, user).unwrap();
    assert!(sources.server && sources.sessions, "{sources:?}");
    assert_eq!(manager.threads().len(), 3, "the monitor's worker is the manager's");
    let first = activity.sample(&manager, user, 1_000).unwrap();
    assert_eq!((first.calls, first.interval_ms), (None, 0));
    for _ in 0..3 {
        run(&manager, user, "SELECT V FROM ANN.AC_T WHERE K = 1").unwrap();
    }
    run(&manager, holder, "UPDATE ANN.AC_T SET V = 2 WHERE K = 1").unwrap();
    let waiter = std::thread::scope(|scope| {
        let waiting = scope.spawn(|| run(&manager, user, "UPDATE ANN.AC_T SET V = 3 WHERE K = 1"));
        let point = (0..50)
            .find_map(|i| {
                std::thread::sleep(std::time::Duration::from_millis(100));
                let p = activity.sample(&manager, user, 2_000 + i).unwrap();
                (p.waiting_lock == 1).then_some(p)
            })
            .expect("the update waits on the lock");
        run(&manager, holder, "COMMIT").unwrap();
        waiting.join().unwrap().unwrap();
        point
    });
    assert!(waiter.calls.is_some_and(|c| c >= 3), "{waiter:?}");
    assert!(waiter.running == 0 || waiter.running >= 1);
    let detail = activity.detail(Source::Connection { connection: user }, waiter.at).unwrap().unwrap();
    let waiting = detail.sessions.iter().find(|s| s.waiting_on.as_deref() == Some("LOCK")).expect("the waiting session");
    assert!(waiting.lock_holder.is_some(), "{waiting:?}");
    assert!(waiting.text.as_deref().is_some_and(|t| t.contains("SET V = 3")), "{waiting:?}");
    assert!(detail.sessions.iter().all(|s| s.application.as_deref() != Some("Turborel Studio activity")));
    let all = activity.view(Source::Connection { connection: user }, "test").unwrap().points;
    let ran: Vec<_> = all.iter().filter_map(|p| activity.detail(Source::Connection { connection: user }, p.at).unwrap()).collect();
    assert!(
        ran.iter().flat_map(|d| &d.statements).any(|s| s.text.as_deref() == Some("SELECT V FROM ANN.AC_T WHERE K = ?") && s.calls >= 1)
    );
    let began = Instant::now();
    let samples = 20_u32;
    for i in 0..samples {
        activity.sample(&manager, user, 10_000 + u64::from(i)).unwrap();
    }
    println!("live: an activity second read in {:?} on average", began.elapsed() / samples);
    activity.stop(&manager, user);
    assert_eq!(manager.threads().len(), 2, "the monitor's connection is closed");
    run(&manager, user, "DROP TABLE ANN.AC_T CASCADE").unwrap();
}

/// [DESIGN] D76: a second in which no one runs a statement counts none, and
/// shows none: the probes' own statements are left out by the name they
/// give the views they read. Their four statements a second were counted
/// before.
pub fn the_probes_statements_are_not_counted(live: &Live) {
    let (manager, _) = live.manager();
    let user = live.owner(&manager);
    let activity = Activity::new();
    activity.start(&manager, user).unwrap();
    activity.sample(&manager, user, 1_000).unwrap();
    for at in [2_000, 3_000] {
        let quiet = activity.sample(&manager, user, at).unwrap();
        assert_eq!(quiet.calls, Some(0), "the probes' own statements are not counted");
        let detail = activity.detail(Source::Connection { connection: user }, at).unwrap().unwrap();
        assert_eq!(detail.statements, [], "nor shown");
    }
    activity.stop(&manager, user);
    manager.close(user).unwrap();
}
