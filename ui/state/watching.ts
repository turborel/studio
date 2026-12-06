/**
 * A query watched (RULES.md D80): a worksheet's result run again every
 * few seconds, a fixed choice, as it is sorted and filtered, through the
 * connection's guards by the backend's `run_watched`, which refuses all
 * but one query that reads and never confirms; its first page compared
 * with the one before. A run never overlaps the one before, and none runs
 * while the window is hidden. The watch stops as its worksheet closes,
 * runs something else, or its connection closes or is lost.
 */
import { catalogTable } from "../ipc/catalog";
import { closeResult, type Ran, runWatched } from "../ipc/connections";
import { queryOf, requeryable } from "../results/actions";
import { readTable } from "../results/editing";
import { editTarget } from "../results/edits";
import { wrapped } from "../results/requery";
import { type Changes, changesText, COMPARED_ROWS, watchChanges, type WatchInterval } from "../results/watch";
import { session } from "./actions";
import { windowShown } from "./shown";
import { tableKey } from "../explorer/catalogState";
import { failure, failureText, lobKeys, message, sessionAgain } from "./running";
import type { Store } from "./store";
import { changeWorksheet, type RunResult, tell, worksheetOf } from "./worksheets";

/** The key rows are matched by: its columns' names, and their places in the result. */
export interface WatchKey {
  readonly names: readonly string[];
  readonly columns: readonly number[];
}

/** A worksheet's watch of one of its results. */
export interface Watch {
  /** The run whose result is watched. */
  readonly runId: number;
  readonly paused: boolean;
  /** The key of the one table the query reads, if the result holds it; null to match rows whole. */
  readonly key: WatchKey | null;
  /** What the latest run changed; null before the first. */
  readonly changes: Changes | null;
  /** When the latest run ended. */
  readonly at: number | null;
  /** Whether a run is under way, so no other begins. */
  readonly busy: boolean;
  /** Whether the latest run had more rows than are compared. */
  readonly larger: boolean;
}

/** The milliseconds of a second. */
const SECOND = 1000;

/** Changes worksheet `id`'s watch, if it has one. */
function changeWatch(store: Store, id: string, change: (w: Watch) => Watch): void {
  changeWorksheet(store, id, (x) => (x.watch === null ? x : { ...x, watch: change(x.watch) }));
}

/** Stops worksheet `id`'s watch, telling `why` if it is given. */
export function stopWatch(store: Store, id: string, why: string | null): void {
  if (worksheetOf(store.current(), id)?.watch == null) {
    return;
  }
  changeWorksheet(store, id, (x) => ({ ...x, watch: null }));
  if (why !== null) {
    tell(store, id, message("notice", why));
  }
}

/** Pauses worksheet `id`'s watch, or lets it run again. */
export function pauseWatch(store: Store, id: string, paused: boolean): void {
  changeWatch(store, id, (w) => ({ ...w, paused }));
}

/** Watches worksheet `id`'s results every `every` seconds from now on. */
export function watchEvery(store: Store, id: string, every: WatchInterval): void {
  changeWorksheet(store, id, (x) => ({ ...x, watchEvery: every }));
}

/**
 * The key of the one base table `run`'s query reads, where the result holds each of its columns: of the catalog the
 * explorer has read, else read once of the catalog; null if there is none, or it cannot be read.
 */
async function keyOfRun(store: Store, run: RunResult): Promise<WatchKey | null> {
  const now = store.current();
  const schema = now.open.find((c) => c.id === run.connection)?.session.schema ?? null;
  const table = readTable(queryOf(run).sql, schema);
  if (table === null) {
    return null;
  }
  const cached = now.catalogs[run.connection]?.tables[tableKey(table.schema, table.name)];
  const detail = cached ?? (await catalogTable(run.connection, table.schema, table.name).catch(() => null));
  const target = detail === null ? null : editTarget(detail, run.columns);
  if (target === null) {
    return null;
  }
  return { names: target.key.map((k) => run.columns[k]?.name ?? String(k + 1)), columns: target.key };
}

/** How a watch matches rows, as the worksheet tells it. */
export function matchedText(key: WatchKey | null): string {
  return key === null ? "rows matched whole" : `rows matched by the key ${key.names.join(", ")}`;
}

/** Begins watching run `runId`'s result of worksheet `id`, and runs it at once; told why not if it cannot be. */
export async function startWatch(store: Store, id: string, runId: number): Promise<void> {
  const w = worksheetOf(store.current(), id);
  const run = w?.runs.find((r) => r.id === runId);
  if (w === undefined || run === undefined) {
    return;
  }
  if (!requeryable(run)) {
    tell(store, id, message("error", "Not watched: only a query's result is watched."));
    return;
  }
  const key = await keyOfRun(store, run);
  const watch: Watch = { runId, paused: false, key, changes: null, at: null, busy: false, larger: false };
  changeWorksheet(store, id, (x) => ({ ...x, watch }));
  tell(store, id, message("notice", `Watching every ${String(w.watchEvery)} seconds, ${matchedText(key)}.`));
  await watchOnce(store, id);
}

