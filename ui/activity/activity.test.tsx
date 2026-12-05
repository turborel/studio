import { act, cleanup, fireEvent, renderHook, screen } from "@testing-library/react";
import { vi } from "vitest";
import type { Detail, Point, Sources } from "../ipc/activity";
import { MonitorPanel } from "../admin/MonitorPanel";
import { told } from "../state/actions";
import { Store } from "../state/store";
import { catalogBackend, opened, refused, settle, within } from "../test/catalog";
import {
  nextDelay,
  openRecording,
  sampleRecorded,
  saveRecording,
  stopRecording,
  useActivityRecording,
} from "./recording";
import { HIDDEN_MS, KEPT_MS, kept, perSecond, SAMPLE_MS } from "./state";
import { panels } from "./Timeline";

afterEach(() => {
  cleanup();
  vi.useRealTimers();
});

/** A point at `at`, of `calls` in a second, two sessions running and one waiting on a lock. */
function point(at: number, calls: number | null): Point {
  return {
    at,
    intervalMs: calls === null ? 0 : 1000,
    calls,
    running: 2,
    idle: 3,
    waitingLock: 1,
    waitingIo: 0,
    waitingWorker: 0,
    sessions: true,
    workersBusy: 2,
    statementsWaiting: 0,
    committed: calls === null ? null : 4,
    rolledBack: calls === null ? null : 0,
    rowsRead: null,
    rowsWritten: null,
  };
}

/** The second behind a point: a session waiting on another's lock, and a statement run. */
const DETAIL: Detail = {
  at: 2000,
  sessions: [
    {
      id: "7",
      user: "ANN",
      state: "RUNNING",
      application: null,
      text: "UPDATE T SET V = 3 WHERE K = 1",
      statementBegan: "12:00:01",
      transactionBegan: "12:00:01",
      waitingOn: "LOCK",
      lockName: "ANN.T",
      lockHolder: "8",
      statementMs: null,
      transactionMs: null,
    },
  ],
  sessionsCut: false,
  statements: [{ id: "A1", user: "ANN", text: "SELECT V FROM T WHERE K = ?", calls: 12, micros: 3400, rowsRead: 12 }],
  statementsCut: true,
  blocking: [],
};

/** What a server of an owner lets the recording read, as one that counts no rows. */
const SOURCES: Sources = { server: true, rows: false, sessions: true, indexes: true, progress: false, tables: false };

/** The backend of a recording that has kept two seconds, and gives a third as asked. */
function recordingBackend() {
  return catalogBackend({
    activity_start: () => SOURCES,
    activity_view: (args) => ({ name: args["name"], sources: SOURCES, points: [point(1000, null), point(2000, 12)] }),
    activity_sample: () => point(3000, 30),
    activity_detail: () => DETAIL,
    activity_stop: () => null,
    activity_save: () => "/home/ann/activity.json",
    activity_open: () => ({ name: "incident", sources: SOURCES, points: [point(5000, 7)] }),
  });
}

