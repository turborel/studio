import { act } from "@testing-library/react";
import { vi } from "vitest";
import type { Ran, StudioError } from "../ipc/connections";
import { SESSION } from "../test/backend";
import { catalogBackend, must, opened, refused, settle } from "../test/catalog";
import { closeRun } from "../results/actions";
import { told } from "./actions";
import { loadTable } from "./catalog";
import { runStatements } from "./running";
import type { Store } from "./store";
import {
  pauseShown,
  pauseWatch,
  startWatch,
  stopShown,
  stopWatch,
  watchEvery,
  watchingShown,
  watchOnce,
  watchQueries,
  watchShown,
  watchText,
} from "./watching";
import { closeWorksheet, openWorksheet, worksheetOf } from "./worksheets";

/** The query watched. */
const QUERY = "SELECT ID, NAME FROM STAFF";

/** What a query of ID and NAME gave: `rows`, as result `result`. */
function staffRan(rows: (string | null)[][], result = 3): { kind: "ran"; answer: Ran } {
  return {
    kind: "ran",
    answer: {
      outcome: {
        kind: "rows",
        result,
        columns: [
          { name: "ID", typeWritten: "INTEGER", typeName: "INTEGER", notNull: true },
          { name: "NAME", typeWritten: "VARCHAR(20)", typeName: "VARCHAR", notNull: false },
        ],
        page: { from: 0, rows, rowsRead: rows.length, complete: true, ended: false, lobs: [] },
      },
      warnings: [],
      serverTime: null,
      session: SESSION,
    },
  };
}

/** Studio's refusal of a watched statement that is no query, as the backend gives it. */
const NOT_A_QUERY: StudioError = {
  sqlcode: -910,
  sqlstate: "TB910",
  message: "[DESIGN] D80 only a query that reads is watched: a SELECT, VALUES, TABLE or WITH, which changes nothing",
  rule: null,
  position: null,
  active: false,
  diagnostics: null,
};

/** A store whose worksheet ran `sql`, its rows those of Ada and Bob, the watch answered by `watched`. */
async function ran(
  watched: (args: Record<string, unknown>) => unknown,
  sql = QUERY,
  extra: Record<string, (args: Record<string, unknown>) => unknown> = {},
) {
  const asked = catalogBackend({
    run_statement: () =>
      staffRan([
        ["1", "Ada"],
        ["2", "Bob"],
      ]),
    run_watched: watched,
    ...extra,
  });
  const store = await opened();
  const id = openWorksheet(store, sql);
  await runStatements(store, id, [{ sql, from: 0, to: sql.length }]);
  const runId = must(worksheetOf(store.current(), id)?.runs[0]).id;
  return { asked, store, id, runId };
}

/** The texts of worksheet `id`'s messages. */
function said(store: Store, id: string): string[] {
  return worksheetOf(store.current(), id)?.messages.map((m) => m.text) ?? [];
}

