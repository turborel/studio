//! The live tests of activity (RULES.md D76, D77): a recording read of the
//! server on a monitoring connection of its own, each second's counts, the
//! sessions waiting and the statements run behind it; who blocks whom, and
//! how long each statement has run.

use std::time::{Duration, Instant};

use turborel_studio_core::activity::recorder::{Point, StatementAt};
use turborel_studio_core::activity::{Activity, Second, Source};
use turborel_studio_core::admin::{self, Act};
use turborel_studio_core::connections::manager::{ConnectionManager, RunAnswer};
use turborel_studio_core::events::ConnectionId;

use crate::{Live, run};

/// [DESIGN] D76 [DOC operator/11-monitoring.md What each session does]: a
/// recording on its own connection counts the statements run between
/// seconds, the session waiting on a lock and the one holding it, and keeps
/// each second's sessions and statements, a statement's calls by the
/// bucket of their time among them; the monitor's own session is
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
                std::thread::sleep(Duration::from_millis(100));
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
    let detail = activity.detail(Source::Connection { connection: user }, waiter.at).unwrap().unwrap().detail;
    let waiting = detail.sessions.iter().find(|s| s.waiting_on.as_deref() == Some("LOCK")).expect("the waiting session");
    assert!(waiting.lock_holder.is_some(), "{waiting:?}");
    assert!(waiting.text.as_deref().is_some_and(|t| t.contains("SET V = 3")), "{waiting:?}");
    assert!(detail.sessions.iter().all(|s| s.application.as_deref() != Some("Turborel Studio activity")));
    let all = activity.view(Source::Connection { connection: user }, "test").unwrap().points;
    let ran: Vec<_> =
        all.iter().filter_map(|p| Some(activity.detail(Source::Connection { connection: user }, p.at).unwrap()?.detail)).collect();
    let kept = |s: &&StatementAt<String>| s.text.as_deref() == Some("SELECT V FROM ANN.AC_T WHERE K = ?") && s.calls >= 1;
    let select = ran.iter().flat_map(|d| &d.statements).find(kept).expect("the user's statement is kept");
    // [DESIGN] D78: its calls are kept by the bucket of their time too
    // ([DOC operator/11-monitoring.md Statement statistics]).
    assert_eq!(select.latency.iter().map(|(_, c)| c).sum::<u64>(), select.calls, "{select:?}");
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

/// A table `ANN.<name>` of 2 to the power `doublings` rows, K and V each 1
/// up to that, and an index of V, `ANN.<name>_V`.
fn big_table(manager: &ConnectionManager, user: ConnectionId, name: &str, doublings: u32) {
    run(manager, user, &format!("CREATE TABLE ANN.{name} (K INTEGER PRIMARY KEY, V INTEGER)")).unwrap();
    run(manager, user, &format!("INSERT INTO ANN.{name} VALUES (1, 1)")).unwrap();
    for doubling in 0..doublings {
        let n = 1_u64 << doubling;
        run(manager, user, &format!("INSERT INTO ANN.{name} SELECT K + {n}, V + {n} FROM ANN.{name}")).unwrap();
    }
    run(manager, user, &format!("CREATE INDEX {name}_V ON ANN.{name} (V)")).unwrap();
}

/// [DESIGN] D78 [DOC operator/11-monitoring.md Table and index statistics]:
/// an index searched while recording is read hot at the next reading of
/// the indexes, its searches and entries read counted since the reading
/// before, its table's the sum of its indexes'; the readings come each
/// `HEAT_MS` of the seconds read, not each second.
pub fn hot_indexes_are_recorded(live: &Live) {
    use turborel_studio_core::activity::heat::{self, HEAT_MS};
    let (manager, _) = live.manager();
    let user = live.owner(&manager);
    manager.set_autocommit(user, true).unwrap();
    big_table(&manager, user, "HO_T", 10);
    let activity = Activity::new();
    assert!(activity.start(&manager, user).unwrap().indexes);
    let source = Source::Connection { connection: user };
    activity.sample(&manager, user, 1_000).unwrap();
    for v in 1..=25 {
        run(&manager, user, &format!("SELECT K FROM ANN.HO_T WHERE V = {v}")).unwrap();
    }
    activity.sample(&manager, user, 1_000 + HEAT_MS - 1).unwrap();
    assert_eq!(activity.heat(source, u64::MAX).unwrap(), None, "no reading yet but the first");
    activity.sample(&manager, user, 1_000 + HEAT_MS).unwrap();
    let read = activity.heat(source, u64::MAX).unwrap().expect("a reading");
    assert_eq!(read.interval_ms, HEAT_MS);
    let hot = read.indexes.iter().find(|i| i.index == "HO_T_V").unwrap_or_else(|| panic!("{read:?}"));
    assert_eq!((hot.schema.as_str(), hot.table.as_str(), hot.searches, hot.entries_read), ("ANN", "HO_T", 25, 25));
    let table = read.tables.iter().find(|t| t.table == "HO_T").unwrap();
    assert!(table.searches >= 25 && table.indexes >= 1, "{table:?}");
    tables_are_counted(&manager, (&activity, user), "HO_T");
    let (monitor, began, reads) = (live.owner(&manager), Instant::now(), 20_u32);
    for _ in 0..reads {
        heat::read(&manager, monitor).unwrap();
    }
    println!("live: the hot indexes read in {:?} on average", began.elapsed() / reads);
    activity.stop(&manager, user);
    run(&manager, user, "DROP TABLE ANN.HO_T CASCADE").unwrap();
}

