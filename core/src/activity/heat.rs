//! Hot tables and indexes (RULES.md D78): each index's searches and the
//! entries they read, of INDEX_STATISTICS, read on the recording's
//! monitoring connection each `HEAT_MS` and counted since the reading
//! before, so a reading says which indexes were searched in its seconds; a
//! table's are those of its indexes summed, the reads made through them
//! (`[DOC operator/11-monitoring.md Table and index statistics]`). Of a
//! newer server, each table's own scans, rows read and rows written, of
//! TABLE_ACTIVITY, are read with them and counted the same way
//! (`[DOC operator/11-monitoring.md Table activity]`, RULES.md D86).

use std::collections::{HashMap, VecDeque};

use serde::{Deserialize, Serialize};

use super::probes::{count, rows};
use super::recorder::KEPT_MS;
use crate::connections::manager::ConnectionManager;
use crate::error::Result;
use crate::events::ConnectionId;

/// How often the indexes are read while recording, in milliseconds: each 5
/// seconds, as each second's five queries are the recording's main cost;
/// each second read past it while the window is hidden.
pub const HEAT_MS: u64 = 5_000;
/// The most indexes read of a reading, those searched most since the
/// database opened first.
pub const MAX_INDEXES_READ: u32 = 1_000;
/// The most indexes, and tables, kept of a reading, the hottest first.
pub const MAX_HOT: usize = 50;
/// The most bytes the readings keep, the oldest let go first.
const MAX_HEAT_BYTES: usize = 16 * 1024 * 1024;
/// The bytes a reading, or a row of one, takes beside its names, counted as
/// a bound.
const ROW_BYTES: usize = 64;

/// The indexes searched since the database opened, the most searched first
/// (`[DOC operator/11-monitoring.md Table and index statistics]`); the view
/// named as every probe names it (`probes::PROBE_NAME`), so its statement
/// is left out of the statements counted.
const INDEXES: &str = "SELECT TABLE_SCHEMA, TABLE_NAME, INDEX_NAME, SEARCHES, ENTRIES_READ \
     FROM INFORMATION_SCHEMA.INDEX_STATISTICS AS STUDIO_ACTIVITY_PROBE WHERE SEARCHES > 0 ORDER BY SEARCHES DESC";

/// Each table's own counts since the database opened or it was made, the
/// view named as every probe names it.
const TABLES: &str = "SELECT TABLE_SCHEMA, TABLE_NAME, SCANS, ROWS_READ, ROWS_INSERTED, ROWS_UPDATED, ROWS_DELETED \
     FROM INFORMATION_SCHEMA.TABLE_ACTIVITY AS STUDIO_ACTIVITY_PROBE";
/// The most tables read of a reading.
pub const MAX_TABLES_READ: u32 = 1_000;

/// A table's own counts as read: its scans, the rows they read, and the
/// rows written to it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TableCount {
    /// Its schema.
    pub schema: String,
    /// Its name.
    pub table: String,
    /// SCANS.
    pub scans: u64,
    /// ROWS_READ.
    pub rows_read: u64,
    /// ROWS_INSERTED, ROWS_UPDATED and ROWS_DELETED, summed.
    pub rows_written: u64,
}

/// An index's counts as read: its searches and the entries they gave since
/// the database opened or it was made.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct IndexCount {
    /// Its table's schema.
    pub schema: String,
    /// Its table.
    pub table: String,
    /// Its name.
    pub index: String,
    /// SEARCHES.
    pub searches: u64,
    /// ENTRIES_READ.
    pub entries_read: u64,
}

/// A reading of the indexes: those read, and whether there were more.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Counted {
    /// The indexes read, at most `MAX_INDEXES_READ`.
    pub indexes: Vec<IndexCount>,
    /// Whether more indexes had been searched than those read.
    pub cut: bool,
    /// Each table's own counts, of a server that counts them.
    pub tables: Option<Vec<TableCount>>,
}

/// An index's searches and entries read in a reading's seconds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IndexHeat {
    /// Its table's schema.
    pub schema: String,
    /// Its table.
    pub table: String,
    /// Its name.
    pub index: String,
    /// The searches made of it.
    pub searches: u64,
    /// The entries they gave.
    pub entries_read: u64,
}

