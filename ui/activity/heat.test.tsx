import { cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { Alert, Heat, Point, Sources } from "../ipc/activity";
import { MonitorPanel } from "../admin/MonitorPanel";
import { catalogBackend, opened, refused, settle, within } from "../test/catalog";
import { mockBackend } from "../test/backend";
import { AlertsView } from "./AlertsView";
import { ALERTS_MS, asOf, msACall, percentilesSaid, said, timeSaid, times, told } from "./alerts";
import { cells, HEAT_STEPS, more, step } from "./heat";
import { HeatView } from "./HeatView";

afterEach(() => {
  cleanup();
});

/** What a server of an owner lets the recording read. */
const SOURCES: Sources = { server: true, rows: false, sessions: true, indexes: true, progress: false, tables: false };

/** A reading over 5 seconds: three indexes of two tables, given coolest first, and more past those kept. */
const HEAT: Heat = {
  at: 10_000,
  intervalMs: 5000,
  indexes: [
    { schema: "ANN", table: "T", index: "T_V", searches: 5, entriesRead: 500 },
    { schema: "ANN", table: "U", index: "U_K", searches: 50, entriesRead: 50 },
    { schema: "ANN", table: "T", index: "T_K", searches: 20, entriesRead: 20 },
  ],
  moreIndexes: 7,
  tables: [
    { schema: "ANN", table: "U", searches: 50, entriesRead: 50, indexes: 1, scans: 0, rowsRead: 0, rowsWritten: 0 },
    { schema: "ANN", table: "T", searches: 25, entriesRead: 520, indexes: 2, scans: 0, rowsRead: 0, rowsWritten: 0 },
  ],
  moreTables: 0,
  cut: true,
  tablesCounted: false,
};

/** A statement that took 12.3 ms a call over the last minutes, and 1.1 ms before. */
const ALERT: Alert = {
  id: "A1",
  user: "ANN",
  text: "SELECT V FROM T WHERE K = ?",
  recentCalls: 100,
  recentMicros: 1_230_000,
  earlierCalls: 200,
  earlierMicros: 220_000,
  slowedAt: 3000,
  slowestAt: 4000,
  recentPercentiles: { median: 8192, p95: 16_384, p99: null },
  earlierPercentiles: { median: 512, p95: 1024, p99: 2048 },
};

/** A point at `at`, of a statement a second. */
function point(at: number): Point {
  return {
    at,
    intervalMs: 1000,
    calls: 1,
    running: 0,
    idle: 1,
    waitingLock: 0,
    waitingIo: 0,
    waitingWorker: 0,
    sessions: true,
    workersBusy: 0,
    statementsWaiting: 0,
    committed: 0,
    rolledBack: 0,
    rowsRead: null,
    rowsWritten: null,
  };
}

describe("hot tables and indexes", () => {
  it("say each cell's searches and entries read per second as text, the hottest first, and how many more [DESIGN] D78 [STUDIO Hot tables and indexes]", async () => {
    mockBackend({ activity_heat: () => HEAT });
    render(<HeatView source={{ kind: "connection", connection: 1 }} at={10_000} sources={SOURCES} />);
    await settle();
    const grid = screen.getByRole("list", { name: "Hot indexes" });
    const items = Array.from(grid.querySelectorAll("li")).map((li) => li.textContent);
    expect(items).toEqual([
      "U_Kon ANN.U10 searches/s10 entries read/s",
      "T_Kon ANN.T4 searches/s4 entries read/s",
      "T_Von ANN.T1 searches/s100 entries read/s",
    ]);
    expect(screen.getByText("and 7 more")).toBeTruthy();
    expect(screen.getByText(/the 1000 searched most are followed/)).toBeTruthy();
    expect(screen.getByText(/Fewer searches per second/)).toBeTruthy();
    expect(grid.querySelector("li")?.className).toContain(`activity-heat-${String(HEAT_STEPS)}`);
  });

  it("give a table's reads through its indexes, of a reading made with no table's own counts [DESIGN] D78 [STUDIO Hot tables and indexes]", async () => {
    mockBackend({ activity_heat: () => HEAT });
    render(<HeatView source={{ kind: "file" }} at={10_000} sources={SOURCES} />);
    await settle();
    fireEvent.click(screen.getByRole("button", { name: "By Table" }));
    const tables = screen.getByRole("list", { name: "Hot tables" }).querySelectorAll("li");
    expect(tables[0]?.textContent).toContain("ANN.U");
    expect(tables[1]?.textContent).toContain("5 searches/s through its indexes");
    expect(tables[1]?.textContent).toContain("2 indexes searched");
    expect(screen.getByText("A table's reads are those made through its indexes.")).toBeTruthy();
    expect(screen.queryByText("and 7 more")).toBeNull();
  });

  it("give each table's own scans, rows read and rows written, the busiest first, of a server that counts them [DESIGN] D86 [STUDIO Hot tables and indexes]", async () => {
    const counted: Heat = {
      ...HEAT,
      tablesCounted: true,
      tables: [
        { schema: "ANN", table: "U", searches: 50, entriesRead: 50, indexes: 1, scans: 0, rowsRead: 0, rowsWritten: 0 },
        {
          schema: "ANN",
          table: "V",
          searches: 0,
          entriesRead: 0,
          indexes: 0,
          scans: 5,
          rowsRead: 5000,
          rowsWritten: 50,
        },
      ],
    };
    mockBackend({ activity_heat: () => counted });
    render(<HeatView source={{ kind: "file" }} at={10_000} sources={{ ...SOURCES, indexes: false, tables: true }} />);
    await settle();
    fireEvent.click(screen.getByRole("button", { name: "By Table" }));
    const tables = screen.getByRole("list", { name: "Hot tables" }).querySelectorAll("li");
    expect(tables[0]?.textContent).toContain("ANN.V");
    expect(tables[0]?.textContent).toContain("1 scans/s, 1K rows read/s, 10 rows written/s");
    expect(tables[0]?.className).toContain(`activity-heat-${String(HEAT_STEPS)}`);
    expect(screen.queryByText("A table's reads are those made through its indexes.")).toBeNull();
    expect(screen.getByText(/Each table's own scans, rows read and rows written per second/u)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Show Heat as Table" }));
    const table = screen.getByRole("table", { name: "Hot tables as a table" });
    expect(table.querySelector("thead")?.textContent).toContain("Its own per second");
    const empty = cells({ ...counted, tables: [] }, "tables");
    expect(empty).toEqual([]);
  });

  it("are given as a table, each value as text [DESIGN] D78 [RULE] R-UI-3", async () => {
    mockBackend({ activity_heat: () => HEAT });
    render(<HeatView source={{ kind: "file" }} at={10_000} sources={SOURCES} />);
    await settle();
    fireEvent.click(screen.getByRole("button", { name: "Show Heat as Table" }));
    const rows = screen.getByRole("table", { name: "Hot indexes as a table" }).querySelectorAll("tbody tr");
    expect(Array.from(rows).map((r) => Array.from(r.children).map((c) => c.textContent))).toEqual([
      ["U_K", "ANN.U", "10", "10"],
      ["T_K", "ANN.T", "4", "4"],
      ["T_V", "ANN.T", "1", "100"],
    ]);
    fireEvent.click(screen.getByRole("button", { name: "By Table" }));
    const tables = screen.getByRole("table", { name: "Hot tables as a table" });
    expect(tables.querySelector("thead")?.textContent).toContain("Searches per second through its indexes");
    expect(Array.from(tables.querySelectorAll("tbody tr")).map((r) => r.textContent)).toEqual([
      "ANN.U1 index searched1010",
      "ANN.T2 indexes searched5104",
    ]);
  });

  it("are one stop of the Tab key, the arrow keys, Home and End moving among the cells [DESIGN] D78 [RULE] R-UI-1", async () => {
    mockBackend({ activity_heat: () => HEAT });
    render(<HeatView source={{ kind: "file" }} at={10_000} sources={SOURCES} />);
    await settle();
    const cellsShown = Array.from(screen.getByRole("list", { name: "Hot indexes" }).querySelectorAll("li"));
    expect(cellsShown.map((c) => c.tabIndex)).toEqual([0, -1, -1]);
    cellsShown[0]?.focus();
    fireEvent.keyDown(cellsShown[0] as HTMLElement, { key: "ArrowRight" });
    expect(document.activeElement).toBe(cellsShown[1]);
    fireEvent.keyDown(cellsShown[1] as HTMLElement, { key: "End" });
    expect(document.activeElement).toBe(cellsShown[2]);
    fireEvent.keyDown(cellsShown[2] as HTMLElement, { key: "ArrowDown" });
    expect(document.activeElement).toBe(cellsShown[2]);
    fireEvent.keyDown(cellsShown[2] as HTMLElement, { key: "Home" });
    expect(document.activeElement).toBe(cellsShown[0]);
    expect(cellsShown.map((c) => c.tabIndex)).toEqual([0, -1, -1]);
  });

  it("say why none is shown: no reading yet, none searched, or no view to read [DESIGN] D78", async () => {
    mockBackend({ activity_heat: () => null });
    const { rerender } = render(<HeatView source={{ kind: "file" }} at={1000} sources={SOURCES} />);
    await settle();
    expect(screen.getByText(/read each 5 seconds while recording/)).toBeTruthy();
    rerender(<HeatView source={{ kind: "file" }} at={1000} sources={{ ...SOURCES, indexes: false }} />);
    expect(screen.getByText(/no INDEX_STATISTICS/)).toBeTruthy();
    mockBackend({ activity_heat: () => ({ ...HEAT, indexes: [], tables: [], cut: false }) });
    rerender(<HeatView source={{ kind: "file" }} at={2000} sources={SOURCES} />);
    await settle();
    expect(screen.getByText("No index was searched in those seconds.")).toBeTruthy();
    mockBackend({
      activity_heat: () => {
        throw new Error("the backend is gone");
      },
    });
    rerender(<HeatView source={{ kind: "file" }} at={3000} sources={SOURCES} />);
    await settle();
    expect(screen.getByText(/the backend is gone/)).toBeTruthy();
    expect(cells({ ...HEAT, intervalMs: 0 }, "indexes").map((c) => c.searches)).toEqual(["0", "0", "0"]);
    expect(more({ ...HEAT, moreIndexes: 0 }, "indexes")).toBe("");
  });

  it("tell a reading not given as text, keys not theirs left alone [DESIGN] D78 [RULE] R-ERR-3", async () => {
    mockBackend({
      activity_heat: () => refused({ sqlcode: -910, sqlstate: "TB910", message: "no recording is opened" }),
    });
    const { rerender } = render(<HeatView source={{ kind: "file" }} at={1000} sources={SOURCES} />);
    rerender(<HeatView source={{ kind: "file" }} at={2000} sources={SOURCES} />);
    await settle();
    expect(screen.getByText("no recording is opened")).toBeTruthy();
    mockBackend({ activity_heat: () => HEAT });
    rerender(<HeatView source={{ kind: "connection", connection: 1 }} at={3000} sources={SOURCES} />);
    await settle();
    const first = screen.getByRole("list", { name: "Hot indexes" }).querySelector("li") as HTMLElement;
    fireEvent.keyDown(first, { key: "a" });
    expect(first.tabIndex).toBe(0);
  });

  it("order cells of equal searches by entries read, then by name, and count a table's one index [DESIGN] D78", () => {
    const even: Heat = {
      ...HEAT,
      indexes: [
        { schema: "ANN", table: "T", index: "B", searches: 5, entriesRead: 5 },
        { schema: "ANN", table: "T", index: "A", searches: 5, entriesRead: 5 },
        { schema: "ANN", table: "T", index: "C", searches: 5, entriesRead: 9 },
      ],
    };
    expect(cells(even, "indexes").map((c) => c.name)).toEqual(["C", "A", "B"]);
    expect(cells(HEAT, "tables").map((c) => c.of)).toEqual(["1 index searched", "2 indexes searched"]);
  });

  it("step each value of a one-hue ramp by its share of the hottest [DESIGN] D78", () => {
    expect([step(10, 10), step(1, 10), step(0, 10), step(5, 10), step(3, 0)]).toEqual([HEAT_STEPS, 1, 1, 3, 1]);
  });
});

describe("slower statements", () => {
  it("are said in plain words [DESIGN] D78 [STUDIO Slower statements]", () => {
    expect(told(ALERT)).toBe(
      "SELECT V FROM T WHERE K = ? got 11 times slower: 12.3 ms a call over the last 5 minutes, 1.1 ms before",
    );
    expect(said({ ...ALERT, text: null, user: "BOB" })).toBe("A statement of BOB's, its text not shown,");
    expect(said({ ...ALERT, text: `SELECT ${"X, ".repeat(40)}Y FROM T` })).toMatch(/^SELECT X, .* …$/);
    expect(said({ ...ALERT, text: `SELECT ${"X, ".repeat(40)}Y FROM T` }).length).toBeLessThanOrEqual(82);
    expect([asOf(12_345, true), asOf(12_345, false)]).toEqual([10_000, 12_345]);
    expect(asOf(ALERTS_MS * 3 + 1, true)).toBe(ALERTS_MS * 3);
  });

  it("give each side's percentiles, of the buckets of their calls' times, where recorded [DESIGN] D78 [DOC operator/11-monitoring.md Statement statistics]", () => {
    expect(percentilesSaid(ALERT)).toBe(
      "Its calls over the last 5 minutes: half under 8.2 ms, 95 in 100 under 16.4 ms, 99 in 100 33.6 s or more; " +
        "before: half under 512 µs, 95 in 100 under 1.0 ms, 99 in 100 under 2.0 ms.",
    );
    expect(percentilesSaid({ ...ALERT, earlierPercentiles: null })).toBeNull();
    expect(percentilesSaid({ ...ALERT, recentPercentiles: null })).toBeNull();
    expect([timeSaid(1), timeSaid(999), timeSaid(1000), timeSaid(2_097_152)]).toEqual([
      "1 µs",
      "999 µs",
      "1.0 ms",
      "2.1 s",
    ]);
  });

  it("each choose the second it slowed, or its slowest, on the timeline [DESIGN] D78 [STUDIO Slower statements]", async () => {
    const asked = mockBackend({ activity_alerts: () => [ALERT] });
    const chosen: number[] = [];
    render(<AlertsView source={{ kind: "file" }} at={12_345} live onChoose={(at) => chosen.push(at)} />);
    await settle();
    expect(asked.find((a) => a.command === "activity_alerts")?.args).toEqual({ source: { kind: "file" }, at: 10_000 });
    expect(screen.getByText(/got 11 times slower/)).toBeTruthy();
    expect(screen.getByText(/Run by ANN\./u)).toBeTruthy();
    expect(screen.getByText(/^Its calls over the last 5 minutes: half under 8\.2 ms/u)).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /When It Slowed/ }));
    fireEvent.click(screen.getByRole("button", { name: /Its Slowest Second/ }));
    expect(chosen).toEqual([3000, 4000]);
  });

  it("tell alerts not given as text, and say a mean of no calls as none [DESIGN] D78 [RULE] R-ERR-3", async () => {
    mockBackend({
      activity_alerts: () => refused({ sqlcode: -910, sqlstate: "TB910", message: "not being recorded" }),
    });
    const { rerender } = render(
      <AlertsView source={{ kind: "connection", connection: 1 }} at={1000} live={false} onChoose={() => undefined} />,
    );
    rerender(
      <AlertsView source={{ kind: "connection", connection: 1 }} at={2000} live={false} onChoose={() => undefined} />,
    );
    await settle();
    expect(screen.getByText("not being recorded")).toBeTruthy();
    mockBackend({
      activity_alerts: () => {
        throw new Error("the backend is gone");
      },
    });
    rerender(<AlertsView source={{ kind: "file" }} at={3000} live={false} onChoose={() => undefined} />);
    await settle();
    expect(screen.getByText(/the backend is gone/)).toBeTruthy();
    expect(msACall(1000, 0)).toBe("0.0");
    expect(times({ ...ALERT, earlierMicros: 0 })).toBe(0);
  });

  it("say none got slower [DESIGN] D78", async () => {
    mockBackend({ activity_alerts: () => [] });
    render(<AlertsView source={{ kind: "file" }} at={1000} live={false} onChoose={() => undefined} />);
    await settle();
    expect(screen.getByText(/No statement got 3 times slower over the last 5 minutes than before/)).toBeTruthy();
  });

  it("are shown in the Activity tab, and choosing one's second pauses the timeline there [DESIGN] D78 [DESIGN] D76", async () => {
    const asked = catalogBackend({
      activity_start: () => SOURCES,
      activity_view: (args) => ({
        name: args["name"],
        sources: SOURCES,
        points: [point(3000), point(4000), point(9000)],
      }),
      activity_detail: () => null,
      activity_heat: () => HEAT,
      activity_alerts: () => [ALERT],
    });
    const store = await opened();
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    fireEvent.click(screen.getByRole("button", { name: "Record Activity" }));
    await settle();
    expect(screen.getByRole("list", { name: "Hot indexes" })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: /When It Slowed/ }));
    await settle();
    expect(screen.getByRole("button", { name: "Follow Live" })).toHaveProperty("disabled", false);
    expect(asked.filter((a) => a.command === "activity_detail").at(-1)?.args).toEqual({
      source: { kind: "connection", connection: 1 },
      at: 3000,
    });
    expect(asked.filter((a) => a.command === "activity_heat").at(-1)?.args).toEqual({
      source: { kind: "connection", connection: 1 },
      at: 3000,
    });
  });
});
