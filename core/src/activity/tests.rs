//! The recorder and its files, without a server.

use super::heat::{Counted, IndexCount};
use super::probes::{Counts, Read, SessionRow, StatementRow};
use super::recorder::{KEPT_MS, MAX_BYTES, Recorder};
use super::{Activity, MAX_FILE_BYTES, Source};

/// A second's read: `calls` so far, the sessions counted by `groups`, one
/// statement of `calls` so far, and a session running `text`.
fn read(calls: u64, groups: &[(&str, Option<&str>, u32)], text: &str) -> Read {
    Read {
        now: format!("2026-12-01 12:00:{calls:02}+00:00"),
        calls,
        counts: Some(Counts {
            workers_busy: 1,
            statements_waiting: 0,
            committed: calls,
            rolled_back: 0,
            rows_read: None,
            rows_written: None,
        }),
        groups: Some(groups.iter().map(|(s, w, n)| ((*s).to_owned(), w.map(str::to_owned), *n)).collect()),
        sessions: vec![SessionRow {
            cells: ["7", "ANN", "RUNNING", "app", text, "t0", "t0", "LOCK", "ANN.T", "8"].into_iter().map(|c| Some(c.to_owned())).collect(),
        }],
        sessions_cut: false,
        statements: vec![StatementRow {
            id: "A1".into(),
            user: "ANN".into(),
            text: Some("SELECT ?".into()),
            counts: (calls, calls.saturating_mul(10), calls),
            buckets: vec![(4, calls)],
        }],
        statements_cut: false,
        steps: Vec::new(),
    }
}

/// [DESIGN] D76: each point counts what happened since the one before:
/// none of the first, the calls, transactions and a statement's runs in
/// its second, and their buckets of time (D78); the sessions counted by state and by what they wait on.
#[test]
fn a_point_counts_its_second() {
    let mut recorder = Recorder::new();
    recorder.baseline(vec![StatementRow { id: "A1".into(), user: "ANN".into(), text: None, counts: (4, 40, 4), buckets: vec![(4, 4)] }]);
    let first = recorder.record(1_000, read(5, &[("IDLE", None, 3)], "X"));
    assert_eq!((first.calls, first.committed, first.interval_ms, first.idle), (None, None, 0, 3));
    let groups =
        [("RUNNING", None, 2), ("RUNNING", Some("LOCK"), 1), ("RUNNING", Some("IO"), 4), ("RUNNING", Some("WORKER"), 5), ("IDLE", None, 6)];
    let second = recorder.record(2_000, read(9, &groups, "X"));
    assert_eq!((second.calls, second.committed, second.interval_ms), (Some(4), Some(4), 1_000));
    assert_eq!((second.running, second.waiting_lock, second.waiting_io, second.waiting_worker, second.idle), (2, 1, 4, 5, 6));
    assert_eq!(second.rows_read, None, "of a server that counts none");
    let detail = recorder.detail(2_000).unwrap();
    assert_eq!((detail.statements[0].calls, detail.statements[0].micros), (4, 40));
    assert_eq!(detail.statements[0].latency, [(4, 4)], "D78: its calls by the bucket of their time, in the second");
    assert_eq!(recorder.detail(1_500).unwrap().at, 1_000, "the latest second before");
    assert_eq!(recorder.detail(999), None);
    let session = &detail.sessions[0];
    assert_eq!((session.id.as_str(), session.waiting_on.as_deref(), session.lock_holder.as_deref()), ("7", Some("LOCK"), Some("8")));
}

/// [DESIGN] D76: a count that goes back, as after a restart, is no count,
/// and a statement's runs begin again from what it shows; a statement not
/// run in the second is not listed.
#[test]
fn a_count_that_goes_back_is_none() {
    let mut recorder = Recorder::new();
    recorder.record(1_000, read(50, &[], "X"));
    let after = recorder.record(2_000, read(3, &[], "X"));
    assert_eq!((after.calls, after.committed), (None, None));
    assert_eq!(recorder.detail(2_000).unwrap().statements[0].calls, 3);
    assert_eq!(recorder.detail(2_000).unwrap().statements[0].latency, [(4, 3)], "its buckets begin again too");
    recorder.record(3_000, read(3, &[], "X"));
    assert_eq!(recorder.detail(3_000).unwrap().statements, []);
}

