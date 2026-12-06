import { act, fireEvent, screen } from "@testing-library/react";
import type { GridSelection } from "@glideapps/glide-data-grid";
import { CompactSelection } from "@glideapps/glide-data-grid";
import { runAct } from "../admin/admin";
import { accountMenu, securityMenu } from "../admin/menus";
import { MonitorPanel } from "../admin/MonitorPanel";
import { SecurityDialog } from "../admin/SecurityDialog";
import { AssistantPanel } from "../assistant/AssistantPanel";
import { ExportDialog } from "../data/TableTasks";
import type { Ran } from "../ipc/connections";
import { NO_POLICY, type Policy } from "../ipc/preferences";
import { exportResult } from "../results/actions";
import { cellMenu } from "../results/menus";
import { loadAll } from "../state/actions";
import { runStatements } from "../state/running";
import { Store } from "../state/store";
import { openWorksheet, worksheetOf } from "../state/worksheets";
import { mockBackend, SESSION } from "../test/backend";
import { catalogBackend, must, opened, settle, within } from "../test/catalog";
import { Panes } from "../worksheet/Panes";
import { ConnectionDialog } from "./ConnectionDialog";
import { ConnectLinkDialog } from "./ConnectLinkDialog";
import { type MenuEntry, type MenuItem, openMenu } from "./ContextMenu";
import { LOCKED } from "./Locked";
import { StatusBar } from "./StatusBar";

/** `store` under a policy that turns off what `off` names. */
function lock(store: Store, off: Partial<Policy>): void {
  store.update((now) => ({ ...now, policy: { ...NO_POLICY, ...off } }));
}

/** The entries of `items`, each by its label. */
function entries(items: readonly MenuItem[]): MenuEntry[] {
  return items.flatMap((i) => (i === "separator" ? [] : [i]));
}

/** Whether `element` is turned off by the policy as R-UI-1 and R-UI-3 ask: focusable, `aria-disabled`, its tip named. */
function lockedControl(element: HTMLElement): boolean {
  const tip = element.getAttribute("aria-describedby");
  const named = tip === null ? null : document.getElementById(tip)?.textContent;
  return element.getAttribute("aria-disabled") === "true" && !element.hasAttribute("disabled") && named === LOCKED;
}

/** A result of one column and one row. */
const RAN: Ran = {
  outcome: {
    kind: "rows",
    result: 1,
    columns: [{ name: "ID", typeWritten: "INTEGER", typeName: null, notNull: false }],
    page: { from: 0, rows: [["1"]], rowsRead: 1, complete: true, ended: false, lobs: [] },
  },
  warnings: [],
  serverTime: null,
  session: SESSION,
};

