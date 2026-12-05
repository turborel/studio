//! The hot indexes' readings, without a server.

use super::{Counted, HEAT_MS, HeatKept, IndexCount, MAX_HOT};
use crate::activity::recorder::KEPT_MS;

/// An index of ANN's table `table`, named `index`, of `searches` and
/// `entries` so far.
fn index(table: &str, index: &str, searches: u64, entries: u64) -> IndexCount {
    IndexCount { schema: "ANN".into(), table: table.into(), index: index.into(), searches, entries_read: entries }
}

/// A reading of `indexes`, not cut.
fn counted(indexes: Vec<IndexCount>) -> Counted {
    Counted { indexes, cut: false, tables: None }
}

/// [DESIGN] D78 [DOC operator/11-monitoring.md Table and index statistics]:
/// the first reading is where the counts begin and keeps none; the next
/// counts each index's searches and entries read since, the hottest first,
/// an index not searched left out; a table's are its indexes' summed.
#[test]
fn a_reading_counts_since_the_one_before() {
    let mut heat = HeatKept::default();
    assert!(heat.due(0));
    heat.record(1_000, counted(vec![index("T", "T_K", 10, 100), index("T", "T_V", 5, 5), index("U", "U_K", 7, 7)]));
    assert_eq!(heat.at(1_000), None, "the first is the baseline");
    assert!(!heat.due(1_000 + HEAT_MS - 1));
    assert!(heat.due(1_000 + HEAT_MS));
    let next = vec![index("T", "T_K", 14, 140), index("T", "T_V", 8, 8), index("U", "U_K", 7, 7), index("U", "U_V", 20, 20)];
    heat.record(6_000, counted(next));
    let read = heat.at(9_000).unwrap();
    assert_eq!((read.at, read.interval_ms, read.cut), (6_000, 5_000, false));
    let names: Vec<_> = read.indexes.iter().map(|i| (i.index.as_str(), i.searches, i.entries_read)).collect();
    assert_eq!(names, [("U_V", 20, 20), ("T_K", 4, 40), ("T_V", 3, 3)], "U_K was not searched; U_V's first searches count whole");
    let tables: Vec<_> = read.tables.iter().map(|t| (t.table.as_str(), t.searches, t.entries_read, t.indexes)).collect();
    assert_eq!(tables, [("U", 20, 20, 1), ("T", 7, 43, 2)]);
    assert_eq!((read.more_indexes, read.more_tables), (0, 0));
}

/// [DESIGN] D78: an index made again, its count gone back, counts from what
/// it shows; after a reading cut at its most rows, an index not read
/// before is not counted, as where it stood is not known.
#[test]
fn a_count_that_goes_back_or_was_not_read_is_judged() {
    let mut heat = HeatKept::default();
    heat.record(0, Counted { indexes: vec![index("T", "T_K", 50, 50)], cut: true, tables: None });
    heat.record(HEAT_MS, counted(vec![index("T", "T_K", 3, 6), index("T", "T_V", 900, 900)]));
    let read = heat.at(HEAT_MS).unwrap();
    assert_eq!(read.indexes.iter().map(|i| (i.index.as_str(), i.searches)).collect::<Vec<_>>(), [("T_K", 3)]);
    heat.record(2 * HEAT_MS, counted(vec![index("T", "T_K", 3, 6), index("T", "T_V", 901, 901)]));
    assert_eq!(heat.at(2 * HEAT_MS).unwrap().indexes[0].searches, 1);
}