/// [DESIGN] D76: a recording keeps an hour, the oldest seconds let go; a
/// text is kept once however many seconds name it, so its bytes are
/// counted once; and a clock set back keeps the timeline in order.
#[test]
fn a_recording_keeps_an_hour_and_each_text_once() {
    let mut recorder = Recorder::new();
    let long = "x".repeat(2_000);
    recorder.record(0, read(1, &[], &long));
    let one = recorder.bytes();
    recorder.record(1_000, read(2, &[], &long));
    assert!(recorder.bytes().saturating_sub(one) < 1_000, "the text counted once");
    recorder.record(KEPT_MS + 1_000, read(3, &[], "Y"));
    assert_eq!(recorder.points().iter().map(|p| p.at).collect::<Vec<_>>(), [1_000, KEPT_MS + 1_000]);
    let back = recorder.record(500, read(4, &[], "Y"));
    assert_eq!(back.at, KEPT_MS + 1_000);
}

/// [DESIGN] D76 [RULE] R-SAFE-3: a recording keeps at most `MAX_BYTES`,
/// the oldest seconds let go first.
#[test]
fn a_recording_keeps_at_most_its_bytes() {
    let mut recorder = Recorder::new();
    let mut at = 0_u64;
    while recorder.seconds().next().is_none_or(|(p, _)| p.at == 0) {
        let text = format!("{at:08}{}", "x".repeat(1_990));
        recorder.record(at, read(at, &[], &text));
        at += 1;
        assert!(recorder.bytes() <= MAX_BYTES);
    }
    assert!(at > 1_000, "many seconds kept before the first let go");
}

/// [DESIGN] D76 [DESIGN] D78 [RULE] R-FMT-1 R-SEC-2: a recording saved is
/// opened again whole, its hot indexes with it, each text once in its file,
/// its owner's alone; a file of another
/// format, or naming a text it has not, or too long, is refused.
#[test]
fn a_recording_is_saved_and_opened() {
    let activity = Activity::new();
    let path = crate::testing::scratch("activity/file").join("activity.json");
    let mut recorder = Recorder::new();
    recorder.record(1_000, read(1, &[("RUNNING", Some("LOCK"), 1)], "UPDATE T SET V = 3"));
    recorder.record(2_000, read(4, &[], "UPDATE T SET V = 3"));
    let index = |searches| IndexCount { schema: "ANN".into(), table: "T".into(), index: "T_K".into(), searches, entries_read: searches };
    recorder.heat_mut().record(1_000, Counted { indexes: vec![index(1)], cut: false, tables: None });
    recorder.heat_mut().record(2_000, Counted { indexes: vec![index(9)], cut: false, tables: None });
    activity.insert_for_tests(7, recorder);
    activity.save(7, "orders", &path).unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.matches("UPDATE T SET V = 3").count(), 1, "{text}");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(std::fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
    }
    let opened = activity.open(&path).unwrap();
    assert_eq!((opened.name.as_str(), opened.points.len()), ("orders", 2));
    assert_eq!(opened.points, activity.view(Source::Connection { connection: 7 }, "orders").unwrap().points);
    let detail = activity.detail(Source::File, 1_000).unwrap().unwrap().detail;
    assert_eq!(detail.sessions[0].text.as_deref(), Some("UPDATE T SET V = 3"));
    assert_eq!(activity.heat(Source::File, 2_000).unwrap(), activity.heat(Source::Connection { connection: 7 }, 2_000).unwrap());
    assert_eq!(activity.heat(Source::File, 2_000).unwrap().map(|h| h.indexes[0].searches), Some(8));
    std::fs::write(&path, text.replacen("\"format\": 1", "\"format\": 2", 1)).unwrap();
    assert!(activity.open(&path).unwrap_err().message.contains("format 2"));
    let stray = text.replacen("\"texts\": [", "\"texts\": [\"spare\",", 1).replace("\"text\": 0", "\"text\": 9");
    std::fs::write(&path, stray).unwrap();
    assert!(activity.open(&path).unwrap_err().message.contains("no text numbered 9"));
    std::fs::File::create(&path).unwrap().set_len(MAX_FILE_BYTES + 1).unwrap();
    assert!(activity.open(&path).unwrap_err().message.contains("longer than"));
    assert!(activity.detail(Source::Connection { connection: 9 }, 0).unwrap_err().message.contains("not being recorded"));
    assert!(activity.detail(Source::File, 0).is_ok(), "the file opened before stays");
}

