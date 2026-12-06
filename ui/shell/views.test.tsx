import { fireEvent, screen } from "@testing-library/react";
import type { DockviewApi } from "dockview-react";
import { type CommandContext, runCommand } from "../commands/commands";
import { VIEW_PARTS, type ViewPart, type WorkspaceView } from "../ipc/preferences";
import { refreshSaved } from "../state/actions";
import { INITIAL, Store } from "../state/store";
import { mockBackend } from "../test/backend";
import { catalogBackend, opened, SAVED, settle, within } from "../test/catalog";
import { CommandPalette } from "./CommandPalette";
import { ConnectionDialog } from "./ConnectionDialog";
import { applyView, HIDDEN_TAB, keepView } from "./dockView";
import { SettingsDialog } from "./SettingsDialog";
import { StatusBar } from "./StatusBar";
import type { Ran } from "../ipc/connections";
import { runStatements } from "../state/running";
import { changeWorksheet, openWorksheet } from "../state/worksheets";
import { SESSION } from "../test/backend";
import { Panes } from "../worksheet/Panes";
import { Library } from "../explorer/Library";
import { activeView, heldParts, hiddenNotice, holds, viewsShowing } from "./views";

/** A view of `view`, Custom's panels every part. */
function viewOf(view: WorkspaceView["view"], customPanels: readonly ViewPart[] = VIEW_PARTS): WorkspaceView {
  return { view, customPanels };
}

/** A store of no connection, its default view `view`. */
function storeOf(view: WorkspaceView): Store {
  return new Store({ ...INITIAL, settings: { ...INITIAL.settings, workspaceView: view } });
}

/** A context of `store`, its panels shown counted. */
function contextOf(store: Store): CommandContext & { shown: string[] } {
  const shown: string[] = [];
  return { store, resetLayout: () => undefined, showPanel: (id) => shown.push(id), shown };
}