describe("the managed policy", () => {
  it("is loaded as the window starts, one that cannot be read told [DESIGN] D84 [STUDIO The keys]", async () => {
    const why =
      "The managed policy, /etc/turborel-studio/policy.json, could not be read, so it locks nothing: not JSON";
    mockBackend({ managed_policy: () => ({ policy: { ...NO_POLICY, assistant: false }, unreadable: why }) });
    const store = new Store();
    await loadAll(store);
    expect(store.current().policy).toEqual({ ...NO_POLICY, assistant: false });
    expect(store.current().notices).toContain(why);
  });

  it("turns the administration acts off where each stands, none sent [DESIGN] D84 [RULE] R-UI-1", async () => {
    const asked = catalogBackend({ admin_view: () => ({ columns: ["ID"], rows: [], absent: false }) });
    const store = await opened();
    lock(store, { adminActs: false });
    for (const entry of entries([
      ...securityMenu(store, 1),
      ...accountMenu(store, 1, { kind: "user", name: "BOB" }),
      ...accountMenu(store, 1, { kind: "role", name: "AUDITORS" }),
    ])) {
      expect([entry.label, entry.disabled, entry.tip]).toEqual([entry.label, true, LOCKED]);
    }
    expect(await runAct(store, 1, { kind: "endConnection", id: 2 })).toEqual({ kind: "failed", why: LOCKED });
    expect(asked.some((a) => a.command === "admin_act")).toBe(false);
    within(store, <SecurityDialog connection={1} form={{ kind: "createRole" }} />);
    expect(lockedControl(screen.getByRole("button", { name: "Create Role" }))).toBe(true);
    act(() => {
      openMenu(store, { x: 0, y: 0 }, securityMenu(store, 1));
    });
    const item = screen.getByRole("menuitem", { name: /New User/u });
    expect(lockedControl(item)).toBe(true);
    fireEvent.click(item);
    expect(store.current().dialog).toBeNull();
  });

  it("turns a session's acts off in the monitor, each with its tip [DESIGN] D84 [DESIGN] D57", async () => {
    catalogBackend({
      admin_view: () => ({
        columns: ["ID", "USER_NAME", "PEER", "SECURE", "STATE"],
        rows: [["2", "BOB", "l", "NO", "RUNNING"]],
        absent: false,
      }),
    });
    const store = await opened();
    lock(store, { adminActs: false });
    within(store, <MonitorPanel />);
    await settle();
    expect(lockedControl(screen.getByRole("button", { name: "End Connection" }))).toBe(true);
    expect(lockedControl(screen.getByRole("button", { name: "Cancel Statement" }))).toBe(true);
  });

  it("turns copying and exporting a result's rows off, told where they stand [DESIGN] D84 [STUDIO Copying]", async () => {
    const asked = catalogBackend({ run_statement: () => ({ kind: "ran", answer: RAN }) });
    const store = await opened();
    const id = openWorksheet(store, "VALUES (1)");
    within(store, <Panes id={id} />);
    await act(() => runStatements(store, id, [{ sql: "VALUES (1)", from: 0, to: 10 }]));
    await settle();
    lock(store, { resultExport: false });
    await settle();
    expect(lockedControl(screen.getByRole("button", { name: "Copy" }))).toBe(true);
    expect(lockedControl(screen.getByRole("button", { name: "Export as CSV…" }))).toBe(true);
    const run = must(worksheetOf(store.current(), id)?.runs.at(-1));
    const selection: GridSelection = { columns: CompactSelection.empty(), rows: CompactSelection.empty() };
    const menu = entries(
      cellMenu(store, { id, run, view: { selection, freeze: 0, hidden: [] }, change: () => undefined }, [0, 0]),
    );
    for (const label of ["Copy", "Copy with Headers", "Copy As", "Export Selection…"]) {
      expect(menu.find((e) => e.label === label)?.tip).toBe(LOCKED);
    }
    await act(() => exportResult(store, id, run.id, "csv"));
    expect(asked.some((a) => a.command === "export_query")).toBe(false);
    expect(
      screen.getAllByText(/Turned off by your organisation: a result's rows are neither copied nor exported/u).length,
    ).toBeGreaterThan(0);
  });

  it("turns a table's export off in its dialog [DESIGN] D84", async () => {
    catalogBackend();
    const store = await opened();
    lock(store, { resultExport: false });
    within(store, <ExportDialog of={{ connection: 1, schema: "ANN", table: "STAFF" }} />);
    expect(lockedControl(screen.getByRole("button", { name: "Export…" }))).toBe(true);
  });

  it("shows the assistant's panel turned off in place of the conversation [DESIGN] D84 [STUDIO Turning it on]", () => {
    mockBackend();
    const store = new Store();
    lock(store, { assistant: false });
    within(store, <AssistantPanel />);
    expect(screen.getByRole("note").textContent).toContain(LOCKED);
    expect(screen.queryByRole("list", { name: "Conversation" })).toBeNull();
  });

  it("says production writes are turned off, in the dialog and the status bar [DESIGN] D84 [STUDIO Environments and guards]", async () => {
    catalogBackend();
    const store = await opened();
    lock(store, { productionWrites: false });
    store.update((now) => ({
      ...now,
      open: now.open.map((c) => ({ ...c, guards: { environment: "production", readOnly: false } })),
    }));
    within(store, <StatusBar />);
    expect(screen.getByText(`Writes: ${LOCKED}`)).toBeTruthy();
    within(store, <ConnectionDialog editing={null} />);
    expect(screen.queryByRole("note")).toBeNull();
    fireEvent.change(screen.getByLabelText("Environment"), { target: { value: "production" } });
    expect(screen.getByRole("note").textContent).toContain(LOCKED);
  });

  it("shows a connection's link the policy refuses, with no Connect [DESIGN] D84 [DESIGN] D75", () => {
    mockBackend();
    const why = `${LOCKED} (the managed policy's connectLinks)`;
    within(new Store(), <ConnectLinkDialog opened={{ kind: "connectionRefused", why }} />);
    expect(screen.getByRole("status").textContent).toBe(`The link is refused: ${why}.`);
    expect(screen.queryByRole("button", { name: "Connect" })?.hasAttribute("disabled") ?? true).toBe(true);
  });

  it("keeps an activity recording from being saved, the button saying so, as the policy turns it off [DESIGN] D84 [DESIGN] D76 [RULE] R-UI-3", async () => {
    const asked = catalogBackend({
      activity_start: () => ({ server: true, rows: false, sessions: true }),
      activity_view: () => ({ name: "Orders", sources: { server: true, rows: false, sessions: true }, points: [] }),
    });
    const store = await opened();
    lock(store, { activityRecordings: false });
    within(store, <MonitorPanel />);
    fireEvent.click(screen.getByRole("tab", { name: "Activity" }));
    fireEvent.click(screen.getByRole("button", { name: "Record Activity" }));
    await settle();
    const save = screen.getByRole("button", { name: "Save Recording…" });
    expect(lockedControl(save)).toBe(true);
    fireEvent.click(save);
    await settle();
    expect(asked.some((a) => a.command === "activity_save")).toBe(false);
  });
});