/// [DESIGN] D86 [DOC operator/11-monitoring.md Table activity] [DOC
/// operator/11-monitoring.md How far a statement has gone]: a server of
/// TABLE_ACTIVITY and STATEMENT_PROGRESS is read of both; a scan of
/// `table` and rows written to it are counted in the next reading as its
/// own, beside its indexes'.
fn tables_are_counted(manager: &ConnectionManager, (activity, user): (&Activity, ConnectionId), table: &str) {
    use turborel_studio_core::activity::heat::HEAT_MS;
    let sources = activity.start(manager, user).unwrap();
    assert!(sources.tables && sources.progress, "{sources:?}");
    let source = Source::Connection { connection: user };
    run(manager, user, &format!("SELECT COUNT(*) FROM ANN.{table} WHERE K + 0 >= 0")).unwrap();
    run(manager, user, &format!("UPDATE ANN.{table} SET V = V WHERE K = 1")).unwrap();
    activity.sample(manager, user, 100 * HEAT_MS).unwrap();
    let read = activity.heat(source, u64::MAX).unwrap().expect("a reading");
    assert!(read.tables_counted, "{read:?}");
    let own = read.tables.iter().find(|t| t.table == table).unwrap_or_else(|| panic!("{read:?}"));
    assert!(own.scans >= 1 && own.rows_read >= 1 && own.rows_written >= 1, "{own:?}");
}

/// [DESIGN] D78 [DOC operator/11-monitoring.md Statement statistics]: a
/// query whose index is dropped mid-recording, its calls scanning the
/// table's 1,048,576 rows since, is told slower, of the seconds the
/// recorder kept, and the second it slowed named; the seconds are given
/// times 5 minutes apart, so the recent part is the second after the drop
/// alone.
pub fn a_slower_statement_is_told(live: &Live) {
    use turborel_studio_core::activity::alerts::{MIN_CALLS, RECENT_MS};
    let (manager, _) = live.manager();
    let user = live.owner(&manager);
    manager.set_autocommit(user, true).unwrap();
    big_table(&manager, user, "SL_T", 20);
    let activity = Activity::new();
    activity.start(&manager, user).unwrap();
    let source = Source::Connection { connection: user };
    let query = |v: u64| {
        run(&manager, user, &format!("SELECT K FROM ANN.SL_T WHERE V = {v}")).unwrap();
    };
    activity.sample(&manager, user, 1_000).unwrap();
    (1..=MIN_CALLS).for_each(query);
    activity.sample(&manager, user, 2_000).unwrap();
    run(&manager, user, "DROP INDEX SL_T_V").unwrap();
    activity.sample(&manager, user, 3_000).unwrap();
    (1..=MIN_CALLS).for_each(query);
    let slow = 3_000 + RECENT_MS + 1_000;
    activity.sample(&manager, user, slow).unwrap();
    let told = activity.alerts(source, slow).unwrap();
    let alert = told.iter().find(|a| a.text.as_deref() == Some("SELECT K FROM ANN.SL_T WHERE V = ?")).unwrap_or_else(|| panic!("{told:?}"));
    assert_eq!((alert.recent_calls, alert.earlier_calls, alert.slowed_at, alert.slowest_at), (MIN_CALLS, MIN_CALLS, slow, slow));
    println!(
        "live: a call took {} µs with the index, {} µs without",
        alert.earlier_micros.checked_div(MIN_CALLS).unwrap(),
        alert.recent_micros.checked_div(MIN_CALLS).unwrap()
    );
    assert_eq!(activity.alerts(source, 3_000).unwrap(), [], "not before it slowed");
    activity.stop(&manager, user);
    run(&manager, user, "DROP TABLE ANN.SL_T CASCADE").unwrap();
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
        let second = activity.detail(Source::Connection { connection: user }, at).unwrap().unwrap();
        assert_eq!(second.detail.statements, [], "nor shown");
    }
    activity.stop(&manager, user);
    manager.close(user).unwrap();
}