describe("the workspace views", () => {
  it("each hold their panels and parts, Custom those picked [STUDIO The four views] [DESIGN] D83", () => {
    expect([...heldParts(viewOf("developer"))]).toEqual([
      "explorer",
      "details",
      "plan",
      "debugger",
      "model",
      "assistant",
      "live",
    ]);
    expect([...heldParts(viewOf("analyst"))]).toEqual(["explorer", "charts", "reports", "assistant"]);
    expect([...heldParts(viewOf("administrator", []))]).toEqual(VIEW_PARTS);
    expect([...heldParts(viewOf("custom", ["monitor", "plan"]))]).toEqual(["monitor", "plan"]);
    expect(activeView(INITIAL)).toEqual(viewOf("administrator"));
  });

  it("apply the active saved connection's own, else the default [STUDIO The default and a connection's view]", async () => {
    catalogBackend({}, { ...SAVED, workspaceView: viewOf("analyst") });
    const store = await opened({ ...SAVED, workspaceView: viewOf("analyst") });
    store.update((s) => ({ ...s, settings: { ...s.settings, workspaceView: viewOf("developer") } }));
    expect(activeView(store.current()).view).toBe("analyst");
    expect(holds(store.current(), "charts")).toBe(true);
    store.update((s) => ({ ...s, active: null }));
    expect(activeView(store.current()).view).toBe("developer");
    catalogBackend();
    const plain = await opened();
    plain.update((s) => ({ ...s, settings: { ...s.settings, workspaceView: viewOf("developer") } }));
    expect(activeView(plain.current()).view).toBe("developer");
  });

  it("switch in one click of the status bar, kept as the default with no saved connection active [STUDIO Switching]", async () => {
    const asked = mockBackend();
    const store = storeOf(viewOf("developer"));
    within(store, <StatusBar />);
    const group = screen.getByRole("group", { name: "Workspace view" });
    expect(screen.getByRole("button", { name: "Developer" }).getAttribute("aria-pressed")).toBe("true");
    expect(group.textContent).toBe("DeveloperAnalystAdministratorCustom");
    fireEvent.click(screen.getByRole("button", { name: "Analyst" }));
    await settle();
    expect(screen.getByRole("button", { name: "Analyst" }).getAttribute("aria-pressed")).toBe("true");
    expect(screen.getByRole("button", { name: "Developer" }).getAttribute("aria-pressed")).toBe("false");
    expect(asked.find((a) => a.command === "save_settings")?.args).toMatchObject({
      settings: { workspaceView: viewOf("analyst") },
    });
    expect(asked.map((a) => a.command)).toEqual(["save_settings"]);
    expect(screen.getByRole("status", { name: "Status bar" }).textContent).toBe("Not connected");
  });

  it("switch by the View menu's commands, kept as the saved connection's own, the default unchanged [STUDIO Switching]", async () => {
    const asked = catalogBackend();
    const store = await opened();
    const context = contextOf(store);
    await runCommand("view.developer", context);
    expect(asked.find((a) => a.command === "save_connection")?.args).toMatchObject({
      connection: { id: "ab", workspaceView: viewOf("developer") },
      password: { kind: "keep" },
    });
    expect(activeView(store.current()).view).toBe("developer");
    expect(store.current().settings.workspaceView.view).toBe("administrator");
    const before = asked.findIndex((a) => a.command === "save_connection");
    expect(asked.slice(before).map((a) => a.command)).toEqual(["save_connection", "list_saved_connections"]);
    const saves = asked.length;
    await runCommand("view.developer", context);
    expect(asked).toHaveLength(saves);
  });

  it("keep Custom's panels, picked in the settings, as views are switched [STUDIO Custom's panels]", async () => {
    const asked = mockBackend();
    const store = storeOf(viewOf("developer"));
    within(store, <SettingsDialog />);
    const choice = screen.getByRole("combobox", { name: "Default workspace view" });
    expect(screen.queryByRole("group", { name: "The Custom view's panels" })).toBeNull();
    fireEvent.change(choice, { target: { value: "custom" } });
    const panels = screen.getByRole("group", { name: "The Custom view's panels" });
    expect(panels.querySelectorAll("input:checked")).toHaveLength(VIEW_PARTS.length);
    fireEvent.click(screen.getByRole("checkbox", { name: "Monitor" }));
    fireEvent.click(screen.getByRole("checkbox", { name: "Results' charts" }));
    await settle();
    const kept = VIEW_PARTS.filter((p) => p !== "monitor" && p !== "charts");
    expect(store.current().settings.workspaceView).toEqual(viewOf("custom", kept));
    await runCommand("view.analyst", contextOf(store));
    expect(store.current().settings.workspaceView).toEqual(viewOf("analyst", kept));
    await runCommand("view.custom", contextOf(store));
    expect(store.current().settings.workspaceView).toEqual(viewOf("custom", kept));
    fireEvent.click(screen.getByRole("checkbox", { name: "Monitor" }));
    expect(store.current().settings.workspaceView.customPanels).toContain("monitor");
    expect(asked.filter((a) => a.command === "save_settings").length).toBeGreaterThan(3);
  });

  it("leave a hidden panel's command reachable, saying which view shows it, opening nothing [STUDIO Commands of a hidden panel]", async () => {
    mockBackend();
    const store = storeOf(viewOf("analyst"));
    const context = contextOf(store);
    await runCommand("debug.open", context);
    expect(context.shown).toEqual([]);
    expect(store.current().notices).toEqual([
      "Debugger is not in the Analyst view: it is shown in the Developer, Administrator and Custom views. Switch the workspace view in the status bar or the View menu.",
    ]);
    await runCommand("debug.open", context);
    expect(store.current().notices).toHaveLength(1);
    await runCommand("assistant.open", context);
    expect(context.shown).toEqual(["assistant"]);
    store.update((s) => ({ ...s, settings: { ...s.settings, workspaceView: viewOf("analyst", []) } }));
    expect(viewsShowing(store.current(), "plan")).toBe("the Developer and Administrator views");
    expect(viewsShowing(store.current(), "monitor")).toBe("the Administrator view");
    expect(hiddenNotice(store.current(), "Explain", "plan")).toBe(
      "Explain is not in the Analyst view: Plan viewer is shown in the Developer and Administrator views. Switch the workspace view in the status bar or the View menu.",
    );
    within(store, <CommandPalette context={context} />);
    fireEvent.change(screen.getByRole("combobox", { name: "Command" }), { target: { value: "live session" } });
    expect(screen.getAllByRole("option").map((o) => o.textContent)).toEqual([
      "Live: Live Session (in the Developer and Administrator views)",
      "Live: Session Records…",
      "Live: Live Sessions Settings…",
    ]);
    fireEvent.change(screen.getByRole("combobox", { name: "Command" }), { target: { value: "view assistant" } });
    expect(screen.getAllByRole("option").map((o) => o.textContent)).toEqual([
      "View: Assistant",
      "View: Assistant Settings…",
    ]);
  });
});

/** A panel of the dock of `component`, active in its group or not, its activations counted. */
interface FakePanel {
  readonly id: string;
  readonly api: { readonly component: string; setActive: () => void };
  readonly view: { readonly tab: { readonly element: HTMLElement } };
}

/** A group of the dock, its visibility as set. */
interface FakeGroup {
  readonly panels: FakePanel[];
  activePanel: FakePanel | undefined;
  readonly api: {
    readonly location: { readonly type: string };
    isVisible: boolean;
    setVisible: (visible: boolean) => void;
  };
}