/// [STUDIO An activity recording] [RULE] R-FMT-2: the manual's example of
/// a recording is read back, each text in its place.
#[test]
fn the_manuals_recording_is_read() {
    let path = crate::testing::scratch("activity/manual").join("activity.json");
    std::fs::write(&path, crate::testing::manual_json("appendix/d-files.md", "An activity recording")).unwrap();
    let activity = Activity::new();
    let opened = activity.open(&path).unwrap();
    assert_eq!((opened.name.as_str(), opened.points.len(), opened.points[0].waiting_lock), ("Orders", 1, 1));
    let second = activity.detail(Source::File, 1_795_046_400_000).unwrap().unwrap();
    let detail = &second.detail;
    assert_eq!(detail.sessions[0].text.as_deref(), Some("UPDATE T SET V = 3 WHERE K = 1"));
    assert_eq!((detail.sessions[0].statement_ms, detail.sessions[0].transaction_ms), (Some(2_400), Some(2_400)));
    assert_eq!(detail.statements[0].text.as_deref(), Some("SELECT V FROM T WHERE K = ?"));
    let heat = activity.heat(Source::File, 1_795_046_400_000).unwrap().unwrap();
    assert_eq!((heat.indexes[0].index.as_str(), heat.tables[0].searches), ("T_K", 60));
    assert_eq!((second.blocking[0].id.as_str(), second.blocking[0].waiters[0].id.as_str()), ("8", "7"));
}

/// [DESIGN] D77 [DOC operator/11-monitoring.md What each session does]: a
/// session's statement and transaction are timed from when each began to
/// the database's clock of the same second, not Studio's; a time the
/// server did not give is none.
#[test]
fn a_session_is_timed_by_the_database_clock() {
    let mut recorder = Recorder::new();
    let mut second = read(5, &[], "X");
    second.sessions[0].cells[5] = Some("2026-12-01 11:59:58.500000+00:00".into());
    second.sessions[0].cells[6] = Some("2026-12-01 12:59:00+01:00".into());
    second.sessions.push(SessionRow { cells: vec![Some("8".into()), Some("BOB".into()), Some("IDLE".into())] });
    recorder.record(1_000, second);
    let detail = recorder.detail(1_000).unwrap();
    assert_eq!((detail.sessions[0].statement_ms, detail.sessions[0].transaction_ms), (Some(6_500), Some(65_000)));
    assert_eq!((detail.sessions[1].statement_ms, detail.sessions[1].transaction_ms), (None, None));
}

/// [DESIGN] D86 [DOC operator/11-monitoring.md How far a statement has
/// gone]: each step of a running statement is kept with its session, a
/// member's part and its counts as read, one of a connection not read
/// left out; a recording saved and opened keeps them.
#[test]
fn a_statements_steps_are_kept_with_its_session() {
    use super::progress::step;
    let cells = |c: &[&str]| -> Vec<Option<String>> { c.iter().map(|v| (!v.is_empty()).then(|| (*v).to_owned())).collect() };
    let mut second = read(1, &[("RUNNING", None, 1)], "SELECT 1");
    second.steps = vec![
        step(&cells(&["7", "0", "SeqScan", "", "4096", "100000"])),
        step(&cells(&["7", "0", "SeqScan", "2", "", "50000"])),
        step(&cells(&["9", "1", "Sort", "", "10", ""])),
    ];
    let mut recorder = Recorder::new();
    recorder.record(1_000, second);
    let detail = recorder.detail(1_000).unwrap();
    let steps = &detail.sessions[0].progress;
    assert_eq!(steps.len(), 2, "the step of connection 9 has no session read");
    assert_eq!(
        (steps[0].kind.as_str(), steps[0].member.as_deref(), steps[0].rows_done, steps[0].rows_estimated),
        ("SeqScan", None, Some(4096), Some(100_000))
    );
    assert_eq!((steps[1].member.as_deref(), steps[1].rows_done), (Some("2"), None));
    let json = serde_json::to_string(&detail.sessions[0]).unwrap();
    assert!(json.contains("\"rowsDone\":4096"), "{json}");
    let back: super::recorder::SessionAt<String> = serde_json::from_str(&json).unwrap();
    assert_eq!(back.progress, *steps);
    assert_eq!(detail.sessions[0].retexted::<String>().progress, *steps);
}
