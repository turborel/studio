/**
 * The hot tables and indexes, as the heatmap shows them (RULES.md D78):
 * each index's searches and entries read per second of a reading, or each
 * table's through its indexes, the hottest first, each given a step of a
 * one-hue ramp as a second encoding beside its numbers, which are said as
 * text.
 */
import type { Heat } from "../ipc/activity";
import { perSecond } from "./state";
import { written } from "./Timeline";

/** The steps of the heatmap's ramp, from the coolest to the hottest. */
export const HEAT_STEPS = 5;
/** How often the backend reads the indexes while recording: each 5 seconds, as its `heat::HEAT_MS`. */
export const HEAT_SECONDS = 5;
/** The most indexes the backend reads of a reading, as its `heat::MAX_INDEXES_READ`. */
export const MAX_INDEXES_READ = 1000;

/** What the heatmap shows: indexes, or tables through their indexes. */
export type HeatBy = "indexes" | "tables";

/** A cell of the heatmap: what it is, its numbers as text, and its step. */
export interface HeatCell {
  readonly key: string;
  /** The index's name, or the table's schema and name. */
  readonly name: string;
  /** The index's table, or how many of the table's indexes were searched. */
  readonly of: string;
  readonly searchesPerSecond: number;
  readonly entriesPerSecond: number;
  /** The searches per second, written. */
  readonly searches: string;
  /** The entries read per second, written. */
  readonly entries: string;
  /** Its step of the ramp, 1 the coolest to `HEAT_STEPS` the hottest. */
  readonly step: number;
  /** A table's own scans, rows read and rows written per second, written, of a server that counts them; else null. */
  readonly own: string | null;
}

/** The step of `value` of a heatmap whose hottest is `max`: 1 to `HEAT_STEPS`. */
export function step(value: number, max: number): number {
  if (max <= 0) {
    return 1;
  }
  return Math.min(HEAT_STEPS, Math.max(1, Math.ceil((value / max) * HEAT_STEPS)));
}

/**
 * The cells of `heat` by `by`, the hottest first: by searches, then entries read, then name; tables whose own counts
 * were read by the rows they touched, read and written and read through their indexes, then searches (RULES.md D86).
 */
export function cells(heat: Heat, by: HeatBy): readonly HeatCell[] {
  const rate = (n: number) => perSecond(n, heat.intervalMs) ?? 0;
  const counted = by === "tables" && heat.tablesCounted;
  const found =
    by === "indexes"
      ? heat.indexes.map((i) => ({
          key: `${i.schema}.${i.table}.${i.index}`,
          name: i.index,
          of: `on ${i.schema}.${i.table}`,
          searchesPerSecond: rate(i.searches),
          entriesPerSecond: rate(i.entriesRead),
          touchedPerSecond: 0,
          own: null as string | null,
        }))
      : heat.tables.map((t) => ({
          key: `${t.schema}.${t.table}`,
          name: `${t.schema}.${t.table}`,
          of: t.indexes === 1 ? "1 index searched" : `${String(t.indexes)} indexes searched`,
          searchesPerSecond: rate(t.searches),
          entriesPerSecond: rate(t.entriesRead),
          touchedPerSecond: rate(t.rowsRead + t.rowsWritten + t.entriesRead),
          own: counted
            ? `${written(rate(t.scans))} scans/s, ${written(rate(t.rowsRead))} rows read/s, ${written(rate(t.rowsWritten))} rows written/s`
            : null,
        }));
  const hot = (c: { searchesPerSecond: number; touchedPerSecond: number }) =>
    counted ? c.touchedPerSecond : c.searchesPerSecond;
  const sorted = [...found].sort(
    (a, b) =>
      hot(b) - hot(a) ||
      b.searchesPerSecond - a.searchesPerSecond ||
      b.entriesPerSecond - a.entriesPerSecond ||
      a.key.localeCompare(b.key),
  );
  const max = sorted[0] === undefined ? 0 : hot(sorted[0]);
  return sorted.map((c) => ({
    key: c.key,
    name: c.name,
    of: c.of,
    searchesPerSecond: c.searchesPerSecond,
    entriesPerSecond: c.entriesPerSecond,
    searches: written(c.searchesPerSecond),
    entries: written(c.entriesPerSecond),
    step: step(hot(c), max),
    own: c.own,
  }));
}

/** How many more `by` were searched than the heatmap shows, said; empty of none. */
export function more(heat: Heat, by: HeatBy): string {
  const n = by === "indexes" ? heat.moreIndexes : heat.moreTables;
  return n === 0 ? "" : `and ${String(n)} more`;
}