describe("activity", () => {
  it("is recorded as asked, followed live, a second's values said as text and its sessions and statements shown [DESIGN] D76", async () => {
    const asked = recordingBackend();
    const store = await opened();
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    expect(asked.some((a) => a.command === "activity_start")).toBe(false);
    fireEvent.click(screen.getByRole("button", { name: "Record Activity" }));
    await settle();
    expect(asked.find((a) => a.command === "activity_start")?.args).toEqual({ connection: 1 });
    expect(screen.getByRole("img", { name: /Statements per second: Statements 12/ })).toBeTruthy();
    await act(async () => {
      await sampleRecorded(store);
    });
    expect(screen.getByRole("img", { name: /Statements per second: Statements 30/ })).toBeTruthy();
    expect(screen.getByRole("img", { name: /Sessions: Running 2, Waiting on a lock 1/ })).toBeTruthy();
    expect(screen.getByText(/Needs a newer server/)).toBeTruthy();
    const sessions = screen.getByRole("table", { name: "Sessions in that second" }).textContent;
    expect(sessions).toContain("UPDATE T SET V = 3 WHERE K = 1");
    expect(sessions).toContain("ANN.T");
    expect(screen.getByRole("table", { name: "Statements in that second" }).textContent).toContain("3.4");
    expect(screen.getByText(/the costliest are shown/)).toBeTruthy();
  });

  it("is paused at a second chosen by the slider, given as a table, and followed live again [DESIGN] D76 [RULE] R-UI-1", async () => {
    const asked = recordingBackend();
    const store = await opened();
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    fireEvent.click(screen.getByRole("button", { name: "Record Activity" }));
    await settle();
    const slider = screen.getByRole("slider", { name: "Second shown" });
    fireEvent.change(slider, { target: { value: "0" } });
    await settle();
    expect(asked.filter((a) => a.command === "activity_detail").at(-1)?.args).toEqual({
      source: { kind: "connection", connection: 1 },
      at: 1000,
    });
    await act(async () => {
      await sampleRecorded(store);
    });
    expect(screen.getByRole("img", { name: /Statements per second: Statements –/ })).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "Show as Table" }));
    expect(screen.getByRole("table", { name: "The timeline as a table" }).textContent).toContain("30");
    fireEvent.click(screen.getByRole("button", { name: "Follow Live" }));
    expect(screen.getByRole("button", { name: "Follow Live" })).toHaveProperty("disabled", true);
  });

  it("is saved, a file's recording opened in its place and closed, and stopped [DESIGN] D76 [DESIGN] D34", async () => {
    const asked = recordingBackend();
    const store = await opened();
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    fireEvent.click(screen.getByRole("button", { name: "Record Activity" }));
    await settle();
    fireEvent.click(screen.getByRole("button", { name: "Save Recording…" }));
    await settle();
    expect(screen.getByText("Saved as /home/ann/activity.json.")).toBeTruthy();
    expect(asked.find((a) => a.command === "activity_save")?.args).toEqual({ connection: 1, name: "Orders" });
    fireEvent.click(screen.getByRole("button", { name: "Open Recording…" }));
    await settle();
    expect(screen.getByText(/The recording incident, opened of a file/)).toBeTruthy();
    expect(asked.filter((a) => a.command === "activity_detail").at(-1)?.args).toEqual({
      source: { kind: "file" },
      at: 5000,
    });
    fireEvent.click(screen.getByRole("button", { name: "Close incident" }));
    fireEvent.click(screen.getByRole("button", { name: "Stop Recording" }));
    await settle();
    expect(asked.some((a) => a.command === "activity_stop")).toBe(true);
    expect(store.current().activity.recorded).toEqual({});
  });

  it("tells a second not read, and records a closed connection no more [DESIGN] D76 [RULE] R-ERR-3", async () => {
    let fail = true;
    catalogBackend({
      activity_start: () => SOURCES,
      activity_view: () => ({ name: "Orders", sources: SOURCES, points: [] }),
      activity_sample: () => {
        return fail
          ? refused({ sqlcode: -919, sqlstate: "08006", message: "the connection was lost" })
          : Promise.resolve(point(3000, 1));
      },
    });
    const store = await opened();
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    fireEvent.click(screen.getByRole("button", { name: "Record Activity" }));
    await settle();
    expect(screen.getByText(/no second yet/)).toBeTruthy();
    await act(async () => {
      await sampleRecorded(store);
    });
    expect(screen.getByText(/The last second could not be read: the connection was lost/)).toBeTruthy();
    fail = false;
    store.update((now) => ({ ...now, open: [] }));
    await sampleRecorded(store);
    expect(store.current().activity.recorded).toEqual({});
  });

  it("reads each second while shown and each 10 while hidden or minimised, keeps an hour, and draws only what the server gives [DESIGN] D76 [DESIGN] D81", () => {
    const store = new Store();
    expect(nextDelay(store)).toBe(SAMPLE_MS);
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "hidden" });
    expect(nextDelay(store)).toBe(HIDDEN_MS);
    Object.defineProperty(document, "visibilityState", { configurable: true, get: () => "visible" });
    told(store, { kind: "window", shown: false });
    expect(nextDelay(store)).toBe(HIDDEN_MS);
    told(store, { kind: "window", shown: true });
    expect(nextDelay(store)).toBe(SAMPLE_MS);
    expect(kept([point(0, 1), point(1000, 1)], point(KEPT_MS + 500, 1)).map((p) => p.at)).toEqual([
      1000,
      KEPT_MS + 500,
    ]);
    expect(perSecond(30, 10_000)).toBe(3);
    expect(perSecond(null, 1000)).toBeNull();
    expect(perSecond(5, 0)).toBeNull();
    const missing = (s: Sources) => panels(s).map((p) => p.missing);
    expect(
      missing({ server: false, rows: false, sessions: false, indexes: true, progress: false, tables: false })[1],
    ).toContain("embedded");
    expect(
      missing({ server: false, rows: false, sessions: true, indexes: true, progress: false, tables: false })[2],
    ).toContain("owner");
    expect(
      missing({ server: false, rows: false, sessions: true, indexes: true, progress: false, tables: false })[3],
    ).toContain("owner");
    expect(
      missing({ server: true, rows: false, sessions: true, indexes: true, progress: false, tables: false })[3],
    ).toContain("Needs a newer server");
    expect(
      missing({ server: true, rows: true, sessions: true, indexes: true, progress: false, tables: false }),
    ).toEqual([null, null, null, null]);
  });

  it("reads each recorded connection on the window's timer, one second after another, until the window goes [DESIGN] D76 [RULE] R-SAFE-5", async () => {
    const asked = recordingBackend();
    const store = await opened();
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    fireEvent.click(screen.getByRole("button", { name: "Record Activity" }));
    await settle();
    vi.useFakeTimers();
    const hook = renderHook(() => {
      useActivityRecording(store);
    });
    await act(async () => {
      await vi.advanceTimersByTimeAsync(SAMPLE_MS * 2 + 10);
    });
    const reads = asked.filter((a) => a.command === "activity_sample").length;
    expect(reads).toBe(2);
    hook.unmount();
    await act(async () => {
      await vi.advanceTimersByTimeAsync(SAMPLE_MS * 3);
    });
    expect(asked.filter((a) => a.command === "activity_sample").length).toBe(reads);
  });

  it("shows a second clicked on a chart, one of no sessions nor statements, and one not kept, saying so [DESIGN] D76", async () => {
    let detail: Detail | null = { ...DETAIL, sessions: [], statements: [], sessionsCut: true, statementsCut: false };
    catalogBackend({
      activity_start: () => SOURCES,
      activity_view: () => ({ name: "Orders", sources: SOURCES, points: [point(1000, null), point(2000, 12)] }),
      activity_detail: () => detail,
      activity_save: () => null,
      activity_open: () => null,
    });
    const store = await opened();
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    fireEvent.click(screen.getByRole("button", { name: "Record Activity" }));
    await settle();
    expect(screen.getByText("No session was running a statement or in a transaction.")).toBeTruthy();
    expect(screen.getByText("No statement ran in that second.")).toBeTruthy();
    detail = null;
    fireEvent.click(screen.getByRole("img", { name: /^Statements per second/ }), { clientX: 0 });
    await settle();
    expect(screen.getByText("Nothing is recorded of that second.")).toBeTruthy();
    expect(await saveRecording(store, 1)).toBeNull();
    expect(await saveRecording(store, 9)).toBeNull();
    expect(await openRecording(store)).toBe(false);
    await stopRecording(store, 9);
    expect(Object.keys(store.current().activity.recorded)).toEqual(["1"]);
  });

  it("shows a session of nothing named, another user's statement, and a detail not read [DESIGN] D76 [RULE] R-UI-4", async () => {
    let fails = false;
    const bare: Detail = {
      ...DETAIL,
      sessions: [
        {
          id: "9",
          user: null,
          state: "IDLE",
          application: null,
          text: null,
          statementBegan: null,
          transactionBegan: "12:00:00",
          waitingOn: null,
          lockName: null,
          lockHolder: null,
          statementMs: null,
          transactionMs: null,
        },
      ],
      sessionsCut: true,
      statements: [{ id: "B", user: "BOB", text: null, calls: 1, micros: 10, rowsRead: 0 }],
      statementsCut: false,
    };
    catalogBackend({
      activity_start: () => SOURCES,
      activity_view: () => ({ name: "Orders", sources: SOURCES, points: [point(1000, null), point(2000, 12)] }),
      activity_detail: () => (fails ? refused({ sqlcode: -910, sqlstate: "TB910", message: "not recorded" }) : bare),
    });
    const store = await opened();
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    fireEvent.click(screen.getByRole("button", { name: "Record Activity" }));
    await settle();
    expect(screen.getByRole("table", { name: "Statements in that second" }).textContent).toContain(
      "another user's, not shown",
    );
    expect(screen.getByText("More sessions ran than are kept of a second.")).toBeTruthy();
    fails = true;
    fireEvent.change(screen.getByRole("slider", { name: "Second shown" }), { target: { value: "0" } });
    await settle();
    expect(screen.getByText("not recorded")).toBeTruthy();
  });
});