/// A table's searches and entries read through its indexes in a reading's
/// seconds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TableHeat {
    /// Its schema.
    pub schema: String,
    /// Its name.
    pub table: String,
    /// The searches made of its indexes.
    pub searches: u64,
    /// The entries they gave.
    pub entries_read: u64,
    /// Its indexes searched.
    pub indexes: u32,
    /// Its own scans, of a server that counts them.
    #[serde(default)]
    pub scans: u64,
    /// The rows its scans read.
    #[serde(default)]
    pub rows_read: u64,
    /// The rows inserted, updated and deleted.
    #[serde(default)]
    pub rows_written: u64,
}

/// A reading: the indexes and tables searched since the reading before,
/// the hottest first.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Heat {
    /// When it was read, in milliseconds since 1970, by Studio's clock.
    pub at: u64,
    /// The milliseconds since the reading before.
    pub interval_ms: u64,
    /// The indexes searched, at most `MAX_HOT`.
    pub indexes: Vec<IndexHeat>,
    /// The indexes searched past those kept.
    pub more_indexes: u32,
    /// The tables whose indexes were searched, at most `MAX_HOT`.
    pub tables: Vec<TableHeat>,
    /// The tables past those kept.
    pub more_tables: u32,
    /// Whether more indexes had been searched than were read.
    pub cut: bool,
    /// Whether the tables' own counts were read, of a server that counts
    /// them (RULES.md D86).
    #[serde(default)]
    pub tables_counted: bool,
}

/// An index's name: its schema, table and name.
type Key = (String, String, String);

/// The readings kept, the oldest first, and where the counts stood.
#[derive(Debug, Default)]
pub struct HeatKept {
    kept: VecDeque<(Heat, usize)>,
    bytes: usize,
    before: HashMap<Key, (u64, u64)>,
    before_cut: bool,
    before_tables: HashMap<(String, String), (u64, u64, u64)>,
    at: Option<u64>,
}

/// Whether the server has INDEX_STATISTICS for `monitor` to read.
///
/// # Errors
///
/// The server's failure, but of a view it has not.
pub fn available(manager: &ConnectionManager, monitor: ConnectionId) -> Result<bool> {
    Ok(rows(manager, monitor, INDEXES, (&[], 1))?.is_some())
}

/// Whether the server has TABLE_ACTIVITY for `monitor` to read.
///
/// # Errors
///
/// The server's failure, but of a view it has not.
pub fn tables_available(manager: &ConnectionManager, monitor: ConnectionId) -> Result<bool> {
    Ok(rows(manager, monitor, TABLES, (&[], 1))?.is_some())
}

/// Each table's own counts, read on `monitor`, at most `MAX_TABLES_READ`.
///
/// # Errors
///
/// The server's failure.
pub fn read_tables(manager: &ConnectionManager, monitor: ConnectionId) -> Result<Vec<TableCount>> {
    let found = rows(manager, monitor, TABLES, (&[], MAX_TABLES_READ))?.unwrap_or_default();
    Ok(found
        .into_iter()
        .map(|r| TableCount {
            schema: r.first().cloned().flatten().unwrap_or_default(),
            table: r.get(1).cloned().flatten().unwrap_or_default(),
            scans: count(&r, 2),
            rows_read: count(&r, 3),
            rows_written: count(&r, 4).saturating_add(count(&r, 5)).saturating_add(count(&r, 6)),
        })
        .collect())
}

/// The indexes searched, read on `monitor`, at most `MAX_INDEXES_READ`.
///
/// # Errors
///
/// The server's failure.
pub fn read(manager: &ConnectionManager, monitor: ConnectionId) -> Result<Counted> {
    let mut found = rows(manager, monitor, INDEXES, (&[], MAX_INDEXES_READ.saturating_add(1)))?.unwrap_or_default();
    let cap = usize::try_from(MAX_INDEXES_READ).unwrap_or(usize::MAX);
    let cut = found.len() > cap;
    found.truncate(cap);
    let indexes = found
        .into_iter()
        .map(|r| IndexCount {
            schema: r.first().cloned().flatten().unwrap_or_default(),
            table: r.get(1).cloned().flatten().unwrap_or_default(),
            index: r.get(2).cloned().flatten().unwrap_or_default(),
            searches: count(&r, 3),
            entries_read: count(&r, 4),
        })
        .collect();
    Ok(Counted { indexes, cut, tables: None })
}

