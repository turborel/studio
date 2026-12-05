//! The flight recorder (RULES.md D76): each second's probes kept as a
//! point of the timeline and its detail, the sessions and statements behind
//! it, in memory, the oldest let go past `KEPT_MS` or `MAX_BYTES`. Counts
//! are kept as what changed since the second before, so a point says what
//! happened in its second. A statement's text kept once, however many
//! seconds name it.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use super::clock::elapsed_ms;
use super::heat::{Heat, HeatKept};
use super::probes::{Read, SessionRow, StatementRow};

/// How long a recording keeps its seconds: an hour, in milliseconds.
pub const KEPT_MS: u64 = 60 * 60 * 1000;
/// The most bytes a recording keeps, its texts counted once: 64 MiB.
pub const MAX_BYTES: usize = 64 * 1024 * 1024;
/// The most statements whose counts are followed between seconds; past it
/// they are followed afresh, as the server keeps 1000 by default
/// (`[DOC operator/11-monitoring.md Statement statistics]`).
const MAX_FOLLOWED: usize = 100_000;
/// The bytes a point and its detail take beside their texts, counted as a
/// bound.
const POINT_BYTES: usize = 256;
/// The bytes a session or a statement of a second takes beside its text.
const ROW_BYTES: usize = 192;
/// The bytes a statement's bucket of a second takes.
const BUCKET_BYTES: usize = 16;

/// A second of the timeline: what happened in it, each count since the
/// point before.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Point {
    /// When it was read, in milliseconds since 1970, by Studio's clock.
    pub at: u64,
    /// The milliseconds since the point before; 0 of the first.
    pub interval_ms: u64,
    /// The statements' calls since the point before; none of the first.
    pub calls: Option<u64>,
    /// The sessions running a statement and not waiting.
    pub running: u32,
    /// The sessions idle, or logging in.
    pub idle: u32,
    /// The sessions waiting on a lock.
    pub waiting_lock: u32,
    /// The sessions waiting on the log's sync.
    pub waiting_io: u32,
    /// The sessions waiting for a worker.
    pub waiting_worker: u32,
    /// Whether the sessions were read: none of an embedded database.
    pub sessions: bool,
    /// The workers running a statement, if the monitor sees SERVER.
    pub workers_busy: Option<u64>,
    /// The statements waiting for a worker, if the monitor sees SERVER.
    pub statements_waiting: Option<u64>,
    /// Transactions committed since the point before.
    pub committed: Option<u64>,
    /// Transactions rolled back since the point before.
    pub rolled_back: Option<u64>,
    /// Rows read since the point before, where counted.
    pub rows_read: Option<u64>,
    /// Rows written since the point before, where counted.
    pub rows_written: Option<u64>,
}

/// A session behind a second.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SessionAt<T = Arc<str>> {
    /// Its connection's ID.
    pub id: String,
    /// Its user.
    pub user: Option<String>,
    /// RUNNING, IDLE or LOGIN.
    pub state: String,
    /// The application its client named.
    pub application: Option<String>,
    /// The statement it runs, its first 2000 characters.
    pub text: Option<T>,
    /// When the statement began.
    pub statement_began: Option<String>,
    /// When its transaction began.
    pub transaction_began: Option<String>,
    /// LOCK, IO or WORKER, if it waits.
    pub waiting_on: Option<String>,
    /// The table or row it waits for.
    pub lock_name: Option<String>,
    /// The connection holding that lock.
    pub lock_holder: Option<String>,
    /// The milliseconds since its statement began, by the database's clock
    /// of the second (D77).
    pub statement_ms: Option<u64>,
    /// The milliseconds since its transaction began, by the same clock.
    pub transaction_ms: Option<u64>,
    /// How far its statement has gone, each step of it that counts its
    /// rows, of a server that tells it (RULES.md D86).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub progress: Vec<super::progress::StepAt>,
}

/// A statement run in a second, its counts those of the second.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct StatementAt<T = Arc<str>> {
    /// STATEMENT_ID.
    pub id: String,
    /// The user who ran it.
    pub user: String,
    /// Its normalized text, or none if another user's not shown.
    pub text: Option<T>,
    /// Its calls in the second.
    pub calls: u64,
    /// The microseconds of their work.
    pub micros: u64,
    /// The rows they read.
    pub rows_read: u64,
    /// Its calls in the second by STATEMENT_LATENCY's bucket of their
    /// time, each bucket that has some by its number, of a database that
    /// tells them (RULES.md D78).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub latency: Vec<(u8, u64)>,
}

