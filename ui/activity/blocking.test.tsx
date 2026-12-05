import { act, cleanup, fireEvent, render, screen } from "@testing-library/react";
import type { Blocker, Detail, SessionAt } from "../ipc/activity";
import { catalogBackend, opened, settle, within } from "../test/catalog";
import { treeRows } from "./BlockingTree";
import { DetailView } from "./DetailView";
import { LongStatements } from "./LongStatements";
import { doing, duration, longRunning, NEEDS_NEWER_SERVER, NO_STATEMENT_IDLE, statementOf, stepSaid } from "./sessions";

afterEach(() => {
  cleanup();
});

/** A session `id` of `user`, its fields as given, the rest of none. */
function session(id: string, fields: Partial<SessionAt>): SessionAt {
  return {
    id,
    user: "ANN",
    state: "RUNNING",
    application: null,
    text: null,
    statementBegan: null,
    transactionBegan: null,
    waitingOn: null,
    lockName: null,
    lockHolder: null,
    statementMs: null,
    transactionMs: null,
    ...fields,
  };
}

/** A blocker `id` and those waiting on it. */
function blocker(id: string, waiters: Blocker[] = [], marks: Partial<Blocker> = {}): Blocker {
  return { id, cycle: false, again: false, waiters, ...marks };
}

/** A second: BOB's session 8 idle in its transaction, holding the lock 7 waits on, 9 waiting on 7; and 5 running long. */
const SECOND: Detail = {
  at: 2000,
  sessions: [
    session("5", { text: "SELECT COUNT(*) FROM BIG", statementMs: 125_000, transactionMs: 125_000 }),
    session("7", {
      text: "UPDATE T SET V = 3 WHERE K = 1",
      waitingOn: "LOCK",
      lockName: "ANN.T",
      lockHolder: "8",
      statementMs: 12_400,
      transactionMs: 20_000,
      transactionBegan: "x",
    }),
    session("8", { user: "BOB", state: "IDLE", transactionBegan: "x", transactionMs: 65_000 }),
    session("9", { text: "DELETE FROM T WHERE K = 2", waitingOn: "LOCK", lockHolder: "7", statementMs: 1_500 }),
  ],
  sessionsCut: false,
  statements: [],
  statementsCut: false,
  blocking: [blocker("8", [blocker("7", [blocker("9")])])],
};

/** The detail of `second`, shown as the Activity tab shows it, of `source`'s recording. */
async function shown(second: Detail, fromFile = false, handlers: Record<string, () => unknown> = {}) {
  const asked = catalogBackend({ activity_detail: () => second, ...handlers });
  const store = await opened();
  within(store, <DetailView source={fromFile ? { kind: "file" } : { kind: "connection", connection: 1 }} at={2000} />);
  await settle();
  return { asked, store };
}

/** The rows of the tree, each its level and text. */
function rows(): string[] {
  return screen.getAllByRole("treeitem").map((r) => `${r.getAttribute("aria-level") ?? ""} ${r.textContent}`);
}