/// A reading of what `sources` say `monitor` sees: the indexes searched,
/// if INDEX_STATISTICS is there, and each table's own counts, if
/// TABLE_ACTIVITY is.
///
/// # Errors
///
/// The server's failure.
pub fn counted(manager: &ConnectionManager, monitor: ConnectionId, sources: super::probes::Sources) -> Result<Counted> {
    let mut counted = if sources.indexes { read(manager, monitor)? } else { Counted::default() };
    if sources.tables {
        counted.tables = Some(read_tables(manager, monitor)?);
    }
    Ok(counted)
}

/// `found` sorted hottest first, by searches then entries read, then by
/// name, cut to `MAX_HOT`, and how many more there were.
fn hottest<T>(mut found: Vec<T>, heat: impl Fn(&T) -> (u64, u64, [&str; 3])) -> (Vec<T>, u32) {
    found.sort_by(|a, b| {
        let ((sa, ea, na), (sb, eb, nb)) = (heat(a), heat(b));
        (sb, eb).cmp(&(sa, ea)).then_with(|| na.cmp(&nb))
    });
    let more = u32::try_from(found.len().saturating_sub(MAX_HOT)).unwrap_or(u32::MAX);
    found.truncate(MAX_HOT);
    (found, more)
}

impl HeatKept {
    /// Whether a reading is due at `at`: the first, or `HEAT_MS` after the
    /// last.
    pub fn due(&self, at: u64) -> bool {
        self.at.is_none_or(|before| at.saturating_sub(before) >= HEAT_MS)
    }

    /// Keeps the reading `counted` at `at`, counted since the reading
    /// before; the first is where the counts begin, and keeps none. An
    /// index whose count went back, made again, counts from what it shows;
    /// one not read before counts whole, as it had no search, unless the
    /// reading before was cut, when it is not counted.
    pub fn record(&mut self, at: u64, counted: Counted) {
        let at = at.max(self.at.unwrap_or(0));
        let own = counted.tables.map(|tables| self.tables_since(tables));
        let mut now = HashMap::with_capacity(counted.indexes.len());
        let mut indexes = Vec::new();
        for c in counted.indexes {
            let key = (c.schema, c.table, c.index);
            let since = match self.before.get(&key) {
                Some(&(s, e)) if c.searches >= s => Some((c.searches.saturating_sub(s), c.entries_read.saturating_sub(e))),
                Some(_) => Some((c.searches, c.entries_read)),
                None => (!self.before_cut).then_some((c.searches, c.entries_read)),
            };
            if let Some((searches, entries_read)) = since.filter(|&(s, e)| s > 0 || e > 0) {
                let (schema, table, index) = key.clone();
                indexes.push(IndexHeat { schema, table, index, searches, entries_read });
            }
            now.insert(key, (c.searches, c.entries_read));
        }
        let first = self.at.is_none();
        let interval_ms = at.saturating_sub(self.at.unwrap_or(at));
        (self.before, self.before_cut, self.at) = (now, counted.cut, Some(at));
        if !first {
            self.keep(heat_of((at, interval_ms), indexes, own, counted.cut));
        }
    }

    /// Each table's own counts of `tables` since the reading before, kept
    /// as where they stand: one whose counts went back, made again, or not
    /// read before, counts from what it shows; those of no change left out.
    fn tables_since(&mut self, tables: Vec<TableCount>) -> Vec<TableCount> {
        let mut now = HashMap::with_capacity(tables.len());
        let mut since = Vec::new();
        for t in tables {
            let key = (t.schema.clone(), t.table.clone());
            let counts = (t.scans, t.rows_read, t.rows_written);
            let (scans, read, written) = match self.before_tables.get(&key) {
                Some(&(s, r, w)) if t.scans >= s && t.rows_read >= r && t.rows_written >= w => {
                    (t.scans.saturating_sub(s), t.rows_read.saturating_sub(r), t.rows_written.saturating_sub(w))
                }
                _ => counts,
            };
            if scans > 0 || read > 0 || written > 0 {
                since.push(TableCount { scans, rows_read: read, rows_written: written, ..t });
            }
            now.insert(key, counts);
        }
        self.before_tables = now;
        since
    }