/** A dock of groups each of the panels of the components given, the first active; what is done to it recorded. */
function dock(...groups: (readonly [string, readonly string[]])[]) {
  const done: string[] = [];
  const tabs: HTMLElement[] = [];
  let changed: () => void = () => undefined;
  const made: FakeGroup[] = groups.map(([type, components]) => {
    const group: FakeGroup = {
      panels: [],
      activePanel: undefined,
      api: {
        location: { type },
        isVisible: true,
        setVisible: (visible) => {
          done.push(`${visible ? "show" : "hide"} ${components.join("+")}`);
          group.api.isVisible = visible;
        },
      },
    };
    for (const component of components) {
      const tab = document.createElement("div");
      tab.className = "dv-tab";
      tab.dataset["component"] = component;
      const content = document.createElement("div");
      tab.append(content);
      tabs.push(tab);
      const panel: FakePanel = {
        id: component,
        view: { tab: { element: content } },
        api: {
          component,
          setActive: () => {
            done.push(`activate ${component}`);
            group.activePanel = panel;
          },
        },
      };
      group.panels.push(panel);
    }
    group.activePanel = group.panels[0];
    return group;
  });
  const api = {
    groups: made,
    onDidLayoutChange: (listener: () => void) => {
      changed = listener;
      return { dispose: () => done.push("stopped") };
    },
  } as unknown as DockviewApi;
  return {
    api,
    done,
    groups: made,
    /** The components whose tabs are hidden, by the attribute and by `display: none` alike. */
    hiddenTabs: () =>
      tabs.filter((t) => t.hasAttribute(HIDDEN_TAB) && t.style.display === "none").map((t) => t.dataset["component"]),
    change: () => {
      changed();
    },
  };
}

describe("a workspace view in the dock", () => {
  it("hides the groups and tabs it does not hold, moving no panel, so the layout comes back whole [STUDIO The layout kept]", () => {
    const { api, done, groups, hiddenTabs } = dock(
      ["grid", ["explorer"]],
      ["grid", ["welcome", "worksheet", "monitor"]],
      ["grid", ["debugger", "details"]],
      ["floating", ["live"]],
      ["popout", ["model"]],
    );
    applyView(api, heldParts(viewOf("developer")));
    expect(done).toEqual([]);
    expect(hiddenTabs()).toEqual(["monitor"]);
    groups[1]?.panels[2]?.api.setActive();
    applyView(api, heldParts(viewOf("developer")));
    expect(done).toEqual(["activate monitor", "activate welcome"]);
    done.length = 0;
    applyView(api, heldParts(viewOf("analyst")));
    expect(done).toEqual(["hide debugger+details", "hide live"]);
    expect(hiddenTabs()).toEqual(["monitor", "debugger", "details", "live"]);
    expect(groups.map((g) => g.api.isVisible)).toEqual([true, true, false, false, true]);
    expect(groups.map((g) => g.panels.length)).toEqual([1, 3, 2, 1, 1]);
    done.length = 0;
    applyView(api, heldParts(viewOf("administrator")));
    expect(done).toEqual(["show debugger+details", "show live"]);
    expect(hiddenTabs()).toEqual([]);
    // A tab the dock has not placed yet has no element of its own to mark; the next layout change marks it.
    groups[1]?.panels[2]?.view.tab.element.remove();
    applyView(api, heldParts(viewOf("developer")));
    expect(hiddenTabs()).toEqual([]);
  });

  it("follows the view that applies as it is switched and as the layout changes, until stopped [STUDIO Switching]", async () => {
    mockBackend();
    const store = storeOf(viewOf("administrator"));
    const { api, done, change } = dock(["grid", ["explorer"]], ["grid", ["monitor"]]);
    const stop = keepView(api, store);
    expect(done).toEqual([]);
    store.update((s) => ({ ...s, cellSummary: "Sum 3" }));
    await runCommand("view.developer", contextOf(store));
    expect(done).toEqual(["hide monitor"]);
    change();
    expect(done).toEqual(["hide monitor"]);
    stop();
    expect(done).toEqual(["hide monitor", "stopped"]);
    await runCommand("view.administrator", contextOf(store));
    expect(done).toHaveLength(2);
  });
});