/** Why worksheet `id`'s watch cannot run now: its run gone, its connection closed or lost; null if it can. */
function watchEnded(store: Store, run: RunResult | undefined): string | null {
  if (run?.outcome?.kind !== "rows") {
    return "Stopped watching: its result was closed.";
  }
  const connection = store.current().open.find((c) => c.id === run.connection);
  if (connection === undefined) {
    return "Stopped watching: its connection was closed.";
  }
  return connection.session.lost ? "Stopped watching: its connection was lost." : null;
}

/** Keeps what the watched run `run` gave, `ran` in `millis`, as its result, and what changed since the run before. */
async function kept(
  store: Store,
  id: string,
  run: RunResult,
  { ran, millis }: { ran: Ran; millis: number },
): Promise<void> {
  if (ran.outcome.kind !== "rows" || run.outcome?.kind !== "rows") {
    return;
  }
  const page = ran.outcome.page;
  const key = worksheetOf(store.current(), id)?.watch?.key ?? null;
  const changes = watchChanges(run.rows, page.rows, key?.columns ?? null);
  session(store, run.connection, ran.session);
  changeWorksheet(store, id, (x) => ({
    ...x,
    runs: x.runs.map((r) =>
      r.id === run.id
        ? {
            ...r,
            outcome: ran.outcome,
            rows: page.rows,
            complete: page.complete,
            ended: page.ended,
            lobs: lobKeys(page),
            millis,
          }
        : r,
    ),
  }));
  changeWatch(store, id, (w) => ({
    ...w,
    changes,
    at: Date.now(),
    larger: !page.complete || page.rows.length > COMPARED_ROWS || run.rows.length > COMPARED_ROWS,
  }));
  await closeResult(run.connection, run.outcome.result).catch(() => null);
  await sessionAgain(store, run.connection);
}

/** Runs `run`'s query again, as it is sorted and filtered, through the backend's watch: null if the guards asked. */
async function runOnce(run: RunResult): Promise<Ran | null> {
  const answer = await runWatched(run.connection, wrapped(queryOf(run), run.columns), run.values);
  return answer.kind === "ran" ? answer.answer : null;
}

/**
 * The run worksheet `id`'s watch runs again now: null if it is paused, a run of it or of the worksheet is under way,
 * or its rows are being edited; null, the watch stopped and told why, if its result or connection is gone.
 */
function dueRun(store: Store, id: string): RunResult | null {
  const w = worksheetOf(store.current(), id);
  const watch = w?.watch ?? null;
  if (w === undefined || watch === null || watch.paused || watch.busy || w.running) {
    return null;
  }
  const run = w.runs.find((r) => r.id === watch.runId);
  const ended = watchEnded(store, run);
  if (ended !== null || run === undefined) {
    stopWatch(store, id, ended);
    return null;
  }
  return run.editing === null ? run : null;
}

/**
 * Runs worksheet `id`'s watched query once, unless it is paused, a run of it or of the worksheet is under way, or its
 * rows are being edited; its result replaced by the new one's first page, and what changed kept. A failure, or the
 * guards asking, stops the watch, told why.
 */
export async function watchOnce(store: Store, id: string): Promise<void> {
  const run = dueRun(store, id);
  if (run === null) {
    return;
  }
  changeWatch(store, id, (x) => ({ ...x, busy: true }));
  const clock = performance.now();
  try {
    const ran = await runOnce(run);
    const still = worksheetOf(store.current(), id)?.watch;
    if (ran?.outcome.kind === "rows" && still?.runId !== run.id) {
      await closeResult(run.connection, ran.outcome.result).catch(() => null);
      return;
    }
    if (ran === null) {
      stopWatch(store, id, "Stopped watching: the guards ask before it runs; run it yourself.");
      return;
    }
    await kept(store, id, run, { ran, millis: performance.now() - clock });
  } catch (thrown: unknown) {
    stopWatch(store, id, `Stopped watching: ${failureText(failure(thrown))}`);
    changeWorksheet(store, id, (x) => ({ ...x, pane: "messages" }));
  } finally {
    changeWatch(store, id, (x) => ({ ...x, busy: false }));
  }
}