/// The sessions and statements behind a second.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Detail<T = Arc<str>> {
    /// The second's time, as its point's.
    pub at: u64,
    /// The sessions running or in a transaction.
    pub sessions: Vec<SessionAt<T>>,
    /// Whether there were more than those kept.
    pub sessions_cut: bool,
    /// The statements run in the second, the costliest first.
    pub statements: Vec<StatementAt<T>>,
    /// Whether there were more than those kept.
    pub statements_cut: bool,
}

/// A second kept: its point, its detail and the bytes they take.
#[derive(Debug, Clone)]
struct Kept {
    point: Point,
    detail: Detail,
    bytes: usize,
}

/// Where the counts stood at the second before.
#[derive(Debug, Clone, Default)]
struct Before {
    now: Option<String>,
    calls: Option<u64>,
    committed: Option<u64>,
    rolled_back: Option<u64>,
    rows_read: Option<u64>,
    rows_written: Option<u64>,
    at: Option<u64>,
    statements: HashMap<(String, String), Followed>,
}

/// Where a statement's counts stood: CALLS, TOTAL_MICROS and ROWS_READ,
/// and its calls in each bucket of their time.
#[derive(Debug, Clone, Default)]
struct Followed {
    counts: (u64, u64, u64),
    buckets: Vec<(u8, u64)>,
}

/// The calls in each bucket of `now` since `before`, both by bucket; of a
/// count that went back, as after a restart, `now`'s whole.
fn buckets_since(now: &[(u8, u64)], before: &[(u8, u64)], restarted: bool) -> Vec<(u8, u64)> {
    now.iter()
        .filter_map(|&(bucket, calls)| {
            let was = if restarted { 0 } else { before.iter().find(|(b, _)| *b == bucket).map_or(0, |(_, c)| *c) };
            let new = calls.checked_sub(was).unwrap_or(calls);
            (new > 0).then_some((bucket, new))
        })
        .collect()
}

/// A recording: its seconds, the oldest first, and where the counts stood.
#[derive(Debug, Default)]
pub struct Recorder {
    kept: VecDeque<Kept>,
    bytes: usize,
    texts: HashSet<Arc<str>>,
    before: Before,
    heat: HeatKept,
}

/// What changed of a count since `before`: none of the first, or of a count
/// that went back, as after a restart.
fn since(now: Option<u64>, before: Option<u64>) -> Option<u64> {
    now.zip(before).and_then(|(n, b)| n.checked_sub(b))
}

impl Recorder {
    /// A recording of nothing yet.
    pub fn new() -> Recorder {
        Recorder::default()
    }

    /// Begins counting each statement of `baseline` from where it stands.
    pub fn baseline(&mut self, baseline: Vec<StatementRow>) {
        for s in baseline.into_iter().take(MAX_FOLLOWED) {
            self.before.statements.insert((s.id, s.user), Followed { counts: s.counts, buckets: s.buckets });
        }
    }

    /// The database's clock of the second before, which the next second's
    /// statements are read since.
    pub fn since(&self) -> Option<&str> {
        self.before.now.as_deref()
    }

    /// `text`, kept once.
    fn intern(&mut self, text: Option<String>) -> (Option<Arc<str>>, usize) {
        let Some(text) = text else { return (None, 0) };
        if let Some(kept) = self.texts.get(text.as_str()) {
            return (Some(Arc::clone(kept)), 0);
        }
        let kept: Arc<str> = Arc::from(text);
        self.texts.insert(Arc::clone(&kept));
        let len = kept.len();
        (Some(kept), len)
    }

    /// Keeps the second `read` at `at`, by Studio's clock, and gives its point.
    pub fn record(&mut self, at: u64, read: Read) -> Point {
        // A clock set back keeps the timeline in order.
        let at = at.max(self.before.at.unwrap_or(0));
        let point = self.point(at, &read);
        let mut bytes = POINT_BYTES;
        let mut sessions: Vec<SessionAt> = read.sessions.into_iter().map(|row| self.session(row, &read.now, &mut bytes)).collect();
        for row in read.steps {
            if let Some(s) = sessions.iter_mut().find(|s| s.id == row.connection) {
                bytes = bytes.saturating_add(ROW_BYTES);
                s.progress.push(row.step);
            }
        }
        let statements = self.statements(read.statements, &mut bytes);
        let detail = Detail { at, sessions, sessions_cut: read.sessions_cut, statements, statements_cut: read.statements_cut };
        self.before.now = Some(read.now);
        self.before.at = Some(at);
        self.kept.push_back(Kept { point: point.clone(), detail, bytes });
        self.bytes = self.bytes.saturating_add(bytes);
        self.let_go(at);
        point
    }

