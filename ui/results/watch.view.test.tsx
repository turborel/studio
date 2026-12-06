import { act, fireEvent, screen } from "@testing-library/react";
import type { Ran } from "../ipc/connections";
import { runStatements } from "../state/running";
import { changeWorksheet, openWorksheet, type RunResult, worksheetOf } from "../state/worksheets";
import { changeLines, LISTED_CHANGES } from "./WatchTools";
import { NO_CHANGES } from "./watch";
import { SESSION } from "../test/backend";
import { catalogBackend, must, opened, settle, within } from "../test/catalog";
import { Panes } from "../worksheet/Panes";
import { COMMANDS } from "../commands/commands";
import { gridCell } from "./Grid";
import { NO_EDITS } from "./edits";

/** The query run. */
const QUERY = "SELECT ID, NAME FROM STAFF";

/** What a query of ID and NAME gave: `rows`, as result `result`. */
function staffRan(rows: (string | null)[][], result: number): { kind: "ran"; answer: Ran } {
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

/** A worksheet that ran QUERY, its panes shown, a watch's run answered with Ada renamed, Bob gone and Cy added. */
async function shown(sql = QUERY) {
  const asked = catalogBackend({
    run_statement: () =>
      staffRan(
        [
          ["1", "Ada"],
          ["2", "Bob"],
        ],
        3,
      ),
    run_watched: () =>
      staffRan(
        [
          ["1", "Ada L"],
          ["3", "Cy"],
        ],
        4,
      ),
  });
  const store = await opened();
  const id = openWorksheet(store, sql);
  within(store, <Panes id={id} />);
  await act(() => runStatements(store, id, [{ sql, from: 0, to: sql.length }]));
  await settle();
  return { store, id, asked };
}

describe("a result watched", () => {
  it("is watched from its toolbar, each control named, its interval of a fixed list [DESIGN] D80 [RULE] R-UI-3 [STUDIO Watching a query]", async () => {
    const { store, id } = await shown();
    const every = screen.getByRole("combobox", { name: "Watch every" });
    expect([...every.querySelectorAll("option")].map((o) => o.textContent)).toEqual([
      "2 s",
      "5 s",
      "10 s",
      "30 s",
      "60 s",
    ]);
    fireEvent.change(every, { target: { value: "10" } });
    expect(worksheetOf(store.current(), id)?.watchEvery).toBe(10);
    fireEvent.click(screen.getByRole("button", { name: "Watch Query" }));
    await settle();
    expect(screen.getByRole("button", { name: "Stop Watching" }).getAttribute("aria-pressed")).toBe("true");
    fireEvent.click(screen.getByRole("button", { name: "Pause Watching" }));
    expect(screen.getByRole("status").textContent).toMatch(/^Paused, rows matched by the key ID/u);
    fireEvent.click(screen.getByRole("button", { name: "Resume Watching" }));
    fireEvent.click(screen.getByRole("button", { name: "Stop Watching" }));
    expect(worksheetOf(store.current(), id)?.watch).toBeNull();
    expect(screen.getByRole("button", { name: "Watch Query" })).toBeTruthy();
  });

  it("tells what changed in text and marks, not by colour alone [DESIGN] D80 [RULE] R-UI-2 [STUDIO Watching a query]", async () => {
    await shown();
    fireEvent.click(screen.getByRole("button", { name: "Watch Query" }));
    await settle();
    expect(screen.getByRole("status").textContent).toMatch(
      /^Watching every 5 seconds, rows matched by the key ID; at .+: 1 row changed, 1 added, 1 gone$/u,
    );
    const changes = screen.getByRole("list", { name: "Changes" });
    expect([...changes.querySelectorAll("li")].map((li) => li.textContent)).toEqual([
      "Δ ID 1: NAME Ada → Ada L",
      "+ ID 3 added",
      "− ID 2 gone",
    ]);
    expect(screen.getByRole("button", { name: "Cell 1,0" }).textContent).toBe("Δ Ada L");
    expect(screen.getByRole("button", { name: "Cell 0,0" }).textContent).toBe("1");
    expect(screen.getByRole("button", { name: "Cell 0,1" }).textContent).toBe("+ 3");
    expect(screen.getByRole("button", { name: "Cell 1,1" }).textContent).toBe("Cy");
  });

  it("is offered of a query's result alone [DESIGN] D80", async () => {
    await shown("CALL P()");
    expect(screen.getByRole("button", { name: "Watch Query" })).toHaveProperty("disabled", true);
  });

  it("is begun, paused and stopped by the registry's commands [DESIGN] D30 [DESIGN] D80", async () => {
    const { store, id } = await shown();
    const context = { store, resetLayout: () => undefined };
    const command = (name: string) => must(COMMANDS.find((c) => c.id === name));
    expect(command("worksheet.stopWatch").enabled(context)).toBe(false);
    await act(async () => {
      await command("worksheet.watch").run(context);
    });
    expect(command("worksheet.stopWatch").enabled(context)).toBe(true);
    await act(async () => {
      await command("worksheet.pauseWatch").run(context);
    });
    expect(worksheetOf(store.current(), id)?.watch?.paused).toBe(true);
    await act(async () => {
      await command("worksheet.stopWatch").run(context);
    });
    expect(worksheetOf(store.current(), id)?.watch).toBeNull();
  });

  it("lists changes of rows matched whole by their places or values, each value cut, at most 100 [DESIGN] D80 [STUDIO Watching a query]", () => {
    const long = "x".repeat(70);
    const run = { columns: [{ name: null, typeWritten: "INTEGER", typeName: null, notNull: false }], rows: [["1"]] };
    const changes = {
      matchedBy: "row" as const,
      changed: [{ row: 0, columns: [0], was: [long] }],
      added: [0],
      gone: [[null]],
    };
    expect(changeLines(run as unknown as RunResult, changes, { names: ["ID"], columns: [0] })).toEqual([
      `Δ row 1: (1) ${"x".repeat(60)}… → 1`,
      "+ row 1 added",
      "− (NULL) gone",
    ]);
    const many = { ...NO_CHANGES, gone: Array.from({ length: 105 }, (_, i) => [String(i)]) };
    expect(changeLines(run as unknown as RunResult, many, null)).toHaveLength(105);
    expect(LISTED_CHANGES).toBe(100);
  });

  it("shows at most 100 changes, and how many more [DESIGN] D80", async () => {
    const { store, id } = await shown();
    const gone = Array.from({ length: 105 }, (_, i) => [String(i + 10), "x"]);
    act(() => {
      changeWorksheet(store, id, (w) => ({
        ...w,
        watch: {
          runId: must(w.runs[0]).id,
          paused: false,
          key: null,
          changes: { ...NO_CHANGES, gone },
          at: 0,
          busy: false,
          larger: false,
        },
      }));
    });
    expect(screen.getByRole("list", { name: "Changes" }).querySelectorAll("li")).toHaveLength(100);
    expect(screen.getByText("and 5 more")).toBeTruthy();
  });

  it("leaves no mark while rows are edited, and none of no change [DESIGN] D80", () => {
    const colours = { muted: "m", changed: "c", removed: "r" };
    const marks = { cells: new Set(["0:0"]), rows: new Set<number>() };
    const base = { columns: [], rows: [["1"]], editing: null, lobs: [], marks };
    expect(gridCell(base, [0, 0], colours)).toMatchObject({ displayData: "Δ 1", themeOverride: { bgCell: "c" } });
    expect(gridCell({ ...base, marks: null }, [0, 0], colours)).toMatchObject({ displayData: "1" });
    const target = { schema: "ANN", table: "T", columns: ["ID"], key: [0], fixed: [] };
    expect(gridCell({ ...base, editing: { target, edits: NO_EDITS } }, [0, 0], colours)).toMatchObject({
      displayData: "1",
    });
  });
});