describe("a saved connection's view", () => {
  it("is chosen in its dialog, the default or its own, and kept as it is saved [STUDIO The default and a connection's view]", async () => {
    const asked = catalogBackend();
    const store = new Store();
    await refreshSaved(store);
    within(store, <ConnectionDialog editing={SAVED} />);
    const choice = screen.getByRole("combobox", { name: "Workspace view" });
    expect((choice as HTMLSelectElement).value).toBe("");
    expect(screen.getByRole("option", { name: "The default (Administrator)" })).toBeTruthy();
    fireEvent.change(choice, { target: { value: "custom" } });
    fireEvent.click(screen.getByRole("checkbox", { name: "Plan viewer" }));
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await settle();
    const saved = asked.find((a) => a.command === "save_connection")?.args["connection"];
    expect(saved).toMatchObject({
      workspaceView: viewOf(
        "custom",
        VIEW_PARTS.filter((p) => p !== "plan"),
      ),
    });
    fireEvent.change(choice, { target: { value: "" } });
    fireEvent.click(screen.getByRole("button", { name: "Save" }));
    await settle();
    const last = asked.filter((a) => a.command === "save_connection").at(-1)?.args["connection"];
    expect(last).not.toHaveProperty("workspaceView");
  });
});

/** What a query of a kind and two numbers gives. */
const RAN: Ran = {
  outcome: {
    kind: "rows",
    result: 7,
    columns: [
      { name: "KIND", typeWritten: "VARCHAR(10)", typeName: null, notNull: false },
      { name: "READS", typeWritten: "BIGINT", typeName: null, notNull: false },
    ],
    page: { from: 0, rows: [["LOG", "21"]], rowsRead: 1, complete: true, ended: false, lobs: [] },
  },
  warnings: [],
  serverTime: null,
  session: SESSION,
};

/** A worksheet of a result, its chart a report's, its panes and the explorer's library shown in view `view`: the store and the worksheet. */
async function shownIn(view: WorkspaceView) {
  const saved = { ...SAVED, workspaceView: view };
  catalogBackend({ run_statement: () => ({ kind: "ran", answer: RAN }) }, saved);
  const store = await opened(saved);
  const id = openWorksheet(store, "SELECT * FROM FILES");
  changeWorksheet(store, id, (w) => ({ ...w, chart: { kind: "bar", label: "KIND", values: ["READS"] } }));
  await runStatements(store, id, [{ sql: "SELECT * FROM FILES", from: 0, to: 19 }]);
  within(
    store,
    <>
      <Panes id={id} />
      <Library />
    </>,
  );
  await settle();
  return { store, id };
}

/** The labels of the result's menu "More". */
function more(): string[] {
  fireEvent.click(screen.getByRole("button", { name: "More of the result" }));
  const items = screen.getAllByRole("menuitem").map((i) => i.textContent);
  fireEvent.keyDown(screen.getAllByRole("menuitem")[0] ?? document.body, { key: "Escape" });
  return items;
}

describe("the parts within panels", () => {
  it("of the Developer view: the plan pane, no chart, no reports [STUDIO The four views]", async () => {
    await shownIn(viewOf("developer"));
    expect(screen.getByRole("tab", { name: "Plan" })).toBeTruthy();
    expect(screen.queryByRole("button", { name: "Chart View" })).toBeNull();
    expect(screen.queryByRole("img", { name: "Chart" })).toBeNull();
    expect(screen.getByRole("button", { name: "Grid View" }).getAttribute("aria-pressed")).toBe("true");
    expect(more()).not.toContain("Save as Report…");
    expect(screen.queryByText("Reports")).toBeNull();
  });

  it("of the Analyst view: charts and reports, no plan pane, a plan chosen shown as the results [STUDIO The four views]", async () => {
    const { store, id } = await shownIn(viewOf("analyst"));
    expect(screen.queryByRole("tab", { name: "Plan" })).toBeNull();
    expect(screen.getByRole("img", { name: "Chart" })).toBeTruthy();
    expect(screen.getByText("Reports")).toBeTruthy();
    fireEvent.click(screen.getByRole("button", { name: "More of the result" }));
    fireEvent.click(screen.getByRole("menuitem", { name: "Save as Report…" }));
    expect(store.current().dialog).toMatchObject({ kind: "report", chart: { label: "KIND" } });
    changeWorksheet(store, id, (w) => ({ ...w, pane: "plan" }));
    await settle();
    expect(screen.getByRole("tab", { name: "Results" }).getAttribute("aria-selected")).toBe("true");
  });

  it("of a Custom view of reports and no charts: a report saved of no chart [STUDIO Custom's panels]", async () => {
    const { store } = await shownIn(viewOf("custom", ["reports"]));
    fireEvent.click(screen.getByRole("button", { name: "More of the result" }));
    fireEvent.click(screen.getByRole("menuitem", { name: "Save as Report…" }));
    expect(store.current().dialog).toMatchObject({ kind: "report", chart: null });
  });
});
