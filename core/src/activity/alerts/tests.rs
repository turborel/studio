//! Slower statements found of a recording's seconds, without a server.

use std::sync::Arc;

use super::{MAX_ALERTS, RECENT_MS, alerts};
use crate::activity::recorder::{Detail, StatementAt};

/// A statement of ANN's, `id`, of `calls` in a second, each taking `micros`.
fn ran(id: &str, calls: u64, micros: u64) -> StatementAt {
    StatementAt {
        id: id.into(),
        user: "ANN".into(),
        text: Some(Arc::from(format!("SELECT {id}"))),
        calls,
        micros: calls.saturating_mul(micros),
        rows_read: 0,
    }
}

/// The seconds from `from` to `to`, by second, each of `statements`.
fn seconds(from: u64, to: u64, statements: &[StatementAt]) -> Vec<Detail> {
    (from..to).map(|s| Detail { at: s.saturating_mul(1_000), statements: statements.to_vec(), ..Detail::default() }).collect()
}

/// [DESIGN] D78: a statement whose calls take many times as long over the
/// last 5 minutes as before is told, with its calls and time on each side,
/// the first second it slowed and the slowest; its text is the recorder's.
#[test]
fn a_statement_that_got_slower_is_told() {
    let mut all = seconds(0, 600, &[ran("A", 2, 1_100), ran("B", 2, 1_100)]);
    all.extend(seconds(600, 700, &[ran("A", 2, 1_100), ran("B", 2, 1_100)]));
    all.extend(seconds(700, 900, &[ran("A", 2, 12_100), ran("B", 2, 1_200)]));
    all.push(Detail { at: 900_000, statements: vec![ran("A", 1, 20_000)], ..Detail::default() });
    let found = alerts(all.iter(), 900_000);
    assert_eq!(found.len(), 1, "{found:?}");
    let a = &found[0];
    assert_eq!((a.id.as_str(), a.user.as_str(), a.text.as_deref()), ("A", "ANN", Some("SELECT A")));
    assert_eq!((a.earlier_calls, a.earlier_micros), (1_202, 1_202 * 1_100), "the seconds up to 600 s, it among them");
    assert_eq!((a.recent_calls, a.slowed_at, a.slowest_at), (2 * 299 + 1, 700_000, 900_000));
    assert_eq!(alerts(all.iter(), 700_000), [], "before it slowed");
}

/// [DESIGN] D78: no alert of too few calls on either side, of a statement
/// less than 3 times slower, or slower by less than a millisecond a call;
/// none of a recording all recent.
#[test]
fn noise_does_not_alert() {
    let recent = 300;
    assert_eq!(RECENT_MS, recent * 1_000, "the recent part, in seconds");
    let judged = |before: StatementAt, after: StatementAt| {
        let mut all = seconds(0, 100, std::slice::from_ref(&before));
        all.extend(seconds(100, 100 + recent, std::slice::from_ref(&after)));
        alerts(all.iter(), (100 + recent - 1) * 1_000).len()
    };
    assert_eq!(judged(ran("A", 1, 1_000), ran("A", 1, 10_000)), 1, "the case alerted");
    let few = |calls| {
        let mut all = seconds(0, calls, &[ran("A", 1, 1_000)]);
        all.extend(seconds(300, 300 + calls, &[ran("A", 1, 10_000)]));
        alerts(all.iter(), 300_000 + calls * 1_000).len()
    };
    assert_eq!((few(19), few(20)), (0, 1), "20 calls on each side");
    assert_eq!(judged(ran("A", 1, 1_000), ran("A", 1, 2_999)), 0, "less than 3 times");
    assert_eq!(judged(ran("A", 1, 100), ran("A", 1, 900)), 0, "by less than a millisecond");
    assert_eq!(alerts(seconds(0, 200, &[ran("A", 1, 1_000)]).iter(), 199_000), []);
}

/// [DESIGN] D78 [RULE] R-SAFE-3: the most slowed first, at most
/// `MAX_ALERTS`.
#[test]
fn the_most_slowed_come_first() {
    let before: Vec<_> = (0..30_u64).map(|i| ran(&format!("S{i:02}"), 1, 1_000)).collect();
    let after: Vec<_> = (0..30_u64).map(|i| ran(&format!("S{i:02}"), 1, 4_000 + i * 1_000)).collect();
    let mut all = seconds(0, 100, &before);
    all.extend(seconds(100, 400, &after));
    let found = alerts(all.iter(), 399_000);
    assert_eq!(found.len(), MAX_ALERTS);
    assert_eq!((found[0].id.as_str(), found[MAX_ALERTS - 1].id.as_str()), ("S29", "S10"));
}