/** What a worksheet's watch says of itself, in a line: how often, how rows are matched, and what changed last. */
export function watchText(watch: Watch, every: WatchInterval): string {
  const state = watch.paused ? "Paused" : `Watching every ${String(every)} seconds`;
  const last =
    watch.changes === null || watch.at === null
      ? ""
      : `; at ${new Date(watch.at).toLocaleTimeString()}: ${changesText(watch.changes)}`;
  const bound = watch.larger ? `; the first ${String(COMPARED_ROWS)} rows compared, the result having more` : "";
  return `${state}, ${matchedText(watch.changes?.matchedBy === "row" ? null : watch.key)}${last}${bound}`;
}

/** A watch's timer: how often it fires, and its handle. */
interface Timer {
  readonly every: number;
  readonly handle: ReturnType<typeof setInterval>;
}

/** Stops each watch whose connection was closed or lost, telling why. */
function endLost(store: Store): void {
  for (const w of store.current().worksheets) {
    if (w.watch !== null && !w.watch.busy) {
      const ended = watchEnded(
        store,
        w.runs.find((r) => r.id === w.watch?.runId),
      );
      if (ended !== null) {
        stopWatch(store, w.id, ended);
      }
    }
  }
}

/** Calls `shown` as the window is shown again: its page made visible, or the backend telling it restored (RULES.md D81). What stops it. */
function whenShownAgain(store: Store, shown: () => void): () => void {
  let was = store.current().windowShown;
  const stop = store.subscribe(() => {
    const now = store.current().windowShown;
    if (now && !was) {
      shown();
    }
    was = now;
  });
  document.addEventListener("visibilitychange", shown);
  return () => {
    stop();
    document.removeEventListener("visibilitychange", shown);
  };
}

/**
 * Runs the window's watched queries, each on a timer of its worksheet's interval, as the window's store says: none
 * while the window is minimised or hidden (RULES.md D81), those skipped then run once it is shown again. What stops
 * it all.
 */
export function watchQueries(store: Store): () => void {
  const timers = new Map<string, Timer>();
  const skipped = new Set<string>();
  const tick = (id: string) => {
    if (!windowShown(store)) {
      skipped.add(id);
      return;
    }
    void watchOnce(store, id);
  };
  const reconcile = () => {
    endLost(store);
    const wanted = new Map(
      store.current().worksheets.flatMap((w) => (w.watch === null || w.watch.paused ? [] : [[w.id, w.watchEvery]])),
    );
    for (const [id, timer] of timers) {
      if (wanted.get(id) !== timer.every) {
        clearInterval(timer.handle);
        timers.delete(id);
        skipped.delete(id);
      }
    }
    for (const [id, every] of wanted) {
      if (!timers.has(id)) {
        timers.set(id, { every, handle: setInterval(tick, every * SECOND, id) });
      }
    }
  };
  const shown = () => {
    if (!windowShown(store)) {
      return;
    }
    for (const id of skipped) {
      void watchOnce(store, id);
    }
    skipped.clear();
  };
  const stop = store.subscribe(reconcile);
  reconcile();
  const unshown = whenShownAgain(store, shown);
  return () => {
    stop();
    unshown();
    for (const timer of timers.values()) {
      clearInterval(timer.handle);
    }
    timers.clear();
  };
}

/** The active worksheet, and the run of the result it shows: the one chosen, else its latest of rows. */
function shownRun(store: Store): { id: string; run: RunResult | undefined } | null {
  const w = worksheetOf(store.current(), store.current().activeWorksheet);
  if (w === undefined) {
    return null;
  }
  const results = w.runs.filter((r) => r.outcome?.kind === "rows" && r.plan === null);
  return { id: w.id, run: results.find((r) => r.id === w.shown) ?? results.at(-1) };
}

/** Watches the result the active worksheet shows, as the command Watch Query does. */
export async function watchShown(store: Store): Promise<void> {
  const shown = shownRun(store);
  if (shown === null) {
    return;
  }
  if (shown.run === undefined) {
    tell(store, shown.id, message("error", "Not watched: run a query first."));
    return;
  }
  await startWatch(store, shown.id, shown.run.id);
}

/** Stops the active worksheet's watch, as the command Stop Watching does. */
export function stopShown(store: Store): void {
  const id = store.current().activeWorksheet;
  if (id !== null) {
    stopWatch(store, id, "Stopped watching.");
  }
}

/** Pauses the active worksheet's watch, or lets it run again, as the command Pause or Resume Watching does. */
export function pauseShown(store: Store): void {
  const w = worksheetOf(store.current(), store.current().activeWorksheet);
  if (w?.watch != null) {
    pauseWatch(store, w.id, !w.watch.paused);
  }
}

/** Whether the active worksheet watches a result. */
export function watchingShown(store: Store): boolean {
  return worksheetOf(store.current(), store.current().activeWorksheet)?.watch != null;
}
