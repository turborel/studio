/**
 * A watched query's runs compared (RULES.md D80): the rows of the first
 * page of the run before and of the run now, matched by the key of the
 * one table the query reads where it has one in the result, else each
 * row whole; what changed told cell by cell, and the rows added and gone,
 * as marks and as text.
 */
import type { Cell } from "../ipc/connections";

/** The seconds a query may be watched every: a fixed list, no setting (R-SAFE-6). */
export const WATCH_INTERVALS = [2, 5, 10, 30, 60] as const;

/** The seconds a query is watched every. */
export type WatchInterval = (typeof WATCH_INTERVALS)[number];

/** The seconds a watch is offered first. */
export const WATCH_FIRST: WatchInterval = 5;

/**
 * The most rows of each run compared: the first page, as the grid reads
 * it (RULES.md D25, D39), so no run's rows are read further to compare
 * them (R-SAFE-1).
 */
export const COMPARED_ROWS = 500;

/** A row changed: its place among the rows now, the columns whose values changed, and the row as it was. */
export interface ChangedRow {
  readonly row: number;
  readonly columns: readonly number[];
  readonly was: readonly Cell[];
}

/** What changed between two runs of a watched query. */
export interface Changes {
  /** How rows were matched: by the key's columns, or each row whole. */
  readonly matchedBy: "key" | "row";
  readonly changed: readonly ChangedRow[];
  /** The places, among the rows now, of the rows added. */
  readonly added: readonly number[];
  /** The rows gone, as they were. */
  readonly gone: readonly (readonly Cell[])[];
}

/** No change. */
export const NO_CHANGES: Changes = { matchedBy: "row", changed: [], added: [], gone: [] };

/** A row's cells as one key: a null told from any text. */
function wholeKey(row: readonly Cell[]): string {
  return JSON.stringify(row);
}

/** The key of `row` of the columns `key`. */
function keyOf(row: readonly Cell[], key: readonly number[]): string {
  return JSON.stringify(key.map((k) => row[k] ?? null));
}

/** `rows` by their keys of `key`; null if two share one, or one's key holds a null. */
function byKey(rows: readonly (readonly Cell[])[], key: readonly number[]): Map<string, number> | null {
  const found = new Map<string, number>();
  for (const [i, row] of rows.entries()) {
    const k = keyOf(row, key);
    if (found.has(k) || key.some((c) => (row[c] ?? null) === null)) {
      return null;
    }
    found.set(k, i);
  }
  return found;
}

/** The rows of `before` and `after` matched by their keys of `key`: null if the key does not find each row. */
function keyed(before: readonly (readonly Cell[])[], after: readonly (readonly Cell[])[], key: readonly number[]) {
  const was = byKey(before, key);
  const now = byKey(after, key);
  if (was === null || now === null) {
    return null;
  }
  const changed: ChangedRow[] = [];
  const added: number[] = [];
  for (const [i, row] of after.entries()) {
    const at = was.get(keyOf(row, key));
    const old = at === undefined ? undefined : before[at];
    if (old === undefined) {
      added.push(i);
      continue;
    }
    const columns = row.flatMap((cell, c) => (cell === (old[c] ?? null) ? [] : [c]));
    if (columns.length > 0) {
      changed.push({ row: i, columns, was: old });
    }
  }
  const gone = before.filter((row) => !now.has(keyOf(row, key)));
  return { matchedBy: "key" as const, changed, added, gone };
}

/** The rows of `before` and `after` matched whole, each as often as both have it: added and gone alone. */
function whole(before: readonly (readonly Cell[])[], after: readonly (readonly Cell[])[]): Changes {
  const remaining = new Map<string, number>();
  for (const row of before) {
    remaining.set(wholeKey(row), (remaining.get(wholeKey(row)) ?? 0) + 1);
  }
  const added: number[] = [];
  for (const [i, row] of after.entries()) {
    const n = remaining.get(wholeKey(row)) ?? 0;
    if (n > 0) {
      remaining.set(wholeKey(row), n - 1);
    } else {
      added.push(i);
    }
  }
  const gone: (readonly Cell[])[] = [];
  for (const row of before) {
    const n = remaining.get(wholeKey(row)) ?? 0;
    if (n > 0) {
      remaining.set(wholeKey(row), n - 1);
      gone.push(row);
    }
  }
  return { matchedBy: "row", changed: [], added, gone };
}

/**
 * What changed from `before` to `after`, the first `COMPARED_ROWS` of each: matched by the columns `key` where it is
 * given and finds each row of both once, else each row whole, a changed row then told as one gone and one added.
 */
export function watchChanges(
  before: readonly (readonly Cell[])[],
  after: readonly (readonly Cell[])[],
  key: readonly number[] | null,
): Changes {
  const was = before.slice(0, COMPARED_ROWS);
  const now = after.slice(0, COMPARED_ROWS);
  return (key === null || key.length === 0 ? null : keyed(was, now, key)) ?? whole(was, now);
}

/** `n` of `what`, its plural where `n` is not 1. */
function counted(n: number, what: string): string {
  return `${String(n)} ${what}${n === 1 ? "" : "s"}`;
}

/** What `changes` comes to, as text, of what it holds alone: "3 rows changed, 1 added, 2 gone", or "No change". */
export function changesText(changes: Changes): string {
  const parts = (
    [
      [changes.changed.length, "changed"],
      [changes.added.length, "added"],
      [changes.gone.length, "gone"],
    ] as const
  ).filter(([n]) => n > 0);
  if (parts.length === 0) {
    return "No change";
  }
  return parts.map(([n, what], i) => (i === 0 ? `${counted(n, "row")} ${what}` : `${String(n)} ${what}`)).join(", ");
}

/** How a changed, added or gone row is marked in the grid and the list of changes, not by colour alone (R-UI-2). */
export const WATCH_MARKS = { changed: "Δ", added: "+", gone: "−" } as const;