describe("who blocks whom", () => {
  it("draws the holder at a root, its waiters beneath to any depth, each said in words [DESIGN] D77 [DOC operator/11-monitoring.md What each session does]", async () => {
    await shown(SECOND);
    expect(screen.getByRole("tree", { name: "Who blocks whom" })).toBeTruthy();
    const [holder, waiter, second] = rows();
    expect(holder).toContain("1 Session 8, BOB: idle in a transaction open 1 min 5 s; 1 waiting on it");
    expect(holder).toContain(NO_STATEMENT_IDLE);
    expect(waiter).toContain("2 Session 7, ANN: waits on a lock of ANN.T for 12 s, in a transaction open 20 s");
    expect(waiter).toContain("UPDATE T SET V = 3 WHERE K = 1");
    expect(second).toContain("3 Session 9, ANN: waits on a lock for 1 s");
  });

  it("is walked by the keyboard: the arrows move, open and close, Home and End go to the ends [DESIGN] D77 [RULE] R-UI-1 [RULE] R-UI-3", async () => {
    await shown(SECOND);
    const item = (n: number) => screen.getAllByRole("treeitem")[n] ?? document.body;
    expect(item(0).getAttribute("tabindex")).toBe("0");
    expect(item(1).getAttribute("tabindex")).toBe("-1");
    act(() => {
      item(0).focus();
    });
    fireEvent.keyDown(item(0), { key: "ArrowDown" });
    expect(document.activeElement).toBe(item(1));
    expect(item(1).getAttribute("aria-selected")).toBe("true");
    fireEvent.keyDown(item(1), { key: "ArrowRight" });
    expect(document.activeElement).toBe(item(2));
    fireEvent.keyDown(item(2), { key: "ArrowLeft" });
    expect(document.activeElement).toBe(item(1));
    fireEvent.keyDown(item(1), { key: "ArrowLeft" });
    expect(item(1).getAttribute("aria-expanded")).toBe("false");
    expect(screen.getAllByRole("treeitem")).toHaveLength(2);
    fireEvent.keyDown(item(1), { key: "ArrowRight" });
    expect(screen.getAllByRole("treeitem")).toHaveLength(3);
    fireEvent.keyDown(item(1), { key: "End" });
    expect(document.activeElement).toBe(item(2));
    fireEvent.keyDown(item(2), { key: "ArrowRight" });
    fireEvent.keyDown(item(2), { key: "ArrowDown" });
    expect(document.activeElement).toBe(item(2));
    fireEvent.keyDown(item(2), { key: "Home" });
    expect(document.activeElement).toBe(item(0));
    fireEvent.keyDown(item(0), { key: "ArrowUp" });
    fireEvent.keyDown(item(0), { key: "ArrowLeft" });
    fireEvent.keyDown(item(0), { key: "Enter" });
    expect(screen.getAllByRole("treeitem")).toHaveLength(1);
  });

  it("says a cycle, where it closes, and a holder not among the sessions read [DESIGN] D77", async () => {
    const cycle: Detail = {
      ...SECOND,
      sessions: [
        session("1", { waitingOn: "LOCK", lockHolder: "2" }),
        session("2", { waitingOn: "LOCK", lockHolder: "1" }),
        session("4", { waitingOn: "LOCK", lockHolder: "6" }),
      ],
      blocking: [
        blocker("6", [blocker("4")]),
        blocker("1", [blocker("2", [blocker("1", [], { again: true })])], { cycle: true }),
      ],
    };
    await shown(cycle);
    const [missing, , root, , again] = rows();
    expect(missing).toContain("Session 6, not among the sessions read of that second");
    expect(root).toContain("in a cycle of sessions waiting on each other");
    expect(again).toContain("Session 1 again, where the cycle closes: these sessions wait on each other");
    expect(treeRows(cycle.blocking, new Set(["1"])).map((r) => r.key)).toEqual(["6", "6/4", "1"]);
  });

  it("says when no session waits on another [DESIGN] D77", async () => {
    await shown({ ...SECOND, blocking: [], sessions: [] });
    expect(screen.getByText("No session waited on another's lock.")).toBeTruthy();
    expect(screen.getByText("No statement had run for 2 s or longer.")).toBeTruthy();
  });

  it("ends the session chosen through the acts, asked first, and cancels none idle [DESIGN] D77 [DESIGN] D57 [RULE] R-SEC-8", async () => {
    let asks = 0;
    const { asked, store } = await shown(SECOND, false, {
      admin_act: () => {
        asks += 1;
        return asks === 1
          ? {
              kind: "confirm",
              answer: { class: "administration", destroys: ["END CONNECTION 8"], unclassified: [], production: false },
            }
          : { kind: "ran", answer: null };
      },
    });
    const acts = screen.getByRole("group", { name: "Acts on session 8" });
    expect(acts.querySelector("button")?.disabled).toBe(true);
    fireEvent.click(screen.getByRole("button", { name: "End Connection 8" }));
    await settle();
    const guard = store.current().dialog;
    expect(guard?.kind).toBe("guard");
    if (guard?.kind === "guard") {
      act(() => {
        guard.answer(true);
      });
    }
    await settle();
    const ran = asked.filter((a) => a.command === "admin_act").map((a) => a.args);
    expect(ran).toEqual([
      { connection: 1, act: { kind: "endConnection", id: 8 }, confirmed: false },
      { connection: 1, act: { kind: "endConnection", id: 8 }, confirmed: true },
    ]);
    fireEvent.click(screen.getAllByRole("treeitem")[1] ?? document.body);
    fireEvent.click(screen.getAllByRole("button", { name: "Cancel Statement of Session 7" })[0] ?? document.body);
    await settle();
    expect(asked.filter((a) => a.command === "admin_act").at(-1)?.args).toMatchObject({
      act: { kind: "cancelConnection", id: 7 },
    });
  });

  it("tells an act that failed, and offers none of a recording opened of a file [DESIGN] D77", async () => {
    await shown(SECOND, false, {
      admin_act: () => {
        throw new Error("not the owner");
      },
    });
    fireEvent.click(screen.getByRole("button", { name: "End Connection 8" }));
    await settle();
    expect(screen.getByRole("status").textContent).toBe("Error: not the owner");
    cleanup();
    await shown(SECOND, true);
    expect(screen.queryByRole("button", { name: "End Connection 8" })).toBeNull();
    expect(screen.queryByRole("button", { name: /Cancel Statement/ })).toBeNull();
  });
});

