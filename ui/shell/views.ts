/**
 * Workspace views (RULES.md D83): Developer, Analyst, Administrator and
 * Custom, each the panels of the dock and the parts within them it holds.
 * The active connection's own view applies, else the settings' default. A
 * view hides what it does not hold and nothing more: it grants nothing,
 * and the server alone decides what a session may do (D82).
 */
import { useStudio, type Store, type StudioState } from "../state/store";
import { VIEW_PARTS, type ViewName, type ViewPart, type WorkspaceView } from "../ipc/preferences";
import { changeSettings, save } from "../state/actions";
import { PANELS } from "./layout";

/** Each view's name, as the window shows it, in the order it lists them. */
export const VIEW_NAMES: Readonly<Record<ViewName, string>> = {
  developer: "Developer",
  analyst: "Analyst",
  administrator: "Administrator",
  custom: "Custom",
};

/** The views, in the order the window lists them. */
export const VIEWS: readonly ViewName[] = ["developer", "analyst", "administrator", "custom"];

/** Each part's name, as the window shows it. */
export const PART_NAMES: Readonly<Record<ViewPart, string>> = {
  explorer: "Explorer",
  details: "Details",
  plan: "Plan viewer",
  charts: "Results' charts",
  reports: "Reports",
  debugger: "Debugger",
  model: "Models",
  assistant: "Assistant",
  live: "Live Session",
  monitor: "Monitor",
};

/** The parts each view of its own holds; Administrator, every one (D83). */
const HELD: Readonly<Record<Exclude<ViewName, "custom">, readonly ViewPart[]>> = {
  developer: ["explorer", "details", "plan", "debugger", "model", "assistant", "live"],
  analyst: ["explorer", "charts", "reports", "assistant"],
  administrator: VIEW_PARTS,
};

/** The part of each of the dock's panels, by its component; the Start panel and the worksheets are of none, so every view holds them. */
const PANEL_PARTS: Readonly<Record<string, ViewPart>> = {
  [PANELS.explorer.id]: "explorer",
  [PANELS.details.id]: "details",
  [PANELS.model.id]: "model",
  [PANELS.assistant.id]: "assistant",
  [PANELS.live.id]: "live",
  [PANELS.monitor.id]: "monitor",
  [PANELS.debugger.id]: "debugger",
};

/** The part of the dock's panel of `component`, if a view may hide it. */
export function partOfPanel(component: string): ViewPart | undefined {
  return PANEL_PARTS[component];
}

/** The parts `view` holds. */
export function heldParts(view: WorkspaceView): ReadonlySet<ViewPart> {
  return new Set(view.view === "custom" ? view.customPanels : HELD[view.view]);
}

/** The saved connection of the active connection, if it is one. */
function activeSaved(now: StudioState) {
  const savedId = now.open.find((c) => c.id === now.active)?.savedId ?? null;
  return savedId === null ? undefined : now.saved.connections.find((v) => v.connection.id === savedId)?.connection;
}

/** The view that applies: the active saved connection's own, else the settings' default. */
export function activeView(now: StudioState): WorkspaceView {
  return activeSaved(now)?.workspaceView ?? now.settings.workspaceView;
}

/** Whether the view that applies holds `part`. */
export function holds(now: StudioState, part: ViewPart): boolean {
  return heldParts(activeView(now)).has(part);
}

/** Whether the view that applies holds `part`, read again as it changes. */
export function useHolds(part: ViewPart): boolean {
  return useStudio((s) => holds(s, part));
}

/** The views that show `part`, as a phrase: "the Administrator view", "the Developer and Administrator views". */
export function viewsShowing(now: StudioState, part: ViewPart): string {
  const custom = activeView(now).customPanels;
  const names = VIEWS.filter((v) => heldParts({ view: v, customPanels: custom }).has(part)).map((v) => VIEW_NAMES[v]);
  // Administrator holds every part, so there is always one.
  const last = names.slice(-1).join("");
  return names.length === 1 ? `the ${last} view` : `the ${names.slice(0, -1).join(", ")} and ${last} views`;
}

/** What is told of `title`, of `part`, which the view that applies hides. */
export function hiddenNotice(now: StudioState, title: string, part: ViewPart): string {
  const shown = title === PART_NAMES[part] ? "it" : PART_NAMES[part];
  return `${title} is not in the ${VIEW_NAMES[activeView(now).view]} view: ${shown} is shown in ${viewsShowing(now, part)}. Switch the workspace view in the status bar or the View menu.`;
}

/** Tells, until dismissed, that `title`, of `part`, is not in the view that applies. */
export function tellHidden(store: Store, title: string, part: ViewPart): void {
  const notice = hiddenNotice(store.current(), title, part);
  store.update((now) => ({ ...now, notices: now.notices.includes(notice) ? now.notices : [...now.notices, notice] }));
}

/**
 * Changes the view that applies by `change`: the active saved connection's
 * own, kept in its file, where one is active; else the settings' default.
 */
export async function changeView(store: Store, change: (now: WorkspaceView) => WorkspaceView): Promise<void> {
  const now = store.current();
  const saved = activeSaved(now);
  if (saved === undefined) {
    await changeSettings(store, (s) => ({ ...s, workspaceView: change(s.workspaceView) }));
    return;
  }
  const workspaceView = change(activeView(now));
  const connection = { ...saved, workspaceView };
  // Shown at once, then kept: the list read again after the save says the same.
  store.update((s) => ({
    ...s,
    saved: {
      ...s.saved,
      connections: s.saved.connections.map((v) => (v.connection.id === saved.id ? { ...v, connection } : v)),
    },
  }));
  await save(store, connection, { kind: "keep" });
}

/** Switches to view `view`, Custom's panels as they were left. */
export function chooseView(store: Store, view: ViewName): Promise<void> {
  return changeView(store, (now) => ({ ...now, view }));
}
