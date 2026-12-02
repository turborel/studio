/**
 * A result watched (RULES.md D80): the toolbar's Watch Query, its
 * interval, Pause and Resume; and, below the toolbar, what the watch says
 * of itself, and the changes of its latest run listed as text, each
 * marked, so no change is told by colour alone (R-UI-2).
 */
import { useStore, useStudio } from "../state/store";
import { pauseWatch, startWatch, stopWatch, type Watch, watchEvery, type WatchKey, watchText } from "../state/watching";
import { type RunResult, worksheetOf } from "../state/worksheets";
import { Icon, LARGE } from "../icons/Icon";
import type { Cell } from "../ipc/connections";
import type { GridMarks } from "./Grid";
import { requeryable } from "./actions";
import { type Changes, changesText, WATCH_FIRST, WATCH_INTERVALS, WATCH_MARKS } from "./watch";

/** The most changes the list tells, so it stays short; its count says how many more. */
export const LISTED_CHANGES = 100;
/** The most characters of a value the list tells. */
const LISTED_VALUE = 60;

/** Worksheet `id`'s watch, if it watches run `run`. */
function useWatchOf(id: string, run: RunResult): Watch | null {
  const watch = useStudio((s) => worksheetOf(s, id)?.watch ?? null);
  return watch?.runId === run.id ? watch : null;
}

/** The toolbar's Watch Query or Stop Watching, the interval, and Pause or Resume. */
export function WatchTools({ id, run }: { readonly id: string; readonly run: RunResult }) {
  const store = useStore();
  const watch = useWatchOf(id, run);
  const every = useStudio((s) => worksheetOf(s, id)?.watchEvery ?? WATCH_FIRST);
  const running = useStudio((s) => worksheetOf(s, id)?.running ?? false);
  const name = watch === null ? "Watch Query" : "Stop Watching";
  return (
    <span className="tool-group" role="group" aria-label="Watch">
      <button
        type="button"
        className="tool"
        title={name}
        aria-label={name}
        aria-pressed={watch !== null}
        disabled={watch === null && (running || !requeryable(run))}
        onClick={() => {
          if (watch === null) {
            void startWatch(store, id, run.id);
          } else {
            stopWatch(store, id, "Stopped watching.");
          }
        }}
      >
        <Icon name="watch" size={LARGE} />
      </button>
      <select
        aria-label="Watch every"
        title="Watch every"
        value={every}
        onChange={(e) => {
          const chosen = WATCH_INTERVALS.find((n) => String(n) === e.target.value);
          if (chosen !== undefined) {
            watchEvery(store, id, chosen);
          }
        }}
      >
        {WATCH_INTERVALS.map((n) => (
          <option key={n} value={n}>{`${String(n)} s`}</option>
        ))}
      </select>
      {watch !== null && <PauseTool id={id} paused={watch.paused} />}
    </span>
  );
}

/** Pause Watching, or Resume Watching while paused. */
function PauseTool({ id, paused }: { readonly id: string; readonly paused: boolean }) {
  const store = useStore();
  const name = paused ? "Resume Watching" : "Pause Watching";
  return (
    <button
      type="button"
      className="tool"
      title={name}
      aria-label={name}
      aria-pressed={paused}
      onClick={() => {
        pauseWatch(store, id, !paused);
      }}
    >
      <Icon name={paused ? "resumeWatch" : "pauseWatch"} size={LARGE} />
    </button>
  );
}

/** The marks the grid draws of `changes`. */
export function gridMarks(changes: Changes | null): GridMarks | null {
  if (changes === null) {
    return null;
  }
  return {
    cells: new Set(changes.changed.flatMap((c) => c.columns.map((col) => `${String(c.row)}:${String(col)}`))),
    rows: new Set(changes.added),
  };
}

/** `cell` as the list tells it: NULL, or its text, cut to `LISTED_VALUE` characters. */
function told(cell: Cell | undefined): string {
  const text = cell ?? "NULL";
  return text.length > LISTED_VALUE ? `${text.slice(0, LISTED_VALUE)}…` : text;
}

/** Row `row` as the list names it: by its key's values, or its place, from 1. */
function rowName(row: readonly Cell[], place: number | null, key: WatchKey | null): string {
  if (key === null) {
    return place === null ? `(${row.map(told).join(", ")})` : `row ${String(place + 1)}`;
  }
  return key.columns.map((c, i) => `${key.names[i] ?? ""} ${told(row[c])}`).join(", ");
}

/** The lines that tell `changes` of `run`'s rows, each marked as the grid marks it. */
export function changeLines(run: RunResult, changes: Changes, key: WatchKey | null): string[] {
  const named = changes.matchedBy === "key" ? key : null;
  const name = (i: number | null) => (i === null ? "" : (run.columns[i]?.name ?? `(${String(i + 1)})`));
  const changed = changes.changed.map((c) => {
    const row = run.rows[c.row] ?? [];
    const cells = c.columns.map((col) => `${name(col)} ${told(c.was[col])} → ${told(row[col])}`);
    return `${WATCH_MARKS.changed} ${rowName(row, c.row, named)}: ${cells.join("; ")}`;
  });
  const added = changes.added.map((i) => `${WATCH_MARKS.added} ${rowName(run.rows[i] ?? [], i, named)} added`);
  const gone = changes.gone.map((row) => `${WATCH_MARKS.gone} ${rowName(row, null, named)} gone`);
  return [...changed, ...added, ...gone];
}

/** What the watch of `run` says of itself, and the changes of its latest run, listed. */
export function WatchBar({ id, run }: { readonly id: string; readonly run: RunResult }) {
  const watch = useWatchOf(id, run);
  const every = useStudio((s) => worksheetOf(s, id)?.watchEvery ?? WATCH_FIRST);
  if (watch === null) {
    return null;
  }
  const lines = watch.changes === null ? [] : changeLines(run, watch.changes, watch.key);
  return (
    <div className="watch-bar">
      <p className="hint" role="status" aria-live="polite">
        {watchText(watch, every)}
      </p>
      {lines.length > 0 && watch.changes !== null && (
        <details>
          <summary>{changesText(watch.changes)}</summary>
          <ul aria-label="Changes">
            {lines.slice(0, LISTED_CHANGES).map((line, i) => (
              <li key={i}>{line}</li>
            ))}
          </ul>
          {lines.length > LISTED_CHANGES && (
            <p className="hint">{`and ${String(lines.length - LISTED_CHANGES)} more`}</p>
          )}
        </details>
      )}
    </div>
  );
}