describe("a watched query", () => {
  it("runs again through the backend's watch, its rows matched by the table's key and what changed kept [DESIGN] D80 [STUDIO Watching a query]", async () => {
    let next = 7;
    const { asked, store, id, runId } = await ran(() => {
      next += 1;
      return staffRan(
        [
          ["1", "Ada Lovelace"],
          ["3", "Cy"],
        ],
        next,
      );
    });
    await startWatch(store, id, runId);
    const w = must(worksheetOf(store.current(), id));
    expect(w.watch?.key).toEqual({ names: ["ID"], columns: [0] });
    expect(w.watch?.changes).toEqual({
      matchedBy: "key",
      changed: [{ row: 0, columns: [1], was: ["1", "Ada"] }],
      added: [1],
      gone: [["2", "Bob"]],
    });
    expect(w.runs[0]?.rows).toEqual([
      ["1", "Ada Lovelace"],
      ["3", "Cy"],
    ]);
    expect(said(store, id)).toContain("Watching every 5 seconds, rows matched by the key ID.");
    expect(asked.filter((a) => a.command === "run_watched").map((a) => a.args)).toEqual([
      { connection: 1, sql: QUERY, values: [] },
    ]);
    expect(asked.filter((a) => a.command === "close_result").map((a) => a.args["result"])).toEqual([3]);
    expect(asked.filter((a) => a.command === "record_history")).toHaveLength(1);
    expect(watchText(must(w.watch), 5)).toMatch(
      /^Watching every 5 seconds, rows matched by the key ID; at .+: 1 row changed, 1 added, 1 gone$/u,
    );
  });

  it("is refused, and stops, telling why, where the backend refuses what is no query that reads [DESIGN] D80 [DESIGN] D29", async () => {
    const { store, id, runId } = await ran(() => refused(NOT_A_QUERY));
    await startWatch(store, id, runId);
    expect(worksheetOf(store.current(), id)?.watch).toBeNull();
    expect(said(store, id).at(-1)).toBe(`Stopped watching: TB910 (-910): ${NOT_A_QUERY.message}`);
  });

  it("stops, running nothing, where the guards ask before it runs [DESIGN] D80 [RULE] R-SEC-7", async () => {
    const confirm = { class: "unclassified", destroys: [], unclassified: ["x"], production: true };
    const { store, id, runId } = await ran(() => ({ kind: "confirm", answer: confirm }));
    await startWatch(store, id, runId);
    expect(worksheetOf(store.current(), id)?.watch).toBeNull();
    expect(said(store, id).at(-1)).toBe("Stopped watching: the guards ask before it runs; run it yourself.");
  });

  it("stops as the worksheet runs again, or closes, and is not reopened with it [DESIGN] D80", async () => {
    const { store, id, runId } = await ran(() => staffRan([["1", "Ada"]], 9));
    await startWatch(store, id, runId);
    expect(worksheetOf(store.current(), id)?.watch).not.toBeNull();
    await runStatements(store, id, [{ sql: QUERY, from: 0, to: QUERY.length }]);
    expect(worksheetOf(store.current(), id)?.watch).toBeNull();
    expect(said(store, id)).toContain("Stopped watching: the worksheet ran again.");
    await startWatch(store, id, must(worksheetOf(store.current(), id)?.runs[0]).id);
    closeWorksheet(store, id);
    expect(store.current().closedWorksheets.at(-1)?.watch).toBeNull();
  });

  it("stops as its connection is lost or closed [DESIGN] D80", async () => {
    const { store, id, runId } = await ran(() => staffRan([["1", "Ada"]], 9));
    const stop = watchQueries(store);
    await startWatch(store, id, runId);
    act(() => {
      store.update((now) => ({
        ...now,
        open: now.open.map((c) => ({ ...c, session: { ...c.session, lost: true } })),
      }));
    });
    expect(worksheetOf(store.current(), id)?.watch).toBeNull();
    expect(said(store, id).at(-1)).toBe("Stopped watching: its connection was lost.");
    stop();
  });

  it("stops as its connection is closed, or its result [DESIGN] D80", async () => {
    const { store, id, runId } = await ran(() => staffRan([["1", "Ada"]], 9));
    const stop = watchQueries(store);
    await startWatch(store, id, runId);
    act(() => {
      store.update((now) => ({ ...now, open: [] }));
    });
    expect(said(store, id).at(-1)).toBe("Stopped watching: its connection was closed.");
    stop();
    const again = await ran(() => staffRan([["1", "Ada"]], 9));
    await startWatch(again.store, again.id, again.runId);
    await closeRun(again.store, again.id, again.runId);
    await watchOnce(again.store, again.id);
    expect(said(again.store, again.id).at(-1)).toBe("Stopped watching: its result was closed.");
  });

  it("matches rows whole where the query reads no one table whose key the result holds, or its table cannot be read [DESIGN] D80", async () => {
    const joined = "SELECT S.ID, D.NAME FROM STAFF S, DEPTS D";
    const { store, id, runId } = await ran(() => staffRan([["1", "Ada"]], 9), joined);
    await startWatch(store, id, runId);
    expect(worksheetOf(store.current(), id)?.watch?.key).toBeNull();
    expect(said(store, id)).toContain("Watching every 5 seconds, rows matched whole.");
    const unread = await ran(() => staffRan([["1", "Ada"]], 9), QUERY, {
      catalog_table: () => refused(NOT_A_QUERY),
    });
    await startWatch(unread.store, unread.id, unread.runId);
    expect(worksheetOf(unread.store.current(), unread.id)?.watch?.key).toBeNull();
  });

  it("reads the key of the catalog the explorer has read, the server not asked again [DESIGN] D80", async () => {
    const { asked, store, id, runId } = await ran(() => staffRan([["1", "Ada"]], 9));
    await loadTable(store, 1, "ANN", "STAFF");
    await startWatch(store, id, runId);
    expect(worksheetOf(store.current(), id)?.watch?.key?.names).toEqual(["ID"]);
    expect(asked.filter((a) => a.command === "catalog_table")).toHaveLength(1);
  });

  it("is not begun of a result that is no query's, nor of a worksheet of no result [DESIGN] D80", async () => {
    const { store, id, runId } = await ran(() => staffRan([["1", "Ada"]], 9), "CALL P()");
    await startWatch(store, id, runId);
    expect(worksheetOf(store.current(), id)?.watch).toBeNull();
    expect(said(store, id).at(-1)).toBe("Not watched: only a query's result is watched.");
    const empty = openWorksheet(store, "");
    await watchShown(store);
    expect(said(store, empty).at(-1)).toBe("Not watched: run a query first.");
    stopShown(store);
    pauseShown(store);
    expect(watchingShown(store)).toBe(false);
    await startWatch(store, "no such worksheet", 1);
    closeWorksheet(store, empty);
    closeWorksheet(store, id);
    await watchShown(store);
    expect(watchingShown(store)).toBe(false);
  });

  it("says when the result has more rows than are compared [DESIGN] D80 [RULE] R-SAFE-1", async () => {
    const more = staffRan([["1", "Ada"]], 9);
    const page = more.answer.outcome.kind === "rows" ? more.answer.outcome.page : null;
    const { store, id, runId } = await ran(() => ({
      ...more,
      answer: {
        ...more.answer,
        outcome: { ...more.answer.outcome, page: { ...must(page), complete: false } },
      },
    }));
    await startWatch(store, id, runId);
    const watch = must(worksheetOf(store.current(), id)?.watch);
    expect(watch.larger).toBe(true);
    expect(watchText(watch, 5)).toMatch(/; the first 500 rows compared, the result having more$/u);
    expect(watchText({ ...watch, changes: null, at: null }, 2)).toBe(
      "Watching every 2 seconds, rows matched by the key ID; the first 500 rows compared, the result having more",
    );
  });

  it("lets a run that ends after the watch stopped go, its result closed [DESIGN] D80", async () => {
    let release: (value: unknown) => void = () => undefined;
    const { asked, store, id, runId } = await ran(
      () =>
        new Promise((done) => {
          release = done;
        }),
    );
    const begun = startWatch(store, id, runId);
    await settle();
    stopWatch(store, id, null);
    release(staffRan([["9", "Zed"]], 12));
    await begun;
    expect(asked.filter((a) => a.command === "close_result").map((a) => a.args["result"])).toEqual([12]);
    expect(worksheetOf(store.current(), id)?.runs[0]?.rows).toEqual([
      ["1", "Ada"],
      ["2", "Bob"],
    ]);
  });
});