/// The first of `connection`'s seconds read in 5 seconds whose point
/// `found` takes, and its detail.
fn until(activity: &Activity, manager: &ConnectionManager, connection: ConnectionId, found: impl Fn(&Point, &Second) -> bool) -> Second {
    for i in 0..50 {
        std::thread::sleep(Duration::from_millis(100));
        let point = activity.sample(manager, connection, 100_000 + i).unwrap();
        let second = activity.detail(Source::Connection { connection }, point.at).unwrap().unwrap();
        if found(&point, &second) {
            return second;
        }
    }
    panic!("no second read in 5 seconds was as looked for");
}

/// [DESIGN] D77 [DESIGN] D57 [DOC operator/11-monitoring.md What each
/// session does] [DOC sql/statements/end-connection.md DESCRIPTION]: a
/// session idle in the transaction holding a row's lock is a root, the
/// session waiting on it beneath, and one waiting on that one beneath it,
/// each timed by the database's clock, the holder's statement not known
/// as the server tells none of an idle session; a statement waiting 2
/// seconds is timed as one running long; End Connection of the holder asks
/// first, and, confirmed, lets its waiter go on. The recording reads no
/// more queries a second for it.
pub fn blocking_is_drawn_as_a_tree(live: &Live) {
    let (manager, _) = live.manager();
    let (user, holder, waiter, second) = (live.owner(&manager), live.owner(&manager), live.owner(&manager), live.owner(&manager));
    manager.set_autocommit(user, true).unwrap();
    run(&manager, user, "CREATE TABLE ANN.BT_T (K INTEGER PRIMARY KEY, V INTEGER)").unwrap();
    run(&manager, user, "INSERT INTO ANN.BT_T VALUES (1, 1), (2, 2)").unwrap();
    let activity = Activity::new();
    activity.start(&manager, user).unwrap();
    run(&manager, holder, "UPDATE ANN.BT_T SET V = 10 WHERE K = 1").unwrap();
    run(&manager, waiter, "UPDATE ANN.BT_T SET V = 20 WHERE K = 2").unwrap();
    std::thread::scope(|scope| {
        let waiting = scope.spawn(|| run(&manager, waiter, "UPDATE ANN.BT_T SET V = 21 WHERE K = 1"));
        until(&activity, &manager, user, |p, _| p.waiting_lock == 1);
        let behind = scope.spawn(|| run(&manager, second, "UPDATE ANN.BT_T SET V = 22 WHERE K = 2"));
        let tree = until(&activity, &manager, user, |p, s| {
            p.waiting_lock == 2 && s.detail.sessions.iter().any(|s| s.statement_ms.is_some_and(|ms| ms >= 2_000))
        });
        let session = |id: &str| tree.detail.sessions.iter().find(|s| s.id == id).unwrap().clone();
        let [root] = tree.blocking.as_slice() else { panic!("one root: {:?}", tree.blocking) };
        let [middle] = root.waiters.as_slice() else { panic!("one waiter: {root:?}") };
        let [last] = middle.waiters.as_slice() else { panic!("one waiter: {middle:?}") };
        assert!(!root.cycle && last.waiters.is_empty());
        let (held, first, next) = (session(&root.id), session(&middle.id), session(&last.id));
        assert_eq!((held.state.as_str(), held.text.as_deref()), ("IDLE", None), "{held:?}");
        assert!(held.transaction_ms.is_some(), "{held:?}");
        assert!(
            first.text.as_deref().is_some_and(|t| t.contains("V = 21")) && first.statement_ms.is_some_and(|ms| ms >= 2_000),
            "{first:?}"
        );
        assert!(next.text.as_deref().is_some_and(|t| t.contains("V = 22")) && next.statement_ms.is_some(), "{next:?}");
        let end = Act::EndConnection { id: root.id.parse().unwrap() };
        let RunAnswer::Confirm(asked) = admin::run(&manager, user, &end, false).unwrap() else { panic!("End Connection ran unasked") };
        assert!(asked.destroys.iter().any(|d| d.starts_with(&format!("END CONNECTION {}", root.id))), "{asked:?}");
        assert!(matches!(admin::run(&manager, user, &end, true).unwrap(), RunAnswer::Ran(_)));
        waiting.join().unwrap().unwrap();
        let _ = until(&activity, &manager, user, |p, _| p.waiting_lock == 1);
        run(&manager, waiter, "COMMIT").unwrap();
        behind.join().unwrap().unwrap();
        run(&manager, second, "COMMIT").unwrap();
    });
    let began = Instant::now();
    for i in 0..20_u64 {
        activity.sample(&manager, user, 200_000 + i).unwrap();
    }
    println!("live: an activity second, its tree drawn of it, read in {:?} on average", began.elapsed() / 20);
    activity.stop(&manager, user);
    let _ = manager.close(holder); // Ended already, by END CONNECTION.
    for id in [waiter, second] {
        manager.close(id).unwrap();
    }
    run(&manager, user, "DROP TABLE ANN.BT_T CASCADE").unwrap();
}
