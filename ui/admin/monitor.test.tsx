import { act, cleanup, fireEvent, screen } from "@testing-library/react";
import { vi } from "vitest";
import { catalogBackend, opened, refused, settle, within } from "../test/catalog";
import { told } from "../state/actions";
import { runAct } from "./admin";
import { MonitorPanel } from "./MonitorPanel";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

describe("the monitor at its edges", () => {
  it("shows what each session runs and waits on, ends a holder, and shows the statistics [DESIGN] D57", async () => {
    const asked = catalogBackend({
      admin_view: (args) =>
        args["view"] === "connections"
          ? {
              columns: [
                "ID",
                "USER_NAME",
                "PEER",
                "SECURE",
                "STATE",
                "APPLICATION",
                "STATEMENT_TEXT",
                "STATEMENT_BEGAN",
                "TRANSACTION_BEGAN",
                "WAITING_ON",
                "LOCK_NAME",
                "LOCK_HOLDER",
              ],
              rows: [
                ["7", "ANN", "local", "YES", "RUNNING", null, "UPDATE T SET K = 1", null, null, "LOCK", "ANN.T", "8"],
                ["8", "BOB", "local", "YES", "IDLE", null, null, null, null, null, null, null],
              ],
              absent: false,
            }
          : { columns: ["X"], rows: [[String(args["view"])]], absent: false },
      admin_act: () => ({ kind: "ran", answer: null }),
    });
    const store = await opened();
    within(store, <MonitorPanel />);
    await settle();
    expect(screen.getByRole("list", { name: "Waits" }).textContent).toContain("held by session 8");
    fireEvent.click(screen.getByRole("button", { name: "End Connection 8" }));
    await settle();
    expect(asked.some((a) => a.command === "admin_act" && JSON.stringify(a.args).includes("endConnection"))).toBe(true);
    fireEvent.click(screen.getByRole("tab", { name: "Statements" }));
    await settle();
    expect(screen.getByText("statementStatistics")).toBeTruthy();
    fireEvent.click(screen.getByRole("tab", { name: "Tables and Indexes" }));
    await settle();
    expect(screen.getByText("tableStatistics")).toBeTruthy();
    expect(screen.getByText("indexStatistics")).toBeTruthy();
  });

  it("tells a server's views absent of an embedded database, and lists its plug-ins [DESIGN] D59", async () => {
    catalogBackend({
      admin_view: (args) => ({ columns: ["ID"], rows: [], absent: args["view"] !== "extensions" }),
      embedded_info: () => ({
        place: { kind: "memory" },
        user: "ANN",
        plugIns: [{ name: "SHA-256", kind: "hash function", loaded: true, note: "checksums" }],
      }),
    });
    const store = await opened();
    within(store, <MonitorPanel />);
    await settle();
    expect(screen.getAllByText(/an embedded database has no server/u).length).toBeGreaterThan(0);
    fireEvent.click(screen.getByRole("tab", { name: "Replication" }));
    await settle();
    expect(screen.getByText("This database is in no replica group.")).toBeTruthy();
    fireEvent.click(screen.getByRole("tab", { name: "Plug-ins" }));
    await settle();
    expect(screen.getByRole("table", { name: "Plug-ins" }).textContent).toContain("SHA-256");
    expect(screen.getByText(/No rows/u)).toBeTruthy();
  });

  it("tells a server it cannot read, one of no row, and counters it cannot draw [DESIGN] D57", async () => {
    let reads = 0;
    catalogBackend({
      admin_view: (args) => {
        if (args["view"] !== "server") {
          return { columns: ["ID"], rows: [], absent: false };
        }
        reads += 1;
        if (reads === 1) {
          return refused({ sqlcode: -1, sqlstate: "42000", message: "unreadable" });
        }
        return reads === 2
          ? { columns: ["X"], rows: [], absent: false }
          : { columns: ["X"], rows: [["1"]], absent: false };
      },
    });
    const store = await opened();
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Server" }));
    await settle();
    expect(screen.getByText("unreadable")).toBeTruthy();
    for (let i = 0; i < 3; i += 1) {
      fireEvent.click(screen.getByRole("button", { name: "Refresh" }));
      await settle();
    }
    expect(screen.getByText("The result has no column WORKERS_BUSY.")).toBeTruthy();
  });

  it("reads again on its own each interval chosen [DESIGN] D57", async () => {
    let reads = 0;
    catalogBackend({
      admin_view: () => {
        reads += 1;
        return { columns: ["ID"], rows: [], absent: false };
      },
    });
    const store = await opened();
    vi.useFakeTimers();
    within(store, <MonitorPanel />);
    fireEvent.change(screen.getByRole("combobox", { name: "Read again every" }), { target: { value: "1" } });
    const before = reads;
    await act(async () => {
      await vi.advanceTimersByTimeAsync(2100);
    });
    expect(reads).toBeGreaterThan(before);
  });

  it("reads its sessions no more than each 10 seconds while the window is minimised or hidden, and as chosen once shown [DESIGN] D57 [DESIGN] D81", async () => {
    let reads = 0;
    catalogBackend({
      admin_view: () => {
        reads += 1;
        return { columns: ["ID"], rows: [], absent: false };
      },
    });
    const store = await opened();
    vi.useFakeTimers();
    within(store, <MonitorPanel />);
    fireEvent.change(screen.getByRole("combobox", { name: "Read again every" }), { target: { value: "1" } });
    act(() => {
      told(store, { kind: "window", shown: false });
    });
    const minimised = reads;
    await act(async () => {
      await vi.advanceTimersByTimeAsync(9_500);
    });
    expect(reads).toBe(minimised);
    await act(async () => {
      await vi.advanceTimersByTimeAsync(1_000);
    });
    expect(reads).toBeGreaterThan(minimised);
    act(() => {
      told(store, { kind: "window", shown: true });
    });
    const restored = reads;
    await act(async () => {
      await vi.advanceTimersByTimeAsync(2_100);
    });
    expect(reads).toBeGreaterThanOrEqual(restored + 2);
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "hidden" });
    act(() => {
      document.dispatchEvent(new Event("visibilitychange"));
    });
    const hidden = reads;
    await act(async () => {
      await vi.advanceTimersByTimeAsync(9_500);
    });
    expect(reads).toBe(hidden);
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "visible" });
  });

  it("tells a failure of any kind, and an act the guards ask about twice [DESIGN] D57", async () => {
    let calls = 0;
    catalogBackend({
      admin_act: () => {
        calls += 1;
        if (calls === 1) {
          throw new Error("broken");
        }
        return { kind: "confirm", answer: { class: "security", destroys: [], unclassified: [], production: true } };
      },
    });
    const store = await opened();
    expect(await runAct(store, 1, { kind: "createRole", name: "R" })).toEqual({
      kind: "failed",
      why: "Error: broken",
      error: new Error("broken"),
    });
    const asking = runAct(store, 1, { kind: "endConnection", id: 3 });
    await settle();
    const guard = store.current().dialog;
    if (guard?.kind === "guard") {
      act(() => {
        guard.answer(true);
      });
    }
    expect(await asking).toEqual({ kind: "done" });
  });
});