describe("the watches' timers", () => {
  beforeEach(() => {
    vi.useFakeTimers({ toFake: ["setInterval", "clearInterval"] });
  });
  afterEach(() => {
    vi.useRealTimers();
    Object.defineProperty(document, "hidden", { configurable: true, value: false });
  });

  /** A store watching QUERY, the watch's runs counted, each answered as `answer` says. */
  async function watching(answer: () => unknown = () => staffRan([["1", "Ada"]], 9)) {
    let runs = 0;
    const { store, id, runId } = await ran(() => {
      runs += 1;
      return answer();
    });
    const stop = watchQueries(store);
    await startWatch(store, id, runId);
    return { store, id, stop, runs: () => runs };
  }

  /** Lets `ms` milliseconds of the timers pass, and the runs they began settle. */
  async function pass(ms: number): Promise<void> {
    vi.advanceTimersByTime(ms);
    await settle();
  }

  it("run it every interval chosen, a run at a time, none while paused [DESIGN] D80 [STUDIO Watching a query]", async () => {
    const { store, id, stop, runs } = await watching();
    expect(runs()).toBe(1);
    await pass(5000);
    expect(runs()).toBe(2);
    pauseWatch(store, id, true);
    await pass(20000);
    expect(runs()).toBe(2);
    pauseWatch(store, id, false);
    watchEvery(store, id, 2);
    await pass(2000);
    expect(runs()).toBe(3);
    stop();
    await pass(10000);
    expect(runs()).toBe(3);
  });

  it("never begin a run while the one before is under way [DESIGN] D80", async () => {
    let release: (value: unknown) => void = () => undefined;
    let first = true;
    const { stop, runs } = await watching(() => {
      if (first) {
        first = false;
        return staffRan([["1", "Ada"]], 9);
      }
      return new Promise((done) => {
        release = done;
      });
    });
    await pass(5000);
    await pass(5000);
    await pass(5000);
    expect(runs()).toBe(2);
    release(staffRan([["1", "Ada"]], 10));
    await settle();
    await pass(5000);
    expect(runs()).toBe(3);
    stop();
  });

  it("run none while the window is hidden, and the skipped one once it is shown [DESIGN] D80 [DESIGN] D81", async () => {
    const { stop, runs } = await watching();
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "hidden" });
    await pass(30000);
    document.dispatchEvent(new Event("visibilitychange"));
    await settle();
    expect(runs()).toBe(1);
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "visible" });
    document.dispatchEvent(new Event("visibilitychange"));
    await settle();
    expect(runs()).toBe(2);
    stop();
  });

  it("run none while the backend tells the window minimised, and the skipped one once it is restored [DESIGN] D80 [DESIGN] D81", async () => {
    const { stop, runs, store } = await watching();
    told(store, { kind: "window", shown: false });
    await pass(30000);
    await settle();
    expect(runs()).toBe(1);
    told(store, { kind: "window", shown: true });
    await settle();
    expect(runs()).toBe(2);
    stop();
  });
});