    /// The point of `read` at `at`, its counts since the second before.
    fn point(&mut self, at: u64, read: &Read) -> Point {
        let counts = read.counts;
        let mut point = Point {
            at,
            interval_ms: self.before.at.map_or(0, |b| at.saturating_sub(b)),
            calls: since(Some(read.calls), self.before.calls),
            sessions: read.groups.is_some(),
            workers_busy: counts.map(|c| c.workers_busy),
            statements_waiting: counts.map(|c| c.statements_waiting),
            committed: since(counts.map(|c| c.committed), self.before.committed),
            rolled_back: since(counts.map(|c| c.rolled_back), self.before.rolled_back),
            rows_read: since(counts.and_then(|c| c.rows_read), self.before.rows_read),
            rows_written: since(counts.and_then(|c| c.rows_written), self.before.rows_written),
            ..Point::default()
        };
        for (state, waiting, n) in read.groups.iter().flatten() {
            let slot = match (state.as_str(), waiting.as_deref()) {
                (_, Some("LOCK")) => &mut point.waiting_lock,
                (_, Some("IO")) => &mut point.waiting_io,
                (_, Some("WORKER")) => &mut point.waiting_worker,
                ("RUNNING", _) => &mut point.running,
                _ => &mut point.idle,
            };
            *slot = slot.saturating_add(*n);
        }
        self.before.calls = Some(read.calls);
        self.before.committed = counts.map(|c| c.committed);
        self.before.rolled_back = counts.map(|c| c.rolled_back);
        self.before.rows_read = counts.and_then(|c| c.rows_read);
        self.before.rows_written = counts.and_then(|c| c.rows_written);
        point
    }

    /// A session of a second, its text kept once, its bytes counted, how
    /// long it has run and held its transaction counted to `now`, the
    /// database's clock of the second.
    fn session(&mut self, row: SessionRow, now: &str, bytes: &mut usize) -> SessionAt {
        let mut cells = row.cells.into_iter();
        let mut next = || cells.next().flatten();
        let (id, user, state, application) = (next().unwrap_or_default(), next(), next().unwrap_or_default(), next());
        let (text, text_bytes) = self.intern(next());
        let (statement_began, transaction_began) = (next(), next());
        let since = |began: &Option<String>| began.as_deref().and_then(|b| elapsed_ms(now, b));
        let session = SessionAt {
            id,
            user,
            state,
            application,
            text,
            statement_ms: since(&statement_began),
            transaction_ms: since(&transaction_began),
            statement_began,
            transaction_began,
            waiting_on: next(),
            lock_name: next(),
            lock_holder: next(),
            progress: Vec::new(),
        };
        *bytes = bytes.saturating_add(ROW_BYTES).saturating_add(text_bytes);
        session
    }

    /// The statements of a second, each counted since where it stood.
    fn statements(&mut self, rows: Vec<StatementRow>, bytes: &mut usize) -> Vec<StatementAt> {
        if self.before.statements.len() > MAX_FOLLOWED {
            self.before.statements.clear();
        }
        let mut found = Vec::with_capacity(rows.len());
        for row in rows {
            let (calls, micros, read) = row.counts;
            let key = (row.id, row.user);
            let before = self.before.statements.insert(key.clone(), Followed { counts: row.counts, buckets: row.buckets.clone() });
            let before = before.unwrap_or_default();
            let (c0, m0, r0) = before.counts;
            let restarted = calls < c0;
            let (calls, micros, rows_read) = if restarted {
                (calls, micros, read)
            } else {
                (calls.saturating_sub(c0), micros.saturating_sub(m0), read.saturating_sub(r0))
            };
            if calls == 0 {
                continue;
            }
            let latency = buckets_since(&row.buckets, &before.buckets, restarted);
            let (text, text_bytes) = self.intern(row.text);
            *bytes = bytes.saturating_add(ROW_BYTES).saturating_add(text_bytes).saturating_add(latency.len().saturating_mul(BUCKET_BYTES));
            found.push(StatementAt { id: key.0, user: key.1, text, calls, micros, rows_read, latency });
        }
        found
    }

    /// Lets go the seconds older than `KEPT_MS` before `now`, and the
    /// oldest while past `MAX_BYTES`; and the texts no second names.
    fn let_go(&mut self, now: u64) {
        let mut gone = false;
        while let Some(oldest) = self.kept.front() {
            if now.saturating_sub(oldest.point.at) <= KEPT_MS && self.bytes <= MAX_BYTES {
                break;
            }
            self.bytes = self.bytes.saturating_sub(oldest.bytes);
            self.kept.pop_front();
            gone = true;
        }
        if gone {
            self.texts.retain(|t| Arc::strong_count(t) > 1);
        }
    }