describe("statements running long", () => {
  it("shows each running 2 s or longer, how long by the database's clock, and that its progress needs a newer server [DESIGN] D77", async () => {
    const { asked } = await shown(SECOND);
    const table = screen.getByRole("table", { name: "Statements running long" });
    expect(table.textContent).toContain("2 min 5 s");
    expect(table.textContent).toContain("SELECT COUNT(*) FROM BIG");
    expect(table.textContent).toContain("12 s");
    expect(table.textContent).not.toContain("DELETE FROM T WHERE K = 2");
    expect(screen.getByText(NEEDS_NEWER_SERVER)).toBeTruthy();
    expect(NEEDS_NEWER_SERVER).toMatch(
      /^Needs a newer server: this server does not tell a running statement's progress/,
    );
    fireEvent.click(screen.getByRole("button", { name: "Cancel Statement of Session 5" }));
    await settle();
    expect(asked.filter((a) => a.command === "admin_act").at(-1)?.args).toMatchObject({
      act: { kind: "cancelConnection", id: 5 },
    });
  });

  it("tells time in seconds, minutes and hours, and each kind of wait [DESIGN] D77", () => {
    expect([duration(999), duration(59_999), duration(61_000), duration(3_725_000)]).toEqual([
      "0 s",
      "59 s",
      "1 min 1 s",
      "1 h 2 min",
    ]);
    expect(doing(session("1", { waitingOn: "IO", statementMs: 2000 }))).toBe("waits on the log's sync for 2 s");
    expect(doing(session("1", { waitingOn: "WORKER" }))).toBe("waits for a worker");
    expect(doing(session("1", { statementMs: 1000 }))).toBe("running its statement for 1 s");
    expect(doing(session("1", { state: "IDLE", transactionBegan: "x" }))).toBe("idle in transaction");
    expect(doing(session("1", { state: "IDLE" }))).toBe("");
    expect(statementOf(session("1", {}))).toEqual({ unknown: "its statement was not read" });
    expect(longRunning({ ...SECOND, sessions: [session("1", { statementMs: 1999 })] })).toEqual([]);
  });

  it("shows how far each long statement has gone, each step and each member's part, of a server that tells it [DESIGN] D86 [STUDIO Statements running long]", () => {
    const steps = [
      { node: 0, kind: "SeqScan", member: null, rowsDone: 40960, rowsEstimated: 100000 },
      { node: 0, kind: "SeqScan", member: "2", rowsDone: null, rowsEstimated: null },
      { node: 3, kind: "Sort", member: null, rowsDone: 250, rowsEstimated: 200 },
    ];
    const running = session("6", { statementMs: 5_000, progress: steps });
    const waiting = session("7", { statementMs: 5_000 });
    render(<LongStatements detail={{ ...SECOND, sessions: [running, waiting] }} act={null} progress />);
    const list = screen.getByRole("list", { name: "Progress of session 6" });
    expect(Array.from(list.querySelectorAll("li")).map((l) => l.textContent)).toEqual([
      "#0 SeqScan: 40,960 rows of about 100,000 (41%)",
      "#0 SeqScan, member 2's part: rows not told",
      "#3 Sort: 250 rows of about 200 (100%)",
    ]);
    expect(screen.getByText("No step that counts its rows yet.")).toBeTruthy();
    expect(screen.queryByText(NEEDS_NEWER_SERVER)).toBeNull();
    expect(stepSaid({ node: 1, kind: "LOAD", member: null, rowsDone: 5, rowsEstimated: 0 })).toBe(
      "#1 LOAD: 5 rows of about 0",
    );
  });

  it("shows a long statement of no user named nor text told, what it waits on, and no acts of a file's recording [DESIGN] D77 [RULE] R-UI-4", () => {
    const bare = session("6", { user: null, waitingOn: "LOCK", statementMs: 5_000 });
    render(<LongStatements detail={{ ...SECOND, sessions: [bare] }} act={null} />);
    const row = screen.getByRole("table", { name: "Statements running long" }).textContent;
    expect(row).toContain("6");
    expect(row).toContain("LOCK");
    expect(screen.queryByRole("button", { name: /Cancel/ })).toBeNull();
  });
});