    /// Keeps `heat`, letting go the readings older than an hour, and the
    /// oldest while past `MAX_HEAT_BYTES`.
    fn keep(&mut self, heat: Heat) {
        let names = |s: &str, t: &str, i: &str| ROW_BYTES.saturating_add(s.len()).saturating_add(t.len()).saturating_add(i.len());
        let bytes = heat
            .indexes
            .iter()
            .map(|i| names(&i.schema, &i.table, &i.index))
            .chain(heat.tables.iter().map(|t| names(&t.schema, &t.table, "")))
            .fold(ROW_BYTES, usize::saturating_add);
        let at = heat.at;
        self.bytes = self.bytes.saturating_add(bytes);
        self.kept.push_back((heat, bytes));
        while let Some((oldest, b)) = self.kept.front() {
            if at.saturating_sub(oldest.at) <= KEPT_MS && self.bytes <= MAX_HEAT_BYTES {
                break;
            }
            self.bytes = self.bytes.saturating_sub(*b);
            self.kept.pop_front();
        }
    }

    /// The reading at `at`, or the latest before it.
    pub fn at(&self, at: u64) -> Option<Heat> {
        let i = self.kept.partition_point(|(h, _)| h.at <= at);
        self.kept.get(i.checked_sub(1)?).map(|(h, _)| h.clone())
    }

    /// Every reading kept, the oldest first.
    pub fn all(&self) -> impl Iterator<Item = &Heat> {
        self.kept.iter().map(|(h, _)| h)
    }

    /// The readings `heats`, as read back from a file.
    pub fn of(heats: Vec<Heat>) -> HeatKept {
        let mut kept = HeatKept::default();
        for heat in heats {
            kept.at = Some(heat.at);
            kept.keep(heat);
        }
        kept
    }
}

/// The reading at `at` of `indexes` searched over `interval_ms`, their
/// tables summed with each table's `own` counts, if read, each the
/// hottest first: tables by the rows they read and wrote where their own
/// counts were read, else by their indexes' searches.
fn heat_of((at, interval_ms): (u64, u64), indexes: Vec<IndexHeat>, own: Option<Vec<TableCount>>, cut: bool) -> Heat {
    let mut tables: HashMap<(String, String), TableHeat> = HashMap::new();
    let blank = |schema: &str, table: &str| TableHeat { schema: schema.to_owned(), table: table.to_owned(), ..TableHeat::default() };
    for i in &indexes {
        let t = tables.entry((i.schema.clone(), i.table.clone())).or_insert_with(|| blank(&i.schema, &i.table));
        t.searches = t.searches.saturating_add(i.searches);
        t.entries_read = t.entries_read.saturating_add(i.entries_read);
        t.indexes = t.indexes.saturating_add(1);
    }
    let tables_counted = own.is_some();
    for o in own.into_iter().flatten() {
        let t = tables.entry((o.schema.clone(), o.table.clone())).or_insert_with(|| blank(&o.schema, &o.table));
        (t.scans, t.rows_read, t.rows_written) = (o.scans, o.rows_read, o.rows_written);
    }
    let rank = |t: &TableHeat| {
        let touched = t.rows_read.saturating_add(t.rows_written).saturating_add(t.entries_read);
        if tables_counted { (touched, t.scans.saturating_add(t.searches)) } else { (t.searches, t.entries_read) }
    };
    let (tables, more_tables) = hottest(tables.into_values().collect(), |t| {
        let (a, b) = rank(t);
        (a, b, [&t.schema, &t.table, ""])
    });
    let (indexes, more_indexes) = hottest(indexes, |i| (i.searches, i.entries_read, [&i.schema, &i.table, &i.index]));
    Heat { at, interval_ms, indexes, more_indexes, tables, more_tables, cut, tables_counted }
}

#[cfg(test)]
mod tests;