    /// Every point kept, the oldest first.
    pub fn points(&self) -> Vec<Point> {
        self.kept.iter().map(|k| k.point.clone()).collect()
    }

    /// The detail of the second at `at`, or the latest before it, its
    /// texts given whole.
    pub fn detail(&self, at: u64) -> Option<Detail<String>> {
        let i = self.kept.partition_point(|k| k.point.at <= at);
        self.kept.get(i.checked_sub(1)?).map(|k| k.detail.texts(ToString::to_string))
    }

    /// The hot indexes' readings kept (RULES.md D78).
    pub fn heat(&self) -> &HeatKept {
        &self.heat
    }

    /// The hot indexes' readings, to keep another.
    pub fn heat_mut(&mut self) -> &mut HeatKept {
        &mut self.heat
    }

    /// The recording with the hot indexes' readings `heats`, as read back
    /// from a file.
    #[must_use]
    pub fn with_heat(mut self, heats: Vec<Heat>) -> Recorder {
        self.heat = HeatKept::of(heats);
        self
    }

    /// The bytes kept.
    pub fn bytes(&self) -> usize {
        self.bytes
    }

    /// Every second kept, its point and detail, the oldest first.
    pub fn seconds(&self) -> impl Iterator<Item = (&Point, &Detail)> {
        self.kept.iter().map(|k| (&k.point, &k.detail))
    }

    /// A recording of `seconds`, as read back from a file, each text the
    /// one of `texts` its number names.
    ///
    /// # Errors
    ///
    /// The number of a text `texts` has not.
    pub fn of(texts: &[String], seconds: Vec<(Point, Detail<u32>)>) -> Result<Recorder, String> {
        let mut recorder = Recorder::new();
        for (point, detail) in seconds {
            let mut bytes = POINT_BYTES;
            let mut text = |i: Option<u32>, recorder: &mut Recorder| -> Result<Option<Arc<str>>, String> {
                let Some(i) = i else { return Ok(None) };
                let found = texts.get(usize::try_from(i).unwrap_or(usize::MAX)).ok_or_else(|| format!("no text numbered {i}"))?;
                let (kept, b) = recorder.intern(Some(found.clone()));
                bytes = bytes.saturating_add(ROW_BYTES).saturating_add(b);
                Ok(kept)
            };
            let mut sessions = Vec::with_capacity(detail.sessions.len());
            for s in detail.sessions {
                sessions.push(SessionAt { text: text(s.text, &mut recorder)?, ..s.retexted() });
            }
            let mut statements = Vec::with_capacity(detail.statements.len());
            for s in detail.statements {
                statements.push(StatementAt { text: text(s.text, &mut recorder)?, ..s.retexted() });
            }
            let detail =
                Detail { at: detail.at, sessions, sessions_cut: detail.sessions_cut, statements, statements_cut: detail.statements_cut };
            recorder.bytes = recorder.bytes.saturating_add(bytes);
            recorder.kept.push_back(Kept { point, detail, bytes });
        }
        Ok(recorder)
    }
}

impl<T> Detail<T> {
    /// The detail, each text made another kind by `of`.
    pub fn texts<U>(&self, mut of: impl FnMut(&T) -> U) -> Detail<U> {
        Detail {
            at: self.at,
            sessions: self.sessions.iter().map(|s| SessionAt { text: s.text.as_ref().map(&mut of), ..s.retexted() }).collect(),
            sessions_cut: self.sessions_cut,
            statements: self.statements.iter().map(|s| StatementAt { text: s.text.as_ref().map(&mut of), ..s.retexted() }).collect(),
            statements_cut: self.statements_cut,
        }
    }
}

impl<T> SessionAt<T> {
    /// The session, its text left out, to be given one of another kind.
    pub fn retexted<U>(&self) -> SessionAt<U> {
        SessionAt {
            id: self.id.clone(),
            user: self.user.clone(),
            state: self.state.clone(),
            application: self.application.clone(),
            text: None,
            statement_began: self.statement_began.clone(),
            transaction_began: self.transaction_began.clone(),
            waiting_on: self.waiting_on.clone(),
            lock_name: self.lock_name.clone(),
            lock_holder: self.lock_holder.clone(),
            statement_ms: self.statement_ms,
            transaction_ms: self.transaction_ms,
            progress: self.progress.clone(),
        }
    }
}

impl<T> StatementAt<T> {
    /// The statement, its text left out, to be given one of another kind.
    pub fn retexted<U>(&self) -> StatementAt<U> {
        StatementAt {
            id: self.id.clone(),
            user: self.user.clone(),
            text: None,
            calls: self.calls,
            micros: self.micros,
            rows_read: self.rows_read,
            latency: self.latency.clone(),
        }
    }
}