/// [DESIGN] D78 [RULE] R-SAFE-3: a reading keeps the `MAX_HOT` hottest
/// indexes and tables and says how many more were searched; ties go by
/// name.
#[test]
fn a_reading_keeps_the_hottest() {
    let mut heat = HeatKept::default();
    let all = |n: u64| (0..60).map(|i| index(&format!("T{i:02}"), &format!("I{i:02}"), n * i, 0)).collect();
    heat.record(0, counted(all(0)));
    heat.record(HEAT_MS, counted(all(1)));
    let read = heat.at(HEAT_MS).unwrap();
    assert_eq!((read.indexes.len(), read.more_indexes, read.tables.len(), read.more_tables), (MAX_HOT, 9, MAX_HOT, 9));
    assert_eq!(read.indexes[0].index, "I59");
    let mut tied = HeatKept::default();
    tied.record(0, counted(vec![]));
    tied.record(HEAT_MS, counted(vec![index("B", "B_K", 1, 1), index("A", "A_K", 1, 1)]));
    assert_eq!(tied.at(HEAT_MS).unwrap().indexes[0].index, "A_K");
}

/// [DESIGN] D78: readings are kept an hour, as the recording's seconds;
/// a second asks for the latest reading at or before it.
#[test]
fn readings_are_kept_an_hour() {
    let mut heat = HeatKept::default();
    heat.record(0, counted(vec![index("T", "T_K", 1, 1)]));
    heat.record(HEAT_MS, counted(vec![index("T", "T_K", 2, 2)]));
    heat.record(KEPT_MS + 2 * HEAT_MS, counted(vec![index("T", "T_K", 3, 3)]));
    assert_eq!(heat.all().map(|h| h.at).collect::<Vec<_>>(), [KEPT_MS + 2 * HEAT_MS]);
    assert_eq!(heat.at(HEAT_MS), None);
    let again = HeatKept::of(heat.all().cloned().collect());
    assert_eq!(again.at(u64::MAX).map(|h| h.indexes[0].searches), Some(1));
}

/// [DESIGN] D76 [DESIGN] D78: the heat's query names its view as every
/// probe does, so its own statement is left out of the statements counted.
#[test]
fn the_heats_query_is_named_as_a_probe() {
    assert!(super::INDEXES.contains(crate::activity::probes::PROBE_NAME));
}

/// ANN's table `table`'s own counts so far.
fn table(table: &str, scans: u64, read: u64, written: u64) -> super::TableCount {
    super::TableCount { schema: "ANN".into(), table: table.into(), scans, rows_read: read, rows_written: written }
}

/// [DESIGN] D86 [DOC operator/11-monitoring.md Table activity]: each
/// table's own scans, rows read and rows written are counted since the
/// reading before, beside its indexes' searches, a table read by no index
/// among them; tables rank by the rows they touched; a count that went
/// back counts whole, and a table of no change is left out.
#[test]
fn a_tables_own_counts_are_read_since() {
    let mut heat = HeatKept::default();
    let reading = |indexes, tables| Counted { indexes, cut: false, tables: Some(tables) };
    heat.record(0, reading(vec![index("T", "T_K", 10, 10)], vec![table("T", 1, 10, 0), table("U", 2, 100, 5), table("V", 0, 0, 0)]));
    heat.record(HEAT_MS, reading(vec![index("T", "T_K", 12, 30)], vec![table("T", 1, 10, 0), table("U", 5, 400, 9), table("V", 1, 2, 0)]));
    let read = heat.at(HEAT_MS).unwrap();
    assert!(read.tables_counted);
    let tables: Vec<_> = read.tables.iter().map(|t| (t.table.as_str(), t.scans, t.rows_read, t.rows_written, t.searches)).collect();
    assert_eq!(tables, [("U", 3, 300, 4, 0), ("T", 0, 0, 0, 2), ("V", 1, 2, 0, 0)]);
    heat.record(2 * HEAT_MS, reading(Vec::new(), vec![table("U", 1, 7, 0)]));
    let gone_back = heat.at(2 * HEAT_MS).unwrap();
    assert_eq!(gone_back.tables.iter().map(|t| (t.table.as_str(), t.rows_read)).collect::<Vec<_>>(), [("U", 7)]);
    let mut old = HeatKept::default();
    old.record(0, counted(vec![index("T", "T_K", 1, 1)]));
    old.record(HEAT_MS, counted(vec![index("T", "T_K", 2, 2)]));
    assert!(!old.at(HEAT_MS).unwrap().tables_counted, "a server of no TABLE_ACTIVITY");
}
